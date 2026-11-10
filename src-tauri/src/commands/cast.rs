use std::path::PathBuf;

use tauri::State;

use crate::cast::{CastStatus, DEFAULT_BITRATE_KBPS, DEFAULT_PORT};
use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub async fn cast_start(
    state: State<'_, AppState>,
    files: Vec<String>,
    port: Option<u16>,
    bitrate_kbps: Option<u32>,
) -> AppResult<CastStatus> {
    let files = files.into_iter().map(PathBuf::from).collect();
    state
        .cast
        .start(
            files,
            port.unwrap_or(DEFAULT_PORT),
            bitrate_kbps.unwrap_or(DEFAULT_BITRATE_KBPS),
        )
        .await
}

#[tauri::command]
pub fn cast_stop(state: State<'_, AppState>) -> AppResult<CastStatus> {
    state.cast.stop()
}

#[tauri::command]
pub fn cast_status(state: State<'_, AppState>) -> CastStatus {
    state.cast.status()
}

#[tauri::command]
pub fn cast_add_files(state: State<'_, AppState>, files: Vec<String>) -> AppResult<CastStatus> {
    let files = files.into_iter().map(PathBuf::from).collect();
    state.cast.add_files(files)
}
