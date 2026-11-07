use tauri::State;

use crate::error::AppResult;
use crate::following::FollowingUser;
use crate::state::AppState;

#[tauri::command]
pub fn following_list(state: State<'_, AppState>) -> AppResult<Vec<FollowingUser>> {
    state.db.following_list()
}

#[tauri::command]
pub fn following_add(
    state: State<'_, AppState>,
    user_id: String,
    display_name: Option<String>,
    public_key: Option<String>,
) -> AppResult<FollowingUser> {
    state.db.following_add(
        &user_id,
        display_name.as_deref().unwrap_or(""),
        public_key.as_deref().unwrap_or(""),
    )
}

#[tauri::command]
pub fn following_remove(state: State<'_, AppState>, user_id: String) -> AppResult<bool> {
    state.db.following_remove(&user_id)
}
