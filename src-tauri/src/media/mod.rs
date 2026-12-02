use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use libvlc_bridge::{MediaPlayer, Track, Vlc};
use serde::{Deserialize, Serialize};

use crate::equalizer::{Equalizer, EqualizerStatus};
use crate::error::{AppError, AppResult};
use crate::settings::AppSettings;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub available: bool,
    pub backend: String,
    pub version: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticEntry {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsReport {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub engine: EngineStatus,
    pub hardware_acceleration: bool,
    pub hdr_tone_mapping_supported: bool,
    pub hdr_tone_mapping_enabled: bool,
    pub log_path: String,
    pub log_tail: String,
    pub environment: Vec<DiagnosticEntry>,
    pub devices: Vec<String>,
    pub vlc_modules: Vec<DiagnosticEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDescriptor {
    pub path: String,
    pub title: String,
    pub kind: String,
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackState {
    Stopped,
    Opening,
    Playing,
    Paused,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSnapshot {
    pub state: PlaybackState,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub volume: i32,
    pub muted: bool,
    pub rate: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaTrack {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackListing {
    pub audio: Vec<MediaTrack>,
    pub subtitles: Vec<MediaTrack>,
    pub audio_track_id: i32,
    pub subtitle_track_id: i32,
}

impl Default for TrackListing {
    fn default() -> Self {
        Self {
            audio: Vec::new(),
            subtitles: Vec::new(),
            audio_track_id: -1,
            subtitle_track_id: -1,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum NativeSurface {
    X11(u32),
    Win32(isize),
}

struct Inner {
    _vlc: Arc<Vlc>,
    instance: libvlc_bridge::Instance,
    player: Option<MediaPlayer>,
    current: Option<MediaDescriptor>,
    surface: Option<NativeSurface>,
    volume: i32,
    muted: bool,
    rate: f32,
    state: PlaybackState,
}

pub struct EngineManager {
    inner: Mutex<Option<Inner>>,
    status: EngineStatus,
    settings: Mutex<AppSettings>,
    equalizer: Mutex<Equalizer>,
    log_path: PathBuf,
    hdr_tone_mapping_supported: bool,
}

impl EngineManager {
    pub fn new(settings: &AppSettings, log_path: PathBuf) -> Self {
        let hdr_tone_mapping_supported = detect_hdr_tone_mapping(&log_path);
        let arguments = engine_arguments(settings, &log_path, hdr_tone_mapping_supported);
        match Vlc::load() {
            Ok(vlc) => {
                let version = vlc.version();
                match vlc.create_instance_with_args(&arguments) {
                    Ok(instance) => {
                        let inner = Inner {
                            _vlc: vlc,
                            instance,
                            player: None,
                            current: None,
                            surface: None,
                            volume: settings.default_volume.clamp(0, 100),
                            muted: false,
                            rate: 1.0,
                            state: PlaybackState::Stopped,
                        };
                        Self {
                            inner: Mutex::new(Some(inner)),
                            status: EngineStatus {
                                available: true,
                                backend: "libvlc".to_string(),
                                version: Some(version),
                                message: "Moteur libVLC prêt".to_string(),
                            },
                            settings: Mutex::new(settings.clone()),
                            equalizer: Mutex::new(Equalizer::from_settings(settings)),
                            log_path,
                            hdr_tone_mapping_supported,
                        }
                    }
                    Err(error) => Self::unavailable(
                        format!("Impossible de créer une instance libVLC : {error}"),
                        settings,
                        log_path,
                        hdr_tone_mapping_supported,
                    ),
                }
            }
            Err(error) => Self::unavailable(
                error.to_string(),
                settings,
                log_path,
                hdr_tone_mapping_supported,
            ),
        }
    }

    fn unavailable(
        message: String,
        settings: &AppSettings,
        log_path: PathBuf,
        hdr_tone_mapping_supported: bool,
    ) -> Self {
        Self {
            inner: Mutex::new(None),
            status: EngineStatus {
                available: false,
                backend: "libvlc".to_string(),
                version: None,
                message,
            },
            settings: Mutex::new(settings.clone()),
            equalizer: Mutex::new(Equalizer::from_settings(settings)),
            log_path,
            hdr_tone_mapping_supported,
        }
    }

    pub fn status(&self) -> EngineStatus {
        self.status.clone()
    }

    pub fn reconfigure(&self, settings: &AppSettings) -> AppResult<()> {
        let mut current = self.settings.lock().map_err(|_| AppError::Lock)?;
        let requires_instance = current.hardware_acceleration != settings.hardware_acceleration
            || current.hdr_tone_mapping != settings.hdr_tone_mapping
            || current.subtitle_size != settings.subtitle_size
            || current.subtitle_color != settings.subtitle_color;
        let equalizer_changed = current.equalizer_enabled != settings.equalizer_enabled
            || current.equalizer_preset != settings.equalizer_preset
            || current.equalizer_bands != settings.equalizer_bands;

        if !requires_instance {
            *current = settings.clone();
            drop(current);

            if equalizer_changed {
                let status = self.reset_equalizer(settings)?;
                self.apply_equalizer_status(&status)?;
            }

            return Ok(());
        }

        let mut guard = self.lock()?;
        let Some(inner) = guard.as_mut() else {
            *current = settings.clone();
            drop(current);
            self.reset_equalizer(settings)?;
            return Ok(());
        };

        if let Some(player) = inner.player.take() {
            player.stop();
        }

        let arguments = engine_arguments(settings, &self.log_path, self.hdr_tone_mapping_supported);
        let instance = inner._vlc.create_instance_with_args(&arguments)?;
        inner.instance = instance;
        inner.current = None;
        inner.state = PlaybackState::Stopped;
        *current = settings.clone();
        drop(current);
        drop(guard);
        self.reset_equalizer(settings)?;
        Ok(())
    }

    fn reset_equalizer(&self, settings: &AppSettings) -> AppResult<EqualizerStatus> {
        let mut equalizer = self.equalizer.lock().map_err(|_| AppError::Lock)?;
        *equalizer = Equalizer::from_settings(settings);
        Ok(equalizer.status.clone())
    }

    fn apply_equalizer_status(&self, status: &EqualizerStatus) -> AppResult<()> {
        let mut guard = self.lock()?;
        let Some(inner) = guard.as_mut() else {
            return Ok(());
        };
        let Some(player) = inner.player.as_ref() else {
            return Ok(());
        };

        let bands = if status.enabled {
            Some(&status.bands)
        } else {
            None
        };
        player.set_equalizer(bands)?;
        Ok(())
    }

    pub fn equalizer_status(&self) -> EqualizerStatus {
        self.equalizer
            .lock()
            .map(|equalizer| equalizer.status.clone())
            .unwrap_or_else(|_| Equalizer::new().status)
    }

    pub fn set_equalizer_enabled(&self, enabled: bool) -> AppResult<EqualizerStatus> {
        let status = {
            let mut equalizer = self.equalizer.lock().map_err(|_| AppError::Lock)?;
            equalizer.set_enabled(enabled);
            equalizer.status.clone()
        };
        self.apply_equalizer_status(&status)?;
        Ok(status)
    }

    pub fn set_equalizer_preset(&self, preset: &str) -> AppResult<EqualizerStatus> {
        let status = {
            let mut equalizer = self.equalizer.lock().map_err(|_| AppError::Lock)?;
            equalizer.set_preset(crate::equalizer::EqualizerPreset::from_str(preset));
            equalizer.status.clone()
        };
        self.apply_equalizer_status(&status)?;
        Ok(status)
    }

    pub fn set_equalizer_band(&self, band_index: usize, gain: f32) -> AppResult<EqualizerStatus> {
        let status = {
            let mut equalizer = self.equalizer.lock().map_err(|_| AppError::Lock)?;
            equalizer.set_band(band_index, gain);
            equalizer.status.clone()
        };
        self.apply_equalizer_status(&status)?;
        Ok(status)
    }

    pub fn set_equalizer_bands(&self, bands: [f32; 10]) -> AppResult<EqualizerStatus> {
        let status = {
            let mut equalizer = self.equalizer.lock().map_err(|_| AppError::Lock)?;
            equalizer.set_bands(bands);
            equalizer.status.clone()
        };
        self.apply_equalizer_status(&status)?;
        Ok(status)
    }

    pub fn diagnostics(&self) -> DiagnosticsReport {
        let settings = self
            .settings
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();
        let log_tail = read_log_tail(&self.log_path, 64 * 1024);

        DiagnosticsReport {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            engine: self.status(),
            hardware_acceleration: settings.hardware_acceleration,
            hdr_tone_mapping_supported: self.hdr_tone_mapping_supported,
            hdr_tone_mapping_enabled: settings.hdr_tone_mapping && self.hdr_tone_mapping_supported,
            log_path: self.log_path.display().to_string(),
            log_tail,
            environment: diagnostic_environment(),
            devices: diagnostic_devices(),
            vlc_modules: diagnostic_vlc_modules(),
        }
    }

    fn lock(&self) -> AppResult<MutexGuard<'_, Option<Inner>>> {
        self.inner.lock().map_err(|_| AppError::Lock)
    }

    fn require_inner<'a>(&self, guard: &'a mut Option<Inner>) -> AppResult<&'a mut Inner> {
        guard
            .as_mut()
            .ok_or_else(|| AppError::Engine(self.status.message.clone()))
    }

    pub fn open(&self, value: &str) -> AppResult<MediaDescriptor> {
        let equalizer = self.equalizer_status();
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;

        let remote = is_remote(value);
        if !remote {
            let path = Path::new(value);
            if !path.exists() {
                return Err(AppError::NotFound(path.display().to_string()));
            }
            if !path.is_file() {
                return Err(AppError::Validation(
                    "le média doit être un fichier".to_string(),
                ));
            }
        }

        if let Some(previous) = inner.player.take() {
            previous.stop();
        }

        let media = if remote {
            inner.instance.new_media_location(value)?
        } else {
            inner.instance.new_media_path(Path::new(value))?
        };

        let player = media.player()?;
        if let Some(surface) = inner.surface {
            apply_surface(&player, surface);
        }
        player.set_volume(inner.volume);
        player.set_mute(inner.muted);
        let _ = player.set_rate(inner.rate);
        let _ = player.set_equalizer(if equalizer.enabled {
            Some(&equalizer.bands)
        } else {
            None
        });

        let descriptor = if remote {
            MediaDescriptor {
                path: value.to_string(),
                title: value.to_string(),
                kind: "stream".to_string(),
                duration_ms: None,
            }
        } else {
            let path = Path::new(value);
            MediaDescriptor {
                path: value.to_string(),
                title: media_title(path),
                kind: media_kind(path).to_string(),
                duration_ms: None,
            }
        };

        inner.player = Some(player);
        inner.current = Some(descriptor.clone());
        inner.state = PlaybackState::Opening;
        Ok(descriptor)
    }

    pub fn play(&self) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_paused(false);
        player.play()?;
        inner.state = PlaybackState::Playing;
        Ok(())
    }

    pub fn pause(&self) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_paused(true);
        inner.state = PlaybackState::Paused;
        Ok(())
    }

    pub fn stop(&self) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        if let Some(player) = &inner.player {
            player.stop();
        }
        inner.state = PlaybackState::Stopped;
        Ok(())
    }

    pub fn seek(&self, position_ms: i64) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_time(position_ms.max(0));
        Ok(())
    }

    pub fn set_volume(&self, volume: i32) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let volume = volume.clamp(0, 100);
        if let Some(player) = &inner.player {
            player.set_volume(volume);
        }
        inner.volume = volume;
        if volume > 0 {
            inner.muted = false;
            if let Some(player) = &inner.player {
                player.set_mute(false);
            }
        }
        Ok(())
    }

    pub fn set_muted(&self, muted: bool) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        if let Some(player) = &inner.player {
            player.set_mute(muted);
        }
        inner.muted = muted;
        Ok(())
    }

    pub fn set_rate(&self, rate: f32) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let rate = rate.clamp(0.25, 4.0);
        if let Some(player) = &inner.player {
            player.set_rate(rate)?;
        }
        inner.rate = rate;
        Ok(())
    }

    pub fn set_aspect_ratio(&self, ratio: &str) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        let value = if ratio.eq_ignore_ascii_case("auto") {
            "0"
        } else {
            ratio
        };
        player.set_aspect_ratio(value)?;
        Ok(())
    }

    pub fn attach_surface(&self, surface: NativeSurface) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        inner.surface = Some(surface);
        if let Some(player) = &inner.player {
            apply_surface(player, surface);
        }
        Ok(())
    }

    pub fn load_subtitle(&self, path: &str) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let subtitle = Path::new(path);
        if !subtitle.is_file() {
            return Err(AppError::NotFound(subtitle.display().to_string()));
        }
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_subtitle_file(subtitle)?;
        Ok(())
    }

    pub fn set_subtitle_delay(&self, delay_ms: i64) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_subtitle_delay(delay_ms)?;
        Ok(())
    }

    pub fn set_audio_track(&self, track_id: i32) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_audio_track(track_id)?;
        Ok(())
    }

    pub fn set_subtitle_track(&self, track_id: i32) -> AppResult<()> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let player = inner
            .player
            .as_ref()
            .ok_or_else(|| AppError::Engine("aucun média chargé".to_string()))?;
        player.set_subtitle_track(track_id)?;
        Ok(())
    }

    pub fn tracks(&self) -> AppResult<TrackListing> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;
        let Some(player) = inner.player.as_ref() else {
            return Ok(TrackListing::default());
        };

        Ok(TrackListing {
            audio: player.audio_tracks().into_iter().map(map_track).collect(),
            subtitles: player
                .subtitle_tracks()
                .into_iter()
                .map(map_track)
                .collect(),
            audio_track_id: player.audio_track(),
            subtitle_track_id: player.subtitle_track(),
        })
    }

    pub fn snapshot(&self) -> AppResult<PlaybackSnapshot> {
        let mut guard = self.lock()?;
        let inner = self.require_inner(&mut guard)?;

        let (position_ms, duration_ms, playing) = match &inner.player {
            Some(player) => (
                player.time().max(0),
                player.length().max(0),
                player.is_playing(),
            ),
            None => (0, 0, false),
        };

        if matches!(inner.state, PlaybackState::Playing | PlaybackState::Paused) {
            inner.state = if playing {
                PlaybackState::Playing
            } else {
                PlaybackState::Paused
            };
        }

        Ok(PlaybackSnapshot {
            state: inner.state,
            position_ms,
            duration_ms,
            volume: inner.volume,
            muted: inner.muted,
            rate: inner.rate,
        })
    }
}

