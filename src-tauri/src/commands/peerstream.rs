use tauri::State;

use crate::error::AppResult;
use crate::peerstream::{InteractionAction, PageInteractions, PeerInfo, PeerNetworkStatus};
use crate::sharing::SharedPage;
use crate::state::AppState;

#[tauri::command]
pub fn list_peers(state: State<'_, AppState>) -> Vec<PeerInfo> {
    state.peer_manager.list_peers()
}

#[tauri::command]
pub fn peer_network_status(state: State<'_, AppState>) -> PeerNetworkStatus {
    state.peer_manager.status()
}

#[tauri::command]
pub async fn fetch_remote_page(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
) -> AppResult<SharedPage> {
    let identity = state.identity.get_identity();
    let follow = state.db.following_get(&owner_id)?;
    let page = state
        .peer_manager
        .fetch_page(
            &identity,
            &owner_id,
            &page_id,
            follow.is_some(),
            follow.as_ref().map(|user| user.followed_at.as_str()),
        )
        .await?;
    let source = format!("vireoplayer://page/{owner_id}/{page_id}?v=1");
    state.db.remote_page_upsert(&page, &source)?;
    Ok(page)
}

async fn send_remote_interaction(
    state: &AppState,
    owner_id: String,
    page_id: String,
    action: InteractionAction,
    content: String,
) -> AppResult<PageInteractions> {
    let identity = state.identity.get_identity();
    let follow = state.db.following_get(&owner_id)?;
    let settings = state.db.settings_get_all()?;
    state
        .peer_manager
        .send_interaction(
            &identity,
            &owner_id,
            &page_id,
            action,
            &content,
            &settings.profile_name,
            follow.is_some(),
            follow.as_ref().map(|user| user.followed_at.as_str()),
        )
        .await
}

#[tauri::command]
pub async fn fetch_remote_interactions(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
) -> AppResult<PageInteractions> {
    let identity = state.identity.get_identity();
    let follow = state.db.following_get(&owner_id)?;
    let settings = state.db.settings_get_all()?;
    state
        .peer_manager
        .fetch_interactions(
            &identity,
            &owner_id,
            &page_id,
            &settings.profile_name,
            follow.is_some(),
            follow.as_ref().map(|user| user.followed_at.as_str()),
        )
        .await
}

#[tauri::command]
pub async fn set_remote_page_like(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
    liked: bool,
) -> AppResult<PageInteractions> {
    send_remote_interaction(
        state.inner(),
        owner_id,
        page_id,
        if liked {
            InteractionAction::Like
        } else {
            InteractionAction::Unlike
        },
        String::new(),
    )
    .await
}

#[tauri::command]
pub async fn comment_remote_page(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
    content: String,
) -> AppResult<PageInteractions> {
    let content = content.trim().to_string();
    if content.is_empty() {
        return Err(crate::error::AppError::Validation(
            "le commentaire ne peut pas être vide".to_string(),
        ));
    }
    if content.chars().count() > 1000 {
        return Err(crate::error::AppError::Validation(
            "le commentaire ne peut pas dépasser 1000 caractères".to_string(),
        ));
    }
    send_remote_interaction(
        state.inner(),
        owner_id,
        page_id,
        InteractionAction::Comment,
        content,
    )
    .await
}

#[tauri::command]
pub fn remote_page_bookmarked(
    state: State<'_, AppState>,
    _owner_id: String,
    page_id: String,
) -> AppResult<bool> {
    let user_id = state.db.settings_get_all()?.user_id;
    state.db.page_bookmarked(&page_id, &user_id)
}

#[tauri::command]
pub fn set_remote_page_bookmark(
    state: State<'_, AppState>,
    owner_id: String,
    page_id: String,
    saved: bool,
) -> AppResult<bool> {
    let page = state
        .db
        .remote_page_get(&owner_id, &page_id)?
        .ok_or_else(|| crate::error::AppError::NotFound(format!("page {page_id}")))?;
    let user_id = state.db.settings_get_all()?.user_id;
    state
        .db
        .page_bookmark(&page.page_id, &user_id, &page.title, saved)?;
    Ok(saved)
}
