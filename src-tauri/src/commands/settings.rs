use tauri::State;

use crate::error::AppResult;
use crate::settings::AppSettings;
use crate::state::AppState;

#[tauri::command]
pub fn settings_get_all(state: State<'_, AppState>) -> AppResult<AppSettings> {
    state.db.settings_get_all()
}

#[tauri::command]
pub fn settings_save(state: State<'_, AppState>, settings: AppSettings) -> AppResult<()> {
    state.db.settings_save(&settings)?;
    state.media.reconfigure(&settings)
}