impl Default for EngineManager {
    fn default() -> Self {
        Self::new(
            &AppSettings::default(),
            std::env::temp_dir().join("vireoplayer-libvlc.log"),
        )
    }
}

fn map_track(track: Track) -> MediaTrack {
    MediaTrack {
        id: track.id,
        name: track.name,
    }
}

fn subtitle_style_arguments(settings: &AppSettings) -> Vec<String> {
    let mut arguments = vec![format!(
        "--sub-text-scale={}",
        settings.subtitle_size.clamp(50, 200)
    )];
    if let Some(color) = parse_color(&settings.subtitle_color) {
        arguments.push(format!("--freetype-color={color}"));
    }
    arguments
}

fn parse_color(value: &str) -> Option<u32> {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

fn engine_arguments(
    settings: &AppSettings,
    log_path: &Path,
    hdr_tone_mapping_supported: bool,
) -> Vec<String> {
    let mut arguments = subtitle_style_arguments(settings);
    arguments.push(format!(
        "--avcodec-hw={}",
        if settings.hardware_acceleration {
            "any"
        } else {
            "none"
        }
    ));
    if settings.hdr_tone_mapping && hdr_tone_mapping_supported {
        arguments.push("--video-filter=tone_map".to_string());
    }
    arguments.push("--file-logging".to_string());
    arguments.push(format!("--logfile={}", log_path.display()));
    arguments.push("--verbose=2".to_string());
    arguments
}

fn vlc_plugin_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/usr/lib/x86_64-linux-gnu/vlc/plugins"),
        PathBuf::from("/usr/lib/vlc/plugins"),
        PathBuf::from("/usr/local/lib/vlc/plugins"),
    ];
    if let Some(paths) = std::env::var_os("VLC_PLUGIN_PATH") {
        roots.extend(std::env::split_paths(&paths));
    }
    roots
}

