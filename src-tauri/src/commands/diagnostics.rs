use tauri::State;

use crate::media::DiagnosticsReport;
use crate::state::AppState;

#[tauri::command]
pub fn diagnostics_report(state: State<'_, AppState>) -> DiagnosticsReport {
    state.media.diagnostics()
}
