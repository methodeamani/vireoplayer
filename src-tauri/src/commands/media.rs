use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tauri::{AppHandle, State, WebviewWindow};

use crate::error::{AppError, AppResult};
use crate::media::{EngineStatus, MediaDescriptor, NativeSurface, PlaybackSnapshot, TrackListing};
use crate::state::AppState;
use crate::streaming::validate_stream_url;

#[tauri::command]
pub fn engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.media.status()
}

#[tauri::command]
pub fn open_media(state: State<'_, AppState>, path: String) -> AppResult<MediaDescriptor> {
    state.media.open(&path)
}

#[tauri::command]
pub fn open_stream(state: State<'_, AppState>, url: String) -> AppResult<MediaDescriptor> {
    validate_stream_url(&url)?;
    state.media.open(&url)
}

#[tauri::command]
pub fn play(state: State<'_, AppState>) -> AppResult<()> {
    state.media.play()
}

#[tauri::command]
pub fn pause(state: State<'_, AppState>) -> AppResult<()> {
    state.media.pause()
}

#[tauri::command]
pub fn stop(state: State<'_, AppState>) -> AppResult<()> {
    state.media.stop()
}

#[tauri::command]
pub fn seek(state: State<'_, AppState>, position_ms: i64) -> AppResult<()> {
    state.media.seek(position_ms)
}

#[tauri::command]
pub fn set_volume(state: State<'_, AppState>, volume: i32) -> AppResult<()> {
    state.media.set_volume(volume)
}

#[tauri::command]
pub fn set_muted(state: State<'_, AppState>, muted: bool) -> AppResult<()> {
    state.media.set_muted(muted)
}

#[tauri::command]
pub fn set_rate(state: State<'_, AppState>, rate: f32) -> AppResult<()> {
    state.media.set_rate(rate)
}

#[tauri::command]
pub fn set_aspect_ratio(state: State<'_, AppState>, ratio: String) -> AppResult<()> {
    state.media.set_aspect_ratio(&ratio)
}

#[tauri::command]
pub fn get_playback_state(state: State<'_, AppState>) -> AppResult<PlaybackSnapshot> {
    state.media.snapshot()
}

#[tauri::command]
pub fn attach_video_surface(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> AppResult<()> {
    #[cfg(target_os = "linux")]
    {
        let _ = &window;
        if let Some(xid) = crate::video_surface::attach(&app)? {
            return state.media.attach_surface(NativeSurface::X11(xid));
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = &app;
    }

    let handle = window
        .window_handle()
        .map_err(|error| AppError::Engine(format!("surface indisponible : {error}")))?;

    let surface = match handle.as_raw() {
        RawWindowHandle::Xlib(handle) => NativeSurface::X11(handle.window as u32),
        RawWindowHandle::Win32(handle) => NativeSurface::Win32(handle.hwnd.get()),
        RawWindowHandle::AndroidNdk(_) => {
            return Err(AppError::Unsupported(
                "la sortie vidéo native Android nécessite encore l'intégration du SDK libVLC Android"
                    .to_string(),
            ));
        }
        RawWindowHandle::Wayland(_) => {
            return Err(AppError::Unsupported(
                "Wayland n'est pas encore pris en charge ; lancez VireoPlayer avec GDK_BACKEND=x11"
                    .to_string(),
            ));
        }
        _ => {
            return Err(AppError::Unsupported(
                "cette plateforme ne fournit pas de surface vidéo native".to_string(),
            ));
        }
    };

    state.media.attach_surface(surface)
}

#[tauri::command]
pub fn set_video_surface(
    app: AppHandle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    visible: bool,
) -> AppResult<()> {
    #[cfg(target_os = "linux")]
    {
        app.run_on_main_thread(move || {
            crate::video_surface::set_geometry(x, y, width, height, visible);
        })
        .map_err(|error| AppError::Engine(format!("surface vidéo : {error}")))?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, x, y, width, height, visible);
    }
    Ok(())
}

#[tauri::command]
pub fn load_subtitle(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.media.load_subtitle(&path)
}

#[tauri::command]
pub fn set_subtitle_delay(state: State<'_, AppState>, delay_ms: i64) -> AppResult<()> {
    state.media.set_subtitle_delay(delay_ms)
}

#[tauri::command]
pub fn media_tracks(state: State<'_, AppState>) -> AppResult<TrackListing> {
    state.media.tracks()
}

#[tauri::command]
pub fn set_audio_track(state: State<'_, AppState>, track_id: i32) -> AppResult<()> {
    state.media.set_audio_track(track_id)
}

#[tauri::command]
pub fn set_subtitle_track(state: State<'_, AppState>, track_id: i32) -> AppResult<()> {
    state.media.set_subtitle_track(track_id)
}

#[tauri::command]
pub fn subtitle_save_srt(path: String, content: String) -> AppResult<()> {
    std::fs::write(path, content)?;
    Ok(())
}
