use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::streaming::{
    fetch_m3u_entries, fetch_stream_metadata, platform_info, resolve_stream_url,
    validate_stream_url, ytdlp_status, StreamInfo, StreamM3uEntry, StreamMetadata,
    StreamPlatformInfo, StreamSource, YtdlpStatus,
};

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

#[tauri::command]
pub fn streaming_import_m3u(url: String) -> AppResult<Vec<StreamM3uEntry>> {
    fetch_m3u_entries(&url).map_err(AppError::from)
}

#[tauri::command]
pub fn streaming_platform(url: String) -> StreamPlatformInfo {
    platform_info(&url)
}

#[tauri::command]
pub fn streaming_ytdlp_status() -> YtdlpStatus {
    ytdlp_status()
}

#[tauri::command]
pub fn streaming_resolve(url: String) -> AppResult<String> {
    resolve_stream_url(&url).map_err(AppError::from)
}

#[tauri::command]
pub fn streaming_metadata(url: String) -> AppResult<StreamMetadata> {
    fetch_stream_metadata(&url).map_err(AppError::from)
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
