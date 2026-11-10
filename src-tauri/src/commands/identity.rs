use tauri::State;

use crate::error::AppResult;
use crate::identity::{
    create_identity_link, parse_identity_link as parse_link, IdentityLink, IdentityStatus,
    UserIdentity,
};
use crate::state::AppState;

#[tauri::command]
pub fn get_user_identity(state: State<'_, AppState>) -> AppResult<UserIdentity> {
    Ok(state.identity.get_identity())
}

#[tauri::command]
pub fn regenerate_identity(state: State<'_, AppState>) -> AppResult<()> {
    let identity = state.identity.regenerate()?;
    state.db.identity_replace(&identity)?;
    Ok(())
}

#[tauri::command]
pub fn get_identity_status(state: State<'_, AppState>) -> AppResult<IdentityStatus> {
    Ok(state.identity.get_status())
}

#[tauri::command]
pub fn get_identity_link(state: State<'_, AppState>) -> AppResult<IdentityLink> {
    let identity = state.identity.get_identity();
    let settings = state.db.settings_get_all()?;
    create_identity_link(&identity, &settings.profile_name)
}

#[tauri::command]
pub fn parse_identity_link(uri: String) -> AppResult<IdentityLink> {
    parse_link(&uri)
}
