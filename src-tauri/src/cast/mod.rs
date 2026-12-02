use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;
use tokio::sync::{broadcast, mpsc, Notify};
use tokio::time::timeout;

use crate::error::{AppError, AppResult};

pub const DEFAULT_PORT: u16 = 45890;
pub const DEFAULT_BITRATE_KBPS: u32 = 128;
const MIN_BITRATE_KBPS: u32 = 32;
const MAX_BITRATE_KBPS: u32 = 320;
const MIN_PORT: u16 = 1024;
const MAX_FILES: usize = 500;
const CHUNK_SIZE: usize = 8192;
const BROADCAST_CAPACITY: usize = 128;
const ACCEPT_TICK: Duration = Duration::from_millis(500);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CastStatus {
    pub running: bool,
    pub port: u16,
    pub url: String,
    pub listeners: usize,
    pub current_track: Option<String>,
    pub ffmpeg_available: bool,
    pub last_error: Option<String>,
}

struct CastInner {
    running: bool,
    port: u16,
    url: String,
    current_track: Option<String>,
    ffmpeg_available: bool,
    last_error: Option<String>,
    queue_tx: Option<mpsc::UnboundedSender<PathBuf>>,
    shutdown: Option<Arc<Notify>>,
    stream_tx: Option<broadcast::Sender<Arc<Vec<u8>>>>,
}

#[derive(Clone)]
pub struct CastManager {
    inner: Arc<Mutex<CastInner>>,
    listeners: Arc<AtomicUsize>,
}

impl Default for CastManager {
    fn default() -> Self {
        Self::new()
    }
}

impl CastManager {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(CastInner {
                running: false,
                port: 0,
                url: String::new(),
                current_track: None,
                ffmpeg_available: ffmpeg_available(),
                last_error: None,
                queue_tx: None,
                shutdown: None,
                stream_tx: None,
            })),
            listeners: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn status(&self) -> CastStatus {
        match self.inner.lock() {
            Ok(inner) => self.status_locked(&inner),
            Err(_) => CastStatus {
                running: false,
                port: 0,
                url: String::new(),
                listeners: 0,
                current_track: None,
                ffmpeg_available: false,
                last_error: Some("état interne verrouillé".to_string()),
            },
        }
    }

    pub async fn start(
        &self,
        files: Vec<PathBuf>,
        port: u16,
        bitrate_kbps: u32,
    ) -> AppResult<CastStatus> {
        validate_files(&files)?;
        validate_endpoint(port, bitrate_kbps)?;

        let ffmpeg_available = self
            .inner
            .lock()
            .map(|inner| inner.ffmpeg_available)
            .map_err(|_| AppError::Lock)?;
        if !ffmpeg_available {
            return Err(AppError::Unsupported(
                "ffmpeg est introuvable. Installez ffmpeg pour utiliser VireoPlayerCast."
                    .to_string(),
            ));
        }

        if self.is_running() {
            return Err(AppError::Validation(
                "une diffusion VireoPlayerCast est déjà en cours".to_string(),
            ));
        }

        let listener = TcpListener::bind(("0.0.0.0", port))
            .await
            .map_err(|error| {
                AppError::Validation(format!("impossible d'ouvrir le port : {error}"))
            })?;
        let actual_port = listener.local_addr()?.port();
        let url = format!("http://{}:{}/stream", local_ip(), actual_port);

        let (stream_tx, _) = broadcast::channel::<Arc<Vec<u8>>>(BROADCAST_CAPACITY);
        let (queue_tx, queue_rx) = mpsc::unbounded_channel::<PathBuf>();
        let shutdown = Arc::new(Notify::new());
        for file in files {
            let _ = queue_tx.send(file);
        }

        {
            let mut inner = self.inner.lock().map_err(|_| AppError::Lock)?;
            if inner.running {
                return Err(AppError::Validation(
                    "une diffusion VireoPlayerCast est déjà en cours".to_string(),
                ));
            }
            inner.running = true;
            inner.port = actual_port;
            inner.url = url.clone();
            inner.current_track = None;
            inner.last_error = None;
            inner.queue_tx = Some(queue_tx);
            inner.shutdown = Some(shutdown.clone());
            inner.stream_tx = Some(stream_tx.clone());
        }

        let manager = self.clone();
        let listeners = self.listeners.clone();
        let worker_stream_tx = stream_tx.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                match timeout(ACCEPT_TICK, listener.accept()).await {
                    Ok(Ok((stream, _peer))) => {
                        let stream_tx = stream_tx.clone();
                        let listeners = listeners.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = handle_listener(stream, stream_tx, listeners).await;
                        });
                    }
                    Ok(Err(_)) => break,
                    Err(_) => {
                        if !manager.is_running() {
                            break;
                        }
                    }
                }
            }
        });

        let manager = self.clone();
        tauri::async_runtime::spawn(run_worker(
            manager,
            queue_rx,
            shutdown,
            worker_stream_tx,
            bitrate_kbps,
        ));

        Ok(self.status())
    }

    pub fn stop(&self) -> AppResult<CastStatus> {
        let mut inner = self.inner.lock().map_err(|_| AppError::Lock)?;
        if inner.running {
            inner.running = false;
            inner.port = 0;
            inner.url.clear();
            inner.current_track = None;
            if let Some(shutdown) = inner.shutdown.take() {
                shutdown.notify_one();
            }
            inner.queue_tx.take();
            inner.stream_tx.take();
        }
        Ok(self.status_locked(&inner))
    }

    pub fn add_files(&self, files: Vec<PathBuf>) -> AppResult<CastStatus> {
        validate_files(&files)?;
        let inner = self.inner.lock().map_err(|_| AppError::Lock)?;
        if !inner.running {
            return Err(AppError::Validation(
                "aucune diffusion VireoPlayerCast n'est en cours".to_string(),
            ));
        }
        let queue_tx = inner
            .queue_tx
            .as_ref()
            .ok_or_else(|| AppError::Validation("file de diffusion indisponible".to_string()))?;
        for file in files {
            queue_tx
                .send(file)
                .map_err(|_| AppError::Validation("file de diffusion fermée".to_string()))?;
        }
        Ok(self.status_locked(&inner))
    }

    fn is_running(&self) -> bool {
        self.inner
            .lock()
            .map(|inner| inner.running)
            .unwrap_or(false)
    }

    fn set_current_track(&self, track: Option<String>) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.current_track = track;
        }
    }

    fn set_error(&self, message: String) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.last_error = Some(message);
        }
    }

    fn status_locked(&self, inner: &CastInner) -> CastStatus {
        CastStatus {
            running: inner.running,
            port: inner.port,
            url: inner.url.clone(),
            listeners: self.listeners.load(Ordering::Relaxed),
            current_track: inner.current_track.clone(),
            ffmpeg_available: inner.ffmpeg_available,
            last_error: inner.last_error.clone(),
        }
    }
}

