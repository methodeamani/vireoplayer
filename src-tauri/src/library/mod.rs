use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRoot {
    pub id: i64,
    pub path: String,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    pub path: String,
    pub root_id: Option<i64>,
    pub title: String,
    pub kind: String,
    pub size_bytes: i64,
    pub modified_at: Option<String>,
    pub indexed_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub root_id: i64,
    pub scanned: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanFinished {
    pub root_id: i64,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanError {
    pub root_id: i64,
    pub message: String,
}

pub fn normalize_root(path: &str) -> AppResult<String> {
    let path = Path::new(path);
    if !path.exists() {
        return Err(AppError::NotFound(path.display().to_string()));
    }
    if !path.is_dir() {
        return Err(AppError::Validation(
            "la bibliothèque attend un dossier".to_string(),
        ));
    }
    path.canonicalize()
        .map(|value| value.to_string_lossy().into_owned())
        .map_err(AppError::Io)
}

pub fn media_kind(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "mp3" | "aac" | "flac" | "wav" | "ogg" | "m4a" | "opus" | "wma" => "audio",
        _ => "video",
    }
}

pub fn is_media_file(path: &Path) -> bool {
    if is_hidden_or_resource_fork(path) {
        return false;
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "mp4"
            | "mkv"
            | "avi"
            | "mov"
            | "webm"
            | "m4v"
            | "wmv"
            | "flv"
            | "mp3"
            | "aac"
            | "flac"
            | "wav"
            | "ogg"
            | "m4a"
            | "opus"
            | "wma"
    )
}

pub fn is_hidden_or_resource_fork(path: &Path) -> bool {
    path.file_name()
        .and_then(|value| value.to_str())
        .map(|name| name.starts_with('.'))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_hidden_and_resource_fork_files() {
        assert!(!is_media_file(Path::new("/music/._song.mp3")));
        assert!(!is_media_file(Path::new("/music/.hidden.flac")));
        assert!(is_media_file(Path::new("/music/song.mp3")));
        assert!(is_media_file(Path::new("/music/movie.mkv")));
        assert!(!is_media_file(Path::new("/music/cover.jpg")));
    }
}
