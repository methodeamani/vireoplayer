use chrono::Utc;
use qrcode::render::svg;
use qrcode::QrCode;
use tauri::State;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

fn default_true() -> bool {
    true
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePageRequest {
    pub title: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default)]
    pub avatar_url: String,
    #[serde(default)]
    pub support_url: String,
    #[serde(default)]
    pub links: Vec<String>,
    #[serde(default = "default_true")]
    pub show_favorites: bool,
    #[serde(default = "default_true")]
    pub show_playlists: bool,
    #[serde(default = "default_true")]
    pub show_following: bool,
    pub visibility: PageVisibility,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PageVisibility {
    Public,
    Friends,
    Private,
}

impl PageVisibility {
    fn as_str(&self) -> &'static str {
        match self {
            PageVisibility::Public => "public",
            PageVisibility::Friends => "friends",
            PageVisibility::Private => "private",
        }
    }

    fn is_public(&self) -> bool {
        matches!(self, PageVisibility::Public)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPage {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub html_content: String,
    pub bio: String,
    pub avatar_url: String,
    pub support_url: String,
    pub links: Vec<String>,
    pub show_favorites: bool,
    pub show_playlists: bool,
    pub show_following: bool,
    pub visibility: String,
    pub created_at: String,
    pub visit_count: i64,
    pub is_public: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageStats {
    pub likes: i64,
    pub comments: i64,
    pub reports: i64,
    pub bookmarks: i64,
    pub visits: i64,
    pub liked: bool,
    pub bookmarked: bool,
    pub following_author: bool,
    pub is_owner: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageComment {
    pub id: String,
    pub page_id: String,
    pub user_id: String,
    pub author_name: String,
    pub content: String,
    pub created_at: String,
    pub is_owner: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageBookmark {
    pub page_id: String,
    pub title: String,
    pub saved_at: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum PageOperationResult {
    Success(UserPage),
    PageNotFound,
    StorageError(String),
}

fn validate_request(request: &CreatePageRequest) -> AppResult<()> {
    let title = request.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("titre de page requis".to_string()));
    }
    if title.chars().count() > 120 {
        return Err(AppError::Validation(
            "le titre ne peut pas dépasser 120 caractères".to_string(),
        ));
    }
    if request.bio.chars().count() > 280 {
        return Err(AppError::Validation(
            "la bio ne peut pas dépasser 280 caractères".to_string(),
        ));
    }
    if request.links.len() > 20 {
        return Err(AppError::Validation(
            "20 liens maximum par page".to_string(),
        ));
    }
    if request.links.iter().any(|link| link.len() > 2048) {
        return Err(AppError::Validation(
            "un lien ne peut pas dépasser 2048 caractères".to_string(),
        ));
    }
    if request.avatar_url.len() > 2048 {
        return Err(AppError::Validation(
            "l'URL de l'avatar est trop longue".to_string(),
        ));
    }
    if request.support_url.len() > 2048 {
        return Err(AppError::Validation(
            "l'URL de soutien est trop longue".to_string(),
        ));
    }
    Ok(())
}

fn page_from_request(
    id: String,
    user_id: String,
    request: CreatePageRequest,
    created_at: String,
    visit_count: i64,
) -> UserPage {
    UserPage {
        id,
        user_id,
        title: request.title.trim().to_string(),
        html_content: String::new(),
        bio: request.bio.trim().to_string(),
        avatar_url: request.avatar_url.trim().to_string(),
        support_url: request.support_url.trim().to_string(),
        links: request
            .links
            .into_iter()
            .map(|link| link.trim().to_string())
            .filter(|link| !link.is_empty())
            .collect(),
        show_favorites: request.show_favorites,
        show_playlists: request.show_playlists,
        show_following: request.show_following,
        visibility: request.visibility.as_str().to_string(),
        created_at,
        visit_count,
        is_public: request.visibility.is_public(),
    }
}

#[tauri::command]
pub fn create_user_page(
    state: State<'_, AppState>,
    request: CreatePageRequest,
) -> AppResult<PageOperationResult> {
    validate_request(&request)?;
    let user_id = state.db.settings_get_all()?.user_id;
    let page = page_from_request(
        Uuid::new_v4().to_string(),
        user_id,
        request,
        Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        0,
    );

    state.db.pages_create(&page)?;
    Ok(PageOperationResult::Success(page))
}

#[tauri::command]
pub fn get_user_page(
    state: State<'_, AppState>,
    page_id: String,
) -> AppResult<PageOperationResult> {
    let current_user = state.db.settings_get_all()?.user_id;
    match state.db.pages_get(&page_id)? {
        Some(page) if page.visibility == "public" || page.user_id == current_user => {
            Ok(PageOperationResult::Success(page))
        }
        Some(_) | None => Ok(PageOperationResult::PageNotFound),
    }
}

#[tauri::command]
pub fn update_user_page(
    state: State<'_, AppState>,
    page_id: String,
    request: CreatePageRequest,
) -> AppResult<PageOperationResult> {
    validate_request(&request)?;
    let user_id = state.db.settings_get_all()?.user_id;
    let existing = state.db.pages_get(&page_id)?;
    let Some(existing) = existing else {
        return Ok(PageOperationResult::PageNotFound);
    };
    let page = page_from_request(
        page_id,
        user_id,
        request,
        existing.created_at,
        existing.visit_count,
    );
    let updated = state.db.pages_update(&page)?;
    if updated {
        Ok(PageOperationResult::Success(page))
    } else {
        Ok(PageOperationResult::PageNotFound)
    }
}

#[tauri::command]
pub fn delete_user_page(
    state: State<'_, AppState>,
    page_id: String,
) -> AppResult<PageOperationResult> {
    let user_id = state.db.settings_get_all()?.user_id;
    let deleted = state.db.pages_delete(&page_id, &user_id)?;
    if deleted {
        Ok(PageOperationResult::Success(UserPage {
            id: page_id,
            user_id,
            title: String::new(),
            html_content: String::new(),
            bio: String::new(),
            avatar_url: String::new(),
            support_url: String::new(),
            links: Vec::new(),
            show_favorites: false,
            show_playlists: false,
            show_following: false,
            visibility: "private".to_string(),
            created_at: String::new(),
            visit_count: 0,
            is_public: false,
        }))
    } else {
        Ok(PageOperationResult::PageNotFound)
    }
}

#[tauri::command]
pub fn list_shared_pages(
    state: State<'_, AppState>,
    visibility: String,
) -> AppResult<Vec<UserPage>> {
    let user_id = state.db.settings_get_all()?.user_id;
    let pages = state.db.pages_list(&user_id, &visibility)?;
    Ok(pages)
}

#[tauri::command]
pub fn record_page_visit(state: State<'_, AppState>, page_id: String) -> AppResult<()> {
    state.db.pages_increment_visit(&page_id)?;
    Ok(())
}

fn current_user_id(state: &State<'_, AppState>) -> AppResult<String> {
    Ok(state.db.settings_get_all()?.user_id)
}

fn accessible_page(state: &State<'_, AppState>, page_id: &str) -> AppResult<UserPage> {
    let current_user = current_user_id(state)?;
    match state.db.pages_get(page_id)? {
        Some(page) if page.visibility == "public" || page.user_id == current_user => Ok(page),
        Some(_) | None => Err(AppError::NotFound(format!("page {page_id}"))),
    }
}

fn build_page_stats(state: &State<'_, AppState>, page: &UserPage) -> AppResult<PageStats> {
    let user_id = current_user_id(state)?;
    let is_owner = page.user_id == user_id;
    Ok(PageStats {
        likes: state.db.page_like_count(&page.id)?,
        comments: state.db.page_comment_count(&page.id)?,
        reports: if is_owner {
            state.db.page_report_count(&page.id)?
        } else {
            0
        },
        bookmarks: state.db.page_bookmark_count(&page.id)?,
        visits: page.visit_count,
        liked: state.db.page_liked(&page.id, &user_id)?,
        bookmarked: state.db.page_bookmarked(&page.id, &user_id)?,
        following_author: state.db.following_contains(&page.user_id)?,
        is_owner,
    })
}

#[tauri::command]
pub fn page_stats(state: State<'_, AppState>, page_id: String) -> AppResult<PageStats> {
    let page = accessible_page(&state, &page_id)?;
    build_page_stats(&state, &page)
}

#[tauri::command]
pub fn set_page_like(
    state: State<'_, AppState>,
    page_id: String,
    liked: bool,
) -> AppResult<PageStats> {
    let page = accessible_page(&state, &page_id)?;
    let user_id = current_user_id(&state)?;
    state.db.page_like(&page.id, &user_id, liked)?;
    build_page_stats(&state, &page)
}

#[tauri::command]
pub fn list_page_comments(
    state: State<'_, AppState>,
    page_id: String,
) -> AppResult<Vec<PageComment>> {
    let page = accessible_page(&state, &page_id)?;
    let user_id = current_user_id(&state)?;
    let mut comments = state.db.page_comments(&page.id)?;
    for comment in &mut comments {
        comment.is_owner = comment.user_id == user_id;
    }
    Ok(comments)
}

#[tauri::command]
pub fn add_page_comment(
    state: State<'_, AppState>,
    page_id: String,
    content: String,
) -> AppResult<PageComment> {
    let page = accessible_page(&state, &page_id)?;
    let content = content.trim();
    if content.is_empty() {
        return Err(AppError::Validation(
            "le commentaire ne peut pas être vide".to_string(),
        ));
    }
    if content.chars().count() > 1000 {
        return Err(AppError::Validation(
            "le commentaire ne peut pas dépasser 1000 caractères".to_string(),
        ));
    }
    let settings = state.db.settings_get_all()?;
    let mut comment =
        state
            .db
            .page_comment_add(&page.id, &settings.user_id, &settings.profile_name, content)?;
    comment.is_owner = true;
    Ok(comment)
}

#[tauri::command]
pub fn delete_page_comment(state: State<'_, AppState>, comment_id: String) -> AppResult<bool> {
    let user_id = current_user_id(&state)?;
    state.db.page_comment_delete(&comment_id, &user_id)
}

#[tauri::command]
pub fn set_page_bookmark(
    state: State<'_, AppState>,
    page_id: String,
    saved: bool,
) -> AppResult<PageStats> {
    let page = accessible_page(&state, &page_id)?;
    let user_id = current_user_id(&state)?;
    state
        .db
        .page_bookmark(&page.id, &user_id, &page.title, saved)?;
    build_page_stats(&state, &page)
}

#[tauri::command]
pub fn list_page_bookmarks(state: State<'_, AppState>) -> AppResult<Vec<PageBookmark>> {
    let user_id = current_user_id(&state)?;
    state.db.page_bookmarks(&user_id)
}

#[tauri::command]
pub fn report_page(state: State<'_, AppState>, page_id: String, reason: String) -> AppResult<bool> {
    let page = accessible_page(&state, &page_id)?;
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(AppError::Validation(
            "le motif du signalement est requis".to_string(),
        ));
    }
    if reason.chars().count() > 500 {
        return Err(AppError::Validation(
            "le motif ne peut pas dépasser 500 caractères".to_string(),
        ));
    }
    let user_id = current_user_id(&state)?;
    state.db.page_report(&page.id, &user_id, reason)
}

#[tauri::command]
pub fn generate_qr_svg(text: String) -> AppResult<String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Validation("texte QR vide".to_string()));
    }
    let code = QrCode::new(text.as_bytes())
        .map_err(|error| AppError::Validation(format!("QR code invalide : {error}")))?;
    let svg = code.render::<svg::Color>().min_dimensions(256, 256).build();
    Ok(format!("data:image/svg+xml;base64,{}", base64::encode(svg)))
}
