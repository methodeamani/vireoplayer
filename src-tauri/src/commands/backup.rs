use crate::backup::{export_backup, import_backup};
use crate::error::{AppError, AppResult};
use crate::security;
use crate::state::AppState;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

/// Statut du partage de sauvegarde sur le réseau local.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupShareStatus {
    pub active: bool,
    pub size: usize,
}

fn refresh_identity(state: &AppState) -> AppResult<()> {
    if let Some(identity) = state.db.identity_get()? {
        state.identity.set_identity(identity)?;
    }
    Ok(())
}

/// Exporte toutes les données utilisateur vers un blob chiffré
#[tauri::command]
pub async fn backup_export(
    password: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<Vec<u8>> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    export_backup(database, &identity_key, &password)
}

/// Importe les données utilisateur depuis un blob chiffré
#[tauri::command]
pub async fn backup_import(
    password: String,
    data: Vec<u8>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    import_backup(database, &identity_key, &password, &data)?;
    refresh_identity(&state)
}

/// Active le partage chiffré de la sauvegarde sur le réseau local.
#[tauri::command]
pub async fn backup_share_start(
    password: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<usize> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    let blob = export_backup(database, &identity_key, &password)?;
    state.set_share_backup(blob.clone());
    Ok(blob.len())
}

/// Désactive le partage de sauvegarde.
#[tauri::command]
pub async fn backup_share_stop(state: State<'_, AppState>) -> AppResult<()> {
    state.clear_share_backup();
    Ok(())
}

/// Statut du partage de sauvegarde.
#[tauri::command]
pub async fn backup_share_status(state: State<'_, AppState>) -> AppResult<BackupShareStatus> {
    Ok(BackupShareStatus {
        active: state.share_backup_len().is_some(),
        size: state.share_backup_len().unwrap_or(0),
    })
}

/// Récupère une sauvegarde chiffrée depuis un pair sur le réseau local et l'importe.
#[tauri::command]
pub async fn pull_remote_backup(
    peer_id: String,
    password: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<()> {
    let manager = state.peer_manager.clone();
    let identity = state.identity.get_identity();
    let blob = manager.fetch_backup(&identity, &peer_id).await?;
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    import_backup(database, &identity_key, &password, &blob)?;
    refresh_identity(&state)
}
