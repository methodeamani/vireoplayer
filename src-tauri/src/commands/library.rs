use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::{AppError, AppResult};
use crate::library::{
    normalize_root, LibraryItem, LibraryRoot, ScanError, ScanFinished, ScanProgress,
};
use crate::state::AppState;

#[tauri::command]
pub fn library_roots(state: State<'_, AppState>) -> AppResult<Vec<LibraryRoot>> {
    state.db.library_roots()
}

#[tauri::command]
pub fn library_add_root(state: State<'_, AppState>, path: String) -> AppResult<LibraryRoot> {
    let normalized = normalize_root(&path)?;
    state.db.library_add_root(&normalized)
}

#[tauri::command]
pub fn library_remove_root(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.library_remove_root(id)
}

#[tauri::command]
pub fn library_items(
    state: State<'_, AppState>,
    root_id: Option<i64>,
) -> AppResult<Vec<LibraryItem>> {
    state.db.library_items(root_id)
}

#[tauri::command]
pub async fn library_scan(app: AppHandle, root_id: i64) -> AppResult<()> {
    let (root_path, started) = {
        let state = app.state::<AppState>();
        let root = state
            .db
            .library_roots()?
            .into_iter()
            .find(|root| root.id == root_id)
            .ok_or_else(|| AppError::NotFound(format!("bibliothèque {root_id}")))?;
        (root.path, state.begin_scan(root_id))
    };
    if !started {
        return Err(AppError::Validation(
            "un scan est déjà en cours pour cette bibliothèque".to_string(),
        ));
    }

    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let result = state.db.library_scan(root_id, &root_path, |scanned| {
            let _ = app.emit("library-scan-progress", ScanProgress { root_id, scanned });
        });
        state.end_scan(root_id);
        match result {
            Ok(count) => {
                let _ = app.emit("library-scan-finished", ScanFinished { root_id, count });
            }
            Err(error) => {
                let _ = app.emit(
                    "library-scan-error",
                    ScanError {
                        root_id,
                        message: error.to_string(),
                    },
                );
            }
        }
    });

    Ok(())
}
