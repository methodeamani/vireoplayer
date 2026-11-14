use tauri::{AppHandle, Emitter, State};

use crate::camera::{CameraFrame, CameraPreviewInfo, FRAME_EVENT};
use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn camera_start(app: AppHandle, state: State<'_, AppState>) -> AppResult<CameraPreviewInfo> {
    state.camera.start(move |frame: CameraFrame| {
        let _ = app.emit(FRAME_EVENT, frame);
    })
}

#[tauri::command]
pub fn camera_stop(state: State<'_, AppState>) -> AppResult<()> {
    state.camera.stop()
}
