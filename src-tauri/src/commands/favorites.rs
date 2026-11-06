use tauri::State;

use crate::error::{AppError, AppResult};
use crate::favorites::Favorite;
use crate::state::AppState;

#[tauri::command]
pub fn favorites_list(state: State<'_, AppState>) -> AppResult<Vec<Favorite>> {
    state.db.favorites_list()
}

#[tauri::command]
pub fn favorites_add(
    state: State<'_, AppState>,
    path: String,
    title: String,
    kind: String,
) -> AppResult<Favorite> {
    if path.trim().is_empty() {
        return Err(AppError::Validation("chemin vide".to_string()));
    }
    state
        .db
        .favorite_add(path.trim(), title.trim(), kind.trim())
}

#[tauri::command]
pub fn favorites_remove(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.db.favorite_remove(&path)
}