fn validate_files(files: &[PathBuf]) -> AppResult<()> {
    if files.is_empty() {
        return Err(AppError::Validation(
            "sélectionnez au moins un fichier audio".to_string(),
        ));
    }
    if files.len() > MAX_FILES {
        return Err(AppError::Validation(format!(
            "la file est limitée à {MAX_FILES} fichiers"
        )));
    }
    for file in files {
        if !file.is_file() {
            return Err(AppError::Validation(format!(
                "fichier introuvable : {}",
                file.display()
            )));
        }
    }
    Ok(())
}

fn validate_endpoint(port: u16, bitrate_kbps: u32) -> AppResult<()> {
    if port != 0 && port < MIN_PORT {
        return Err(AppError::Validation(format!(
            "le port doit être compris entre {MIN_PORT} et 65535, ou 0 pour un port automatique"
        )));
    }
    if !(MIN_BITRATE_KBPS..=MAX_BITRATE_KBPS).contains(&bitrate_kbps) {
        return Err(AppError::Validation(format!(
            "le débit doit être compris entre {MIN_BITRATE_KBPS} et {MAX_BITRATE_KBPS} kbps"
        )));
    }
    Ok(())
}

fn ffmpeg_available() -> bool {
    std::process::Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("8.8.8.8:80")?;
            Ok(socket.local_addr()?.ip().to_string())
        })
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

