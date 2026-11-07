use tauri::State;

use crate::error::AppResult;
use crate::identity::{IdentityStatus, UserIdentity};
use crate::state::AppState;

#[tauri::command]
pub fn get_user_identity(state: State<'_, AppState>) -> AppResult<UserIdentity> {
    Ok(state.identity.get_identity())
}

#[tauri::command]
pub fn regenerate_identity(state: State<'_, AppState>) -> AppResult<()> {
    state.identity.regenerate()?;
    Ok(())
}

#[tauri::command]
pub fn get_identity_status(state: State<'_, AppState>) -> AppResult<IdentityStatus> {
    Ok(state.identity.get_status())
}