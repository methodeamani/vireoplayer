use tauri::State;
use tauri::AppHandle;
use super::*;
use crate::error::AppResult;

#[tauri::command]
pub fn create_user_page(
    state: State<'_, tauri::AppHandle>,
    request: CreatePageRequest,
) -> Result<PageOperationResult, String> {
    let user_id = state.auth_user().map(|u| u.id.clone()).unwrap_or_default();
    
    let page = UserPage {
        id: uuid::Uuid::new_v4().to_string(),
        user_id,
        title: request.title,
        html_content: request.html_content,
        created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        visit_count: 0,
        is_public: matches!(request.visibility, PageVisibility::Public),
    };
    
    // Sauvegarder en base de données
    let db = state.db_conn()?;
    let mut conn = db.lock()?;
    
    let result = conn.execute(
        "INSERT INTO user_pages (id, user_id, title, html_content, created_at, visibility, visit_count) 
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![page.id, page.user_id, page.title, page.html_content, page.created_at, 
                 format!("{:?}", page.is_public), page.visit_count],
    )?;
    
    if result > 0 {
        Ok(PageOperationResult::Success(page))
    } else {
        Ok(PageOperationResult::StorageError("Failed to save page".to_string()))
    }
}

#[tauri::command]
pub fn get_user_page(
    state: State<'_, tauri::AppHandle>,
    page_id: String,
) -> Result<PageOperationResult, String> {
    let db = state.db_conn()?;
    let mut conn = db.lock()?;
    
    let mut row = conn.query_row(
        "SELECT id, user_id, title, html_content, created_at, visit_count, is_public FROM user_pages WHERE id = ?1",
        params![page_id],
        |row| {
            Ok(UserPage {
                id: row.get::<_, String>(0)?,
                user_id: row.get::<_, String>(1)?,
                title: row.get::<_, String>(2)?,
                html_content: row.get::<_, String>(3)?,
                created_at: row.get::<_, String>(4)?,
                visit_count: row.get::<_, i64>(5)?,
                is_public: row.get::<_, bool>(6)?,
            })
        },
    );
    
    match row {
        Ok(page) => Ok(PageOperationResult::Success(page)),
        Err(_) => Ok(PageOperationResult::PageNotFound),
    }
}

#[tauri::command]
pub fn list_shared_pages(
    state: State<'_, tauri::AppHandle>,
    visibility: String,
) -> Result<Vec<UserPage>, String> {
    let db = state.db_conn()?;
    let mut conn = db.lock()?;
    
    let visibility_filter = match visibility.as_str() {
        "public" => "is_public = 1",
        "friends" => "is_public = 1 OR user_id = ?1", 
        "private" => "user_id = ?1",
        _ => "is_public = 1",
    };
    
    let pages: Vec<UserPage> = conn.query_map(
        format!("SELECT id, user_id, title, html_content, created_at, visit_count, is_public FROM user_pages WHERE {} ORDER BY visit_count DESC", visibility_filter),
        params![state.auth_user().map(|u| u.id).unwrap_or_default()],
        |row| {
            Ok(UserPage {
                id: row.get::<_, String>(0)?,
                user_id: row.get::<_, String>(1)?,
                title: row.get::<_, String>(2)?,
                html_content: row.get::<_, String>(3)?,
                created_at: row.get::<_, String>(4)?,
                visit_count: row.get::<_, i64>(5)?,
                is_public: row.get::<_, bool>(6)?,
            })
        },
    ).collect::<Result<Vec<UserPage>, _>>()?;
    
    Ok(pages)
}

#[tauri::command]
pub fn record_page_visit(
    state: State<'_, tauri::AppHandle>,
    page_id: String,
) -> Result<PageOperationResult, String> {
    let db = state.db_conn()?;
    let mut conn = db.lock()?;
    
    // D'abord vérifier que la page existe
    let page: UserPage = conn.query_row(
        "SELECT * FROM user_pages WHERE id = ?1",
        params![page_id],
        |row| {
            Ok(UserPage {
                id: row.get::<_, String>(0)?,
                user_id: row.get::<_, String>(1)?,
                title: row.get::<_, String>(2)?,
                html_content: row.get::<_, String>(3)?,
                created_at: row.get::<_, String>(4)?,
                visit_count: row.get::<_, i64>(5)?,
                is_public: row.get::<_, bool>(5)?,
            })
        },
    ).unwrap_or_else(|_| return Ok(PageOperationResult::PageNotFound));
    
    // Incrémenter le compteur de visites
    let _ = conn.execute(
        "UPDATE user_pages SET visit_count = visit_count + 1 WHERE id = ?1",
        params![page_id],
    );
    
    Ok(PageOperationResult::Success(page))
}