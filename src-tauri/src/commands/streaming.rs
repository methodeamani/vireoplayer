use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::streaming::{validate_stream_url, StreamInfo, StreamSource};

#[tauri::command]
pub fn streaming_validate_url(url: String) -> AppResult<StreamInfo> {
    validate_stream_url(&url).map_err(AppError::from)
}

#[tauri::command]
pub fn streaming_sources(state: State<'_, AppState>) -> AppResult<Vec<StreamSource>> {
    state.db.streaming_sources()
}

#[tauri::command]
pub fn streaming_add_source(
    state: State<'_, AppState>,
    name: String,
    url: String,
) -> AppResult<StreamSource> {
    let info = validate_stream_url(&url).map_err(AppError::from)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("le nom du flux est vide".to_string()));
    }
    let kind = stream_kind(&info.url, &info.scheme);
    state.db.streaming_add_source(name, &info.url, kind)
}

#[tauri::command]
pub fn streaming_remove_source(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.streaming_remove_source(id)
}

fn stream_kind(url: &str, scheme: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.contains(".m3u8") {
        "hls"
    } else if lower.contains(".mpd") {
        "dash"
    } else if scheme == "rtsp" {
        "rtsp"
    } else if scheme == "rtmp" {
        "rtmp"
    } else {
        "stream"
    }
}
