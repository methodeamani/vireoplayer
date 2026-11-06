use tauri::State;

use crate::error::AppResult;
use crate::history::HistoryEntry;
use crate::state::AppState;

#[tauri::command]
pub fn history_list(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> AppResult<Vec<HistoryEntry>> {
    state.db.history_list(limit.unwrap_or(20))
}

#[tauri::command]
pub fn history_record(
    state: State<'_, AppState>,
    path: String,
    title: String,
    kind: String,
    position_ms: i64,
    duration_ms: i64,
) -> AppResult<()> {
    state
        .db
        .history_record(&path, &title, &kind, position_ms.max(0), duration_ms.max(0))
}

#[tauri::command]
pub fn history_get(state: State<'_, AppState>, path: String) -> AppResult<Option<HistoryEntry>> {
    state.db.history_get(&path)
}

#[tauri::command]
pub fn history_clear(state: State<'_, AppState>) -> AppResult<()> {
    state.db.history_clear()
}