fn recursive_name_contains(root: &Path, needles: &[&str]) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if needles.iter().any(|needle| name.contains(needle)) {
            return true;
        }
        if path.is_dir() && recursive_name_contains(&path, needles) {
            return true;
        }
    }
    false
}

fn direct_name_contains(root: &Path, needles: &[&str]) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        needles.iter().any(|needle| name.contains(needle))
    })
}

fn read_log_prefix(path: &Path, max_bytes: u64) -> String {
    let Ok(file) = fs::File::open(path) else {
        return String::new();
    };
    let mut buffer = Vec::new();
    if file.take(max_bytes).read_to_end(&mut buffer).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&buffer).into_owned()
}

fn detect_hdr_tone_mapping(log_path: &Path) -> bool {
    if std::env::var_os("VIREOPLAYER_FORCE_HDR_TONE_MAPPING").is_some() {
        return true;
    }

    let log = read_log_prefix(log_path, 256 * 1024);
    if log.contains("--disable-libplacebo") {
        return false;
    }
    if log.contains("--enable-libplacebo") {
        return true;
    }

    let plugin_roots = vlc_plugin_roots();
    if plugin_roots
        .iter()
        .any(|root| recursive_name_contains(root, &["tone_map", "placebo"]))
    {
        return true;
    }

    ["/usr/lib/x86_64-linux-gnu", "/usr/lib", "/usr/local/lib"]
        .iter()
        .any(|root| direct_name_contains(Path::new(root), &["libplacebo"]))
}

