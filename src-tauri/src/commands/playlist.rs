use std::path::Path;

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::playlist::{
    parse_m3u, render_m3u, validate_playlist_name, PlaylistItem, PlaylistSummary,
};
use crate::state::AppState;

#[tauri::command]
pub fn playlist_list(state: State<'_, AppState>) -> AppResult<Vec<PlaylistSummary>> {
    state.db.playlists_list()
}

#[tauri::command]
pub fn playlist_create(state: State<'_, AppState>, name: String) -> AppResult<PlaylistSummary> {
    let name = validate_playlist_name(&name)?;
    state.db.playlist_create(&name)
}

#[tauri::command]
pub fn playlist_rename(state: State<'_, AppState>, id: i64, name: String) -> AppResult<()> {
    let name = validate_playlist_name(&name)?;
    state.db.playlist_rename(id, &name)
}

#[tauri::command]
pub fn playlist_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.playlist_delete(id)
}

#[tauri::command]
pub fn playlist_items(
    state: State<'_, AppState>,
    playlist_id: i64,
) -> AppResult<Vec<PlaylistItem>> {
    state.db.playlist_items(playlist_id)
}

#[tauri::command]
pub fn playlist_add_item(
    state: State<'_, AppState>,
    playlist_id: i64,
    path: String,
    title: String,
    kind: String,
) -> AppResult<PlaylistItem> {
    if path.trim().is_empty() {
        return Err(AppError::Validation("chemin vide".to_string()));
    }
    let title = title.trim();
    let title = if title.is_empty() {
        Path::new(&path)
            .file_stem()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone())
    } else {
        title.to_string()
    };
    state
        .db
        .playlist_add_item(playlist_id, &path, &title, &kind)
}

#[tauri::command]
pub fn playlist_remove_item(state: State<'_, AppState>, item_id: i64) -> AppResult<()> {
    state.db.playlist_remove_item(item_id)
}

#[derive(Debug, serde::Deserialize)]
pub struct NewPlaylistItem {
    pub path: String,
    pub title: String,
    pub kind: String,
}

#[tauri::command]
pub fn playlist_add_items(
    state: State<'_, AppState>,
    playlist_id: i64,
    items: Vec<NewPlaylistItem>,
) -> AppResult<Vec<PlaylistItem>> {
    let mut added = Vec::with_capacity(items.len());
    for item in items {
        if item.path.trim().is_empty() {
            continue;
        }
        let title = item.title.trim();
        let title = if title.is_empty() {
            Path::new(&item.path)
                .file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_else(|| item.path.clone())
        } else {
            title.to_string()
        };
        added.push(
            state
                .db
                .playlist_add_item(playlist_id, &item.path, &title, &item.kind)?,
        );
    }
    Ok(added)
}

#[tauri::command]
pub fn playlist_reorder(
    state: State<'_, AppState>,
    playlist_id: i64,
    item_ids: Vec<i64>,
) -> AppResult<()> {
    state.db.playlist_reorder(playlist_id, &item_ids)
}

#[tauri::command]
pub fn playlist_import_m3u(state: State<'_, AppState>, path: String) -> AppResult<PlaylistSummary> {
    let playlist_path = Path::new(&path);
    if !playlist_path.is_file() {
        return Err(AppError::NotFound(path));
    }

    let content = std::fs::read_to_string(playlist_path)?;
    let entries = parse_m3u(&content, playlist_path.parent());
    if entries.is_empty() {
        return Err(AppError::Validation(
            "la playlist ne contient aucun média".to_string(),
        ));
    }

    let name = playlist_path
        .file_stem()
        .map(|value| value.to_string_lossy().trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Playlist importée".to_string());
    let name = validate_playlist_name(&name)?;
    let summary = state.db.playlist_create(&name)?;

    for entry in entries {
        let kind = crate::library::media_kind(Path::new(&entry.path));
        state
            .db
            .playlist_add_item(summary.id, &entry.path, &entry.title, kind)?;
    }

    state
        .db
        .playlists_list()?
        .into_iter()
        .find(|playlist| playlist.id == summary.id)
        .ok_or_else(|| AppError::NotFound(format!("playlist {}", summary.id)))
}

#[tauri::command]
pub fn playlist_export_m3u(
    state: State<'_, AppState>,
    playlist_id: i64,
    path: String,
) -> AppResult<()> {
    let items = state.db.playlist_items(playlist_id)?;
    let content = render_m3u(&items);
    std::fs::write(path, content)?;
    Ok(())
}
