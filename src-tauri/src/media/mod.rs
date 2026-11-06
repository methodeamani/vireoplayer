use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use libvlc_bridge::{MediaPlayer, Track, Vlc};
use serde::{Deserialize, Serialize};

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
}

impl EngineManager {
    pub fn new(settings: &AppSettings) -> Self {
        let arguments = subtitle_style_arguments(settings);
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
                            volume: 80,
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
                        }
                    }
                    Err(error) => Self::unavailable(format!(
                        "Impossible de créer une instance libVLC : {error}"
                    )),
                }
            }
            Err(error) => Self::unavailable(error.to_string()),
        }
    }

    fn unavailable(message: String) -> Self {
        Self {
            inner: Mutex::new(None),
            status: EngineStatus {
                available: false,
                backend: "libvlc".to_string(),
                version: None,
                message,
            },
        }
    }

    pub fn status(&self) -> EngineStatus {
        self.status.clone()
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
        Self::new(&AppSettings::default())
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

fn apply_surface(player: &MediaPlayer, surface: NativeSurface) {
    match surface {
        NativeSurface::X11(xid) => player.set_xwindow(xid),
        NativeSurface::Win32(hwnd) => player.set_hwnd(hwnd),
    }
}

fn is_remote(value: &str) -> bool {
    [
        "http://", "https://", "rtsp://", "rtmp://", "udp://", "file://",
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
}