fn read_log_tail(path: &Path, max_bytes: u64) -> String {
    let Ok(metadata) = fs::metadata(path) else {
        return String::new();
    };
    let start = metadata.len().saturating_sub(max_bytes);
    let Ok(mut file) = fs::File::open(path) else {
        return String::new();
    };
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut buffer = Vec::new();
    if file.take(max_bytes).read_to_end(&mut buffer).is_err() {
        return String::new();
    }
    let mut text = String::from_utf8_lossy(&buffer).into_owned();
    if start > 0 {
        if let Some(index) = text.find('\n') {
            text = text[index + 1..].to_string();
        }
    }
    text.lines()
        .rev()
        .take(200)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
}

fn diagnostic_environment() -> Vec<DiagnosticEntry> {
    const KEYS: [&str; 9] = [
        "XDG_SESSION_TYPE",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "LD_LIBRARY_PATH",
        "VIREOPLAYER_LIBVLC_PATH",
        "VLC_PLUGIN_PATH",
        "LIBVA_DRIVER_NAME",
        "NVDEC",
        "GDK_BACKEND",
    ];

    KEYS.iter()
        .map(|key| DiagnosticEntry {
            name: (*key).to_string(),
            value: std::env::var(key).unwrap_or_else(|_| "non défini".to_string()),
        })
        .collect()
}

