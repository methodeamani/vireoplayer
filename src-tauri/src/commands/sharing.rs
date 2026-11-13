use tauri::State;

use crate::error::{AppError, AppResult};
use crate::sharing::{
    build_playlist_share_link, build_share_link, parse_share_uri, PageShareLink, ParsedShareLink,
    PlaylistShareLink, SharedPage, SharedPlaylist,
};
use crate::state::AppState;

fn current_user_id(state: &State<'_, AppState>) -> AppResult<String> {
    Ok(state.db.settings_get_all()?.user_id)
}

#[tauri::command]
pub fn create_page_share_link(
    state: State<'_, AppState>,
    page_id: String,
) -> AppResult<PageShareLink> {
    let user_id = current_user_id(&state)?;
    let page = state
        .db
        .pages_get(&page_id)?
        .ok_or_else(|| AppError::NotFound(format!("page {page_id}")))?;
    if page.visibility != "public" && page.user_id != user_id {
        return Err(AppError::NotFound(format!("page {page_id}")));
    }
    let settings = state.db.settings_get_all()?;
    let shared = SharedPage::from_user_page(&page, &settings.profile_name);
    build_share_link(&shared)
}

#[tauri::command]
pub fn create_playlist_share_link(
    state: State<'_, AppState>,
    playlist_id: i64,
) -> AppResult<PlaylistShareLink> {
    let settings = state.db.settings_get_all()?;
    if !settings.share_playlists {
        return Err(AppError::Unsupported(
            "le partage de playlists est désactivé dans les paramètres".to_string(),
        ));
    }
    let playlist = state
        .db
        .playlists_list()?
        .into_iter()
        .find(|playlist| playlist.id == playlist_id)
        .ok_or_else(|| AppError::NotFound(format!("playlist {playlist_id}")))?;
    let items = state.db.playlist_items(playlist_id)?;
    let shared = SharedPlaylist::from_playlist(
        &playlist,
        &items,
        &settings.user_id,
        &settings.profile_name,
    );
    build_playlist_share_link(&shared)
}

#[tauri::command]
pub fn parse_page_share_link(uri: String) -> AppResult<ParsedShareLink> {
    parse_share_uri(&uri)
}

#[tauri::command]
pub async fn cache_page_share_link(
    state: State<'_, AppState>,
    uri: String,
) -> AppResult<SharedPage> {
    let parsed = parse_share_uri(&uri)?;
    match parsed {
        ParsedShareLink::Payload { page } => {
            state.db.remote_page_upsert(&page, &uri)?;
            Ok(page)
        }
        ParsedShareLink::Reference {
            owner_id, page_id, ..
        } => {
            let user_id = current_user_id(&state)?;
            if let Some(page) = state.db.pages_get(&page_id)? {
                if page.user_id == owner_id
                    && (page.visibility == "public" || page.user_id == user_id)
                {
                    let settings = state.db.settings_get_all()?;
                    let shared = SharedPage::from_user_page(&page, &settings.profile_name);
                    state.db.remote_page_upsert(&shared, &uri)?;
                    return Ok(shared);
                }
            }

            let identity = state.identity.get_identity();
            let follow = state.db.following_get(&owner_id)?;
            let shared = state
                .peer_manager
                .fetch_page(
                    &identity,
                    &owner_id,
                    &page_id,
                    follow.is_some(),
                    follow.as_ref().map(|user| user.followed_at.as_str()),
                )
                .await
                .map_err(|error| {
                    AppError::Unsupported(format!("page distante indisponible : {error}"))
                })?;
            state.db.remote_page_upsert(&shared, &uri)?;
            Ok(shared)
        }
    }
}

#[tauri::command]
pub fn get_cached_page(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
) -> AppResult<Option<SharedPage>> {
    state.db.remote_page_get(&owner_id, &page_id)
}

#[tauri::command]
pub fn list_cached_pages(state: State<'_, AppState>) -> AppResult<Vec<SharedPage>> {
    state.db.remote_pages_list(100)
}