async fn run_worker(
    manager: CastManager,
    mut queue: mpsc::UnboundedReceiver<PathBuf>,
    shutdown: Arc<Notify>,
    stream_tx: broadcast::Sender<Arc<Vec<u8>>>,
    bitrate_kbps: u32,
) {
    loop {
        let file = tokio::select! {
            _ = shutdown.notified() => break,
            file = queue.recv() => match file {
                Some(file) => file,
                None => break,
            },
        };

        if !manager.is_running() {
            break;
        }

        let title = file
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("piste audio")
            .to_string();
        manager.set_current_track(Some(title));

        let mut command = Command::new("ffmpeg");
        command
            .arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-re")
            .arg("-i")
            .arg(&file)
            .arg("-vn")
            .arg("-c:a")
            .arg("libmp3lame")
            .arg("-b:a")
            .arg(format!("{bitrate_kbps}k"))
            .arg("-f")
            .arg("mp3")
            .arg("pipe:1")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                manager.set_current_track(None);
                manager.set_error(format!("ffmpeg : {error}"));
                continue;
            }
        };

        let mut stdout = match child.stdout.take() {
            Some(stdout) => stdout,
            None => {
                let _ = child.kill().await;
                manager.set_current_track(None);
                manager.set_error("ffmpeg n'a pas fourni de flux audio".to_string());
                continue;
            }
        };

        let mut buffer = vec![0u8; CHUNK_SIZE];
        loop {
            tokio::select! {
                _ = shutdown.notified() => {
                    let _ = child.kill().await;
                    manager.set_current_track(None);
                    return;
                }
                read = stdout.read(&mut buffer) => {
                    match read {
                        Ok(0) => break,
                        Ok(size) => {
                            let _ = stream_tx.send(Arc::new(buffer[..size].to_vec()));
                        }
                        Err(error) => {
                            manager.set_error(format!("lecture ffmpeg : {error}"));
                            break;
                        }
                    }
                }
            }
        }

        let _ = child.wait().await;
        manager.set_current_track(None);
    }

    manager.set_current_track(None);
}

async fn handle_listener(
    stream: TcpStream,
    stream_tx: broadcast::Sender<Arc<Vec<u8>>>,
    listeners: Arc<AtomicUsize>,
) -> std::io::Result<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut request_line = String::new();

    match timeout(Duration::from_secs(3), reader.read_line(&mut request_line)).await {
        Ok(Ok(size)) if size > 0 => {}
        _ => return Ok(()),
    }

    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/")
        .to_string();

    let mut header = String::new();
    let mut header_bytes = 0usize;
    loop {
        header.clear();
        match timeout(Duration::from_secs(3), reader.read_line(&mut header)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(size)) => {
                header_bytes += size;
                if header == "\r\n" || header == "\n" {
                    break;
                }
                if header_bytes > 8192 {
                    return respond_text(
                        &mut write_half,
                        431,
                        "Request Header Fields Too Large",
                        "Requête trop volumineuse.\n",
                    )
                    .await;
                }
            }
            _ => return Ok(()),
        }
    }

    if path != "/stream" {
        if path == "/" {
            return respond_text(
                &mut write_half,
                200,
                "OK",
                "VireoPlayerCast est en ligne. Flux audio : /stream\n",
            )
            .await;
        }
        return respond_text(
            &mut write_half,
            404,
            "Not Found",
            "Flux VireoPlayerCast introuvable.\n",
        )
        .await;
    }

    let mut receiver = stream_tx.subscribe();
    write_half
        .write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nCache-Control: no-cache, no-store\r\nConnection: close\r\n\r\n",
        )
        .await?;
    listeners.fetch_add(1, Ordering::Relaxed);

    loop {
        match receiver.recv().await {
            Ok(bytes) => {
                if timeout(CLIENT_TIMEOUT, write_half.write_all(&bytes))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }

    listeners.fetch_sub(1, Ordering::Relaxed);
    Ok(())
}

async fn respond_text(
    write_half: &mut tokio::net::tcp::OwnedWriteHalf,
    code: u16,
    reason: &str,
    body: &str,
) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    write_half.write_all(response.as_bytes()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_file_list() {
        assert!(validate_files(&[]).is_err());
    }

    #[test]
    fn accepts_existing_file() {
        let executable = std::env::current_exe().expect("executable path");
        assert!(validate_files(&[executable]).is_ok());
    }

    #[test]
    fn validates_endpoint() {
        assert!(validate_endpoint(45890, DEFAULT_BITRATE_KBPS).is_ok());
        assert!(validate_endpoint(0, 64).is_ok());
        assert!(validate_endpoint(80, 128).is_err());
        assert!(validate_endpoint(45890, MIN_BITRATE_KBPS - 1).is_err());
        assert!(validate_endpoint(45890, MAX_BITRATE_KBPS + 1).is_err());
    }

    #[test]
    fn starts_stopped() {
        let status = CastManager::new().status();
        assert!(!status.running);
        assert_eq!(status.port, 0);
        assert!(status.url.is_empty());
        assert_eq!(status.listeners, 0);
    }
}