fn diagnostic_devices() -> Vec<String> {
    let mut devices = Vec::new();
    if let Ok(entries) = fs::read_dir("/dev/dri") {
        for entry in entries.flatten() {
            devices.push(entry.path().display().to_string());
        }
    }
    if devices.is_empty() {
        devices.push("aucun périphérique /dev/dri".to_string());
    }
    devices.sort();
    devices
}

fn diagnostic_vlc_modules() -> Vec<DiagnosticEntry> {
    const MODULES: [&str; 7] = [
        "libavcodec_plugin.so",
        "libvaapi_plugin.so",
        "libvaapi_drm_plugin.so",
        "libvdpau_avcodec_plugin.so",
        "libfile_logger_plugin.so",
        "libtone_map_plugin.so",
        "libplacebo_plugin.so",
    ];

    let roots = vlc_plugin_roots();
    MODULES
        .iter()
        .map(|module| DiagnosticEntry {
            name: (*module).to_string(),
            value: if roots
                .iter()
                .any(|root| recursive_name_contains(root, &[module]))
            {
                "présent".to_string()
            } else {
                "absent".to_string()
            },
        })
        .collect()
}

fn apply_surface(player: &MediaPlayer, surface: NativeSurface) {
    match surface {
        NativeSurface::X11(xid) => player.set_xwindow(xid),
        NativeSurface::Win32(hwnd) => player.set_hwnd(hwnd),
    }
}

