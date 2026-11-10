use tauri::State;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::peerstream::{LiveSessionInfo, LiveSignalEnvelope, LiveSignalPayload};
use crate::state::AppState;

const MAX_LIVE_TITLE_CHARS: usize = 120;

#[tauri::command]
pub fn live_create_session(
    state: State<'_, AppState>,
    title: String,
) -> AppResult<LiveSessionInfo> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::Validation(
            "le titre du direct ne peut pas être vide".to_string(),
        ));
    }
    if title.chars().count() > MAX_LIVE_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "le titre du direct ne peut pas dépasser {MAX_LIVE_TITLE_CHARS} caractères"
        )));
    }
    let identity = state.identity.get_identity();
    let settings = state.db.settings_get_all()?;
    let display_name = if settings.profile_name.trim().is_empty() {
        identity.id.clone()
    } else {
        settings.profile_name
    };
    state.live_sessions.create_session(
        Uuid::new_v4().to_string(),
        identity.id,
        display_name,
        identity.public_key,
        title.to_string(),
    )
}

#[tauri::command]
pub fn live_stop_session(state: State<'_, AppState>, session_id: String) -> AppResult<()> {
    state.live_sessions.stop_session(&session_id)
}

#[tauri::command]
pub fn live_session_status(
    state: State<'_, AppState>,
    session_id: String,
) -> Option<LiveSessionInfo> {
    state.live_sessions.session_info(&session_id)
}

#[tauri::command]
pub fn live_viewers(state: State<'_, AppState>, session_id: String) -> Vec<String> {
    state.live_sessions.viewer_ids(&session_id)
}

#[tauri::command]
pub fn live_poll_signals(
    state: State<'_, AppState>,
    session_id: String,
) -> Vec<LiveSignalEnvelope> {
    let identity = state.identity.get_identity();
    state.live_sessions.poll_signals(&session_id, &identity.id)
}

#[tauri::command]
pub async fn live_list_sessions(state: State<'_, AppState>) -> AppResult<Vec<LiveSessionInfo>> {
    let identity = state.identity.get_identity();
    let manager = state.peer_manager.clone();
    let mut sessions = state.live_sessions.list_sessions();
    sessions.retain(|session| session.broadcaster_id != identity.id);
    let peers = state.peer_manager.list_peers();
    let mut tasks = tokio::task::JoinSet::new();
    for peer in peers.into_iter().take(64) {
        let manager = manager.clone();
        let identity = identity.clone();
        tasks.spawn(async move {
            manager
                .fetch_live_sessions(&identity, &peer.peer_id)
                .await
                .unwrap_or_default()
        });
    }
    while let Some(result) = tasks.join_next().await {
        if let Ok(remote) = result {
            sessions.extend(remote);
        }
    }
    sessions.sort_by(|left, right| {
        left.broadcaster_name
            .to_lowercase()
            .cmp(&right.broadcaster_name.to_lowercase())
    });
    Ok(sessions)
}

#[tauri::command]
pub async fn live_join_session(
    state: State<'_, AppState>,
    session_id: String,
    broadcaster_id: String,
) -> AppResult<LiveSessionInfo> {
    let identity = state.identity.get_identity();
    let (session, broadcaster_public_key) = state
        .peer_manager
        .join_live_session(&identity, &broadcaster_id, &session_id)
        .await?;
    state.live_sessions.register_joined_session(
        &session.session_id,
        &session.broadcaster_id,
        &broadcaster_public_key,
        &identity.id,
        &identity.public_key,
    )?;
    Ok(session)
}

#[tauri::command]
pub async fn live_send_signal(
    state: State<'_, AppState>,
    target_id: String,
    session_id: String,
    payload: LiveSignalPayload,
) -> AppResult<()> {
    let identity = state.identity.get_identity();
    state
        .peer_manager
        .send_live_signal(&identity, &target_id, &session_id, &payload)
        .await
}
