use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use base64::Engine as _;
use serde::Serialize;

use crate::error::{AppError, AppResult};

const DEFAULT_DEVICE: &str = "/dev/video0";
const CAPTURE_WIDTH: u32 = 640;
const CAPTURE_HEIGHT: u32 = 480;
const CAPTURE_FPS: u32 = 15;
pub const FRAME_EVENT: &str = "camera-frame";

#[derive(Clone, Serialize)]
pub struct CameraFrame {
    pub data: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Serialize)]
pub struct CameraPreviewInfo {
    pub active: bool,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

struct CameraSession {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Child>>,
    reader: Option<JoinHandle<()>>,
}

pub struct CameraManager {
    session: Mutex<Option<CameraSession>>,
}

impl CameraManager {
    pub fn new() -> Self {
        Self {
            session: Mutex::new(None),
        }
    }

    pub fn start<F>(&self, emit: F) -> AppResult<CameraPreviewInfo>
    where
        F: Fn(CameraFrame) + Send + 'static,
    {
        self.stop()?;

        let device = std::env::var("VIREOPLAYER_CAMERA_DEVICE")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_DEVICE.to_string());
        if !Path::new(&device).exists() {
            return Err(AppError::Unsupported(format!(
                "caméra introuvable ({device})"
            )));
        }

        let size = format!("{CAPTURE_WIDTH}x{CAPTURE_HEIGHT}");
        let framerate = CAPTURE_FPS.to_string();
        let mut child = Command::new("ffmpeg")
            .arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-f")
            .arg("v4l2")
            .arg("-video_size")
            .arg(&size)
            .arg("-framerate")
            .arg(&framerate)
            .arg("-i")
            .arg(&device)
            .arg("-c:v")
            .arg("mjpeg")
            .arg("-q:v")
            .arg("6")
            .arg("-f")
            .arg("image2pipe")
            .arg("-vcodec")
            .arg("mjpeg")
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| AppError::Unsupported(format!("ffmpeg indisponible : {error}")))?;

        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Engine("sortie ffmpeg indisponible".to_string()))?;

        let stop = Arc::new(AtomicBool::new(false));
        let child = Arc::new(Mutex::new(child));
        let reader_child = Arc::clone(&child);
        let reader_stop = Arc::clone(&stop);
        let reader = thread::Builder::new()
            .name("vireoplayer-camera".to_string())
            .spawn(move || {
                let _ = read_frames(
                    &mut stdout,
                    || reader_stop.load(Ordering::Relaxed),
                    |frame| {
                        let data = base64::engine::general_purpose::STANDARD.encode(frame);
                        emit(CameraFrame {
                            data,
                            width: CAPTURE_WIDTH,
                            height: CAPTURE_HEIGHT,
                        });
                    },
                );
                if let Ok(mut child) = reader_child.lock() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            })
            .map_err(AppError::Io)?;

        *self.session.lock().map_err(|_| AppError::Lock)? = Some(CameraSession {
            stop,
            child,
            reader: Some(reader),
        });

        Ok(CameraPreviewInfo {
            active: true,
            width: CAPTURE_WIDTH,
            height: CAPTURE_HEIGHT,
            fps: CAPTURE_FPS,
        })
    }

    pub fn stop(&self) -> AppResult<()> {
        let session = self.session.lock().map_err(|_| AppError::Lock)?.take();
        let Some(session) = session else {
            return Ok(());
        };
        session.stop.store(true, Ordering::Relaxed);
        if let Ok(mut child) = session.child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(reader) = session.reader {
            let _ = reader.join();
        }
        Ok(())
    }
}

fn read_frames<R, S, F>(mut reader: R, mut should_stop: S, mut on_frame: F) -> std::io::Result<()>
where
    R: Read,
    S: FnMut() -> bool,
    F: FnMut(&[u8]),
{
    let mut buffer: Vec<u8> = Vec::with_capacity(1 << 20);
    let mut chunk = [0u8; 64 * 1024];
    loop {
        if should_stop() {
            break;
        }
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        loop {
            let Some(start) = find_marker(&buffer, 0, 0xFF, 0xD8) else {
                if buffer.len() > 1 {
                    let keep = buffer.len() - 1;
                    buffer.drain(..keep);
                }
                break;
            };
            if start > 0 {
                buffer.drain(..start);
            }
            let Some(end) = find_marker(&buffer, 2, 0xFF, 0xD9) else {
                break;
            };
            let frame = buffer[..end + 2].to_vec();
            buffer.drain(..end + 2);
            on_frame(&frame);
        }
    }
    Ok(())
}

fn find_marker(data: &[u8], from: usize, first: u8, second: u8) -> Option<usize> {
    if data.len() < 2 {
        return None;
    }
    let mut index = from;
    while index + 1 < data.len() {
        if data[index] == first && data[index + 1] == second {
            return Some(index);
        }
        index += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct OneByte {
        data: Vec<u8>,
        position: usize,
    }

    impl Read for OneByte {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            if self.position >= self.data.len() || buffer.is_empty() {
                return Ok(0);
            }
            buffer[0] = self.data[self.position];
            self.position += 1;
            Ok(1)
        }
    }

    #[test]
    fn extracts_concatenated_frames() {
        let mut data = vec![0x00, 0xFF, 0xD8, 0x11, 0x22, 0xFF, 0xD9];
        data.extend_from_slice(&[0xFF, 0xD8, 0x33, 0x44, 0xFF, 0xD9, 0xFF]);
        let mut frames = Vec::new();
        read_frames(
            Cursor::new(data),
            || false,
            |frame| {
                frames.push(frame.to_vec());
            },
        )
        .unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0], vec![0xFF, 0xD8, 0x11, 0x22, 0xFF, 0xD9]);
        assert_eq!(frames[1], vec![0xFF, 0xD8, 0x33, 0x44, 0xFF, 0xD9]);
    }

    #[test]
    fn keeps_partial_frame_across_reads() {
        let data = vec![0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9];
        let mut frames = Vec::new();
        read_frames(
            OneByte { data, position: 0 },
            || false,
            |frame| frames.push(frame.to_vec()),
        )
        .unwrap();
        assert_eq!(frames, vec![vec![0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9]]);
    }

    #[test]
    #[ignore]
    fn captures_real_camera_frames() {
        let device = std::env::var("VIREOPLAYER_CAMERA_DEVICE")
            .unwrap_or_else(|_| DEFAULT_DEVICE.to_string());
        if !std::path::Path::new(&device).exists() {
            return;
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        let manager = CameraManager::new();
        manager
            .start(move |frame| {
                let _ = sender.send(frame);
            })
            .unwrap();
        let frame = receiver
            .recv_timeout(std::time::Duration::from_secs(8))
            .expect("aucune image capturée");
        assert!(!frame.data.is_empty());
        assert_eq!(frame.width, CAPTURE_WIDTH);
        assert_eq!(frame.height, CAPTURE_HEIGHT);
        manager.stop().unwrap();
    }
}