fn is_remote(value: &str) -> bool {
    [
        "http://",
        "https://",
        "rtsp://",
        "rtmp://",
        "udp://",
        "file://",
        "content://",
        "android.resource://",
    ]
    .iter()
    .any(|prefix| value.starts_with(prefix))
}

fn media_title(path: &Path) -> String {
    path.file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

fn media_kind(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "mp3" | "aac" | "flac" | "wav" | "ogg" | "m4a" | "opus" | "wma" => "audio",
        _ => "video",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_subtitle_colors() {
        assert_eq!(parse_color("#ffffff"), Some(0x00ff_ffff));
        assert_eq!(parse_color("00ff00"), Some(0x0000_ff00));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(parse_color("couleur"), None);
    }

    #[test]
    fn builds_subtitle_style_arguments() {
        let mut settings = AppSettings::default();
        settings.subtitle_size = 150;
        settings.subtitle_color = "#ff0000".to_string();

        let arguments = subtitle_style_arguments(&settings);
        assert!(arguments.contains(&"--sub-text-scale=150".to_string()));
        assert!(arguments.contains(&"--freetype-color=16711680".to_string()));
    }

    #[test]
    fn clamps_subtitle_scale() {
        let mut settings = AppSettings::default();
        settings.subtitle_size = 500;
        assert_eq!(
            subtitle_style_arguments(&settings)
                .first()
                .map(String::as_str),
            Some("--sub-text-scale=200")
        );
    }

    #[test]
    fn default_track_listing_disables_tracks() {
        let listing = TrackListing::default();
        assert_eq!(listing.audio_track_id, -1);
        assert_eq!(listing.subtitle_track_id, -1);
        assert!(listing.audio.is_empty());
        assert!(listing.subtitles.is_empty());
    }

    #[test]
    fn enables_hardware_acceleration_and_logging() {
        let arguments = engine_arguments(
            &AppSettings::default(),
            Path::new("/tmp/vireoplayer-libvlc.log"),
            false,
        );
        assert!(arguments.contains(&"--avcodec-hw=any".to_string()));
        assert!(arguments.contains(&"--file-logging".to_string()));
        assert!(arguments.contains(&"--verbose=2".to_string()));
        assert!(arguments
            .iter()
            .any(|argument| argument == "--logfile=/tmp/vireoplayer-libvlc.log"));
        assert!(!arguments.contains(&"--video-filter=tone_map".to_string()));
    }

    #[test]
    fn disables_hardware_acceleration_when_requested() {
        let mut settings = AppSettings::default();
        settings.hardware_acceleration = false;

        let arguments =
            engine_arguments(&settings, Path::new("/tmp/vireoplayer-libvlc.log"), false);
        assert!(arguments.contains(&"--avcodec-hw=none".to_string()));
    }

    #[test]
    fn only_enables_hdr_when_supported() {
        let settings = AppSettings::default();
        let supported = engine_arguments(&settings, Path::new("/tmp/vireoplayer-libvlc.log"), true);
        let unsupported =
            engine_arguments(&settings, Path::new("/tmp/vireoplayer-libvlc.log"), false);

        assert!(supported.contains(&"--video-filter=tone_map".to_string()));
        assert!(!unsupported.contains(&"--video-filter=tone_map".to_string()));
    }

    #[test]
    fn respects_hdr_setting_when_supported() {
        let mut settings = AppSettings::default();
        settings.hdr_tone_mapping = false;

        let arguments = engine_arguments(&settings, Path::new("/tmp/vireoplayer-libvlc.log"), true);
        assert!(!arguments.contains(&"--video-filter=tone_map".to_string()));
    }
}
