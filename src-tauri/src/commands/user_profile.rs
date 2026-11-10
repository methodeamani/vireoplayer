use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::settings::AppSettings;
use crate::state::AppState;

/**
 * Commande : Obtenir le profil utilisateur actuel
 */
#[tauri::command]
pub fn get_user_profile(state: State<'_, AppState>) -> AppResult<AppSettings> {
    state.db.settings_get_all()
}

/**
 * Commande : Mettre à jour le profil utilisateur
 */
#[tauri::command]
pub fn set_user_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    profile: AppSettings,
) -> AppResult<()> {
    state.db.settings_save(&profile)?;
    // Émettre un événement pour notifier le frontend
    let _ = app.emit("user-profile-updated", profile);
    Ok(())
}
