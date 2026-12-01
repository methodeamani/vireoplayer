use crate::cloud::{
    cloud_clear_destination, cloud_get_destination, cloud_set_destination, download_backup_cloud,
    list_backups_cloud, upload_backup_cloud, CloudBackupInfo, CloudDestination,
};
use crate::error::{AppError, AppResult};
use crate::security;
use crate::state::AppState;
use tauri::{AppHandle, Manager, State};

/// Configure la destination de sauvegarde cloud (identifiants chiffrés au repos).
#[tauri::command]
pub async fn cloud_configure(
    state: State<'_, AppState>,
    app: AppHandle,
    destination: CloudDestination,
) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    cloud_set_destination(database, &identity_key, &destination)
}

/// Récupère la destination cloud configurée (sans les identifiants bruts côté UI).
#[tauri::command]
pub async fn cloud_get_config(
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<Option<CloudDestination>> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    cloud_get_destination(database, &identity_key)
}

/// Teste l'accessibilité de la destination configurée.
#[tauri::command]
pub async fn cloud_test_connection(state: State<'_, AppState>, app: AppHandle) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    let destination = cloud_get_destination(database, &identity_key)?
        .ok_or_else(|| AppError::NotFound("aucune destination cloud configurée".to_string()))?;
    crate::cloud::test_destination(&destination).await
}

/// Exporte et envoie la sauvegarde chiffrée vers la destination cloud.
#[tauri::command]
pub async fn cloud_upload_backup(
    state: State<'_, AppState>,
    app: AppHandle,
    password: String,
) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    upload_backup_cloud(database, &identity_key, &password).await
}

/// Télécharge la sauvegarde chiffrée depuis la destination et l'importe.
#[tauri::command]
pub async fn cloud_download_backup(
    state: State<'_, AppState>,
    app: AppHandle,
    password: String,
    name: Option<String>,
) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    download_backup_cloud(database, &identity_key, &password, name.as_deref()).await
}

/// Liste les sauvegardes disponibles sur la destination.
#[tauri::command]
pub async fn cloud_list_backups(
    state: State<'_, AppState>,
    app: AppHandle,
) -> AppResult<Vec<CloudBackupInfo>> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    list_backups_cloud(database, &identity_key).await
}

/// Supprime la configuration cloud.
#[tauri::command]
pub async fn cloud_clear(state: State<'_, AppState>) -> AppResult<()> {
    cloud_clear_destination(&state.db)
}
