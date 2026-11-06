use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistSummary {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub item_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub id: i64,
    pub playlist_id: i64,
    pub path: String,
    pub title: String,
    pub kind: String,
    pub position: i64,
}

#[derive(Debug, Clone)]
pub struct M3uEntry {
    pub path: String,
    pub title: String,
}

pub fn parse_m3u(content: &str, base_dir: Option<&Path>) -> Vec<M3uEntry> {
    let mut entries = Vec::new();
    let mut pending_title: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix("#EXTINF:") {
            let label = title
                .split_once(',')
                .map(|(_, value)| value.trim())
                .unwrap_or("");
            if !label.is_empty() {
                pending_title = Some(label.to_string());
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }

        let resolved = if is_remote(line) {
            line.to_string()
        } else {
            let path = Path::new(line);
            if path.is_absolute() {
                line.to_string()
            } else if let Some(base) = base_dir {
                base.join(path).to_string_lossy().into_owned()
            } else {
                line.to_string()
            }
        };

        let title = pending_title
            .take()
            .unwrap_or_else(|| title_from_path(&resolved));
        entries.push(M3uEntry {
            path: resolved,
            title,
        });
    }

    entries
}

pub fn render_m3u(entries: &[PlaylistItem]) -> String {
    let mut output = String::from("#EXTM3U\n");
    for entry in entries {
        output.push_str(&format!(
            "#EXTINF:-1,{}\n{}\n",
            sanitize_label(&entry.title),
            entry.path
        ));
    }
    output
}

pub fn validate_playlist_name(name: &str) -> AppResult<String> {
    let value = name.trim();
    if value.is_empty() {
        return Err(AppError::Validation(
            "le nom de la playlist ne peut pas être vide".to_string(),
        ));
    }
    if value.chars().count() > 120 {
        return Err(AppError::Validation(
            "le nom de la playlist est trop long".to_string(),
        ));
    }
    Ok(value.to_string())
}

fn title_from_path(value: &str) -> String {
    Path::new(value)
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| value.to_string())
}

fn is_remote(value: &str) -> bool {
    value.starts_with("http://")
        || value.starts_with("https://")
        || value.starts_with("rtsp://")
        || value.starts_with("rtmp://")
        || value.starts_with("udp://")
        || value.starts_with("file://")
}

fn sanitize_label(value: &str) -> String {
    value.replace(['\r', '\n'], " ").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_remote_and_relative_entries() {
        let content = "#EXTM3U\n#EXTINF:-1,Chaîne A\nhttps://example.org/a.m3u8\n#EXTINF:-1,Clip\nmedia/clip.mp4\n";
        let entries = parse_m3u(content, Some(Path::new("/library")));
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Chaîne A");
        assert_eq!(entries[0].path, "https://example.org/a.m3u8");
        assert_eq!(entries[1].path, "/library/media/clip.mp4");
    }

    #[test]
    fn rejects_empty_playlist_name() {
        assert!(validate_playlist_name("  ").is_err());
    }
}
