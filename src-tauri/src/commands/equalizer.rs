use tauri::State;

use crate::equalizer::EqualizerStatus;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[tauri::command]
pub fn equalizer_status(state: State<'_, AppState>) -> EqualizerStatus {
    state.media.equalizer_status()
}

#[tauri::command]
pub fn equalizer_set_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> AppResult<EqualizerStatus> {
    state.media.set_equalizer_enabled(enabled)
}

#[tauri::command]
pub fn equalizer_set_preset(
    state: State<'_, AppState>,
    preset: String,
) -> AppResult<EqualizerStatus> {
    state.media.set_equalizer_preset(&preset)
}

#[tauri::command]
pub fn equalizer_set_band(
    state: State<'_, AppState>,
    band_index: usize,
    gain: f32,
) -> AppResult<EqualizerStatus> {
    state.media.set_equalizer_band(band_index, gain)
}

#[tauri::command]
pub fn equalizer_set_bands(
    state: State<'_, AppState>,
    bands: Vec<f32>,
) -> AppResult<EqualizerStatus> {
    let bands: [f32; 10] = bands
        .try_into()
        .map_err(|_| AppError::Validation("l'égaliseur attend 10 bandes".to_string()))?;
    state.media.set_equalizer_bands(bands)
}
