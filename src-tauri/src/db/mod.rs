use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::UNIX_EPOCH;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::favorites::Favorite;
use crate::history::HistoryEntry;
use crate::library::{LibraryItem, LibraryRoot};
use crate::playlist::{PlaylistItem, PlaylistSummary};
use crate::settings::AppSettings;
use crate::streaming::StreamSource;

const SCHEMA_VERSION: i32 = 2;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS playlists (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS playlist_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    title TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'video',
    position INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'video',
    position_ms INTEGER NOT NULL DEFAULT 0,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    played_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS favorites (
    path TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'video',
    added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS library_roots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS library_items (
    path TEXT PRIMARY KEY NOT NULL,
    root_id INTEGER REFERENCES library_roots(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    kind TEXT NOT NULL,
    size_bytes INTEGER NOT NULL DEFAULT 0,
    modified_at TEXT,
    indexed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS stream_sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    url TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'stream',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_history_played_at ON history(played_at DESC);
CREATE INDEX IF NOT EXISTS idx_playlist_items_playlist ON playlist_items(playlist_id, position);
CREATE INDEX IF NOT EXISTS idx_library_items_root ON library_items(root_id);
"#;

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> AppResult<Self> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let database = Self {
            connection: Mutex::new(connection),
        };
        database.migrate()?;
        Ok(database)
    }

    fn migrate(&self) -> AppResult<()> {
        let mut connection = self.lock()?;
        let version: i32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version >= SCHEMA_VERSION {
            return Ok(());
        }

        let transaction = connection.transaction()?;
        if version < 1 {
            transaction.execute_batch(SCHEMA)?;
        }
        if version < 2 && !column_exists(&transaction, "favorites", "kind")? {
            transaction.execute_batch(
                "ALTER TABLE favorites ADD COLUMN kind TEXT NOT NULL DEFAULT 'video';",
            )?;
        }
        transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        transaction.commit()?;
        Ok(())
    }

    fn lock(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|_| AppError::Lock)
    }

    pub fn settings_get_all(&self) -> AppResult<AppSettings> {
        let connection = self.lock()?;
        let mut statement = connection.prepare("SELECT key, value FROM settings")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut values = HashMap::new();
        for row in rows {
            let (key, value) = row?;
            values.insert(key, value);
        }

        let mut settings = AppSettings::default();
        if let Some(value) = values.get("theme") {
            settings.theme = value.clone();
        }
        if let Some(value) = values.get("language") {
            settings.language = value.clone();
        }
        if let Some(value) = values.get("default_volume") {
            if let Ok(parsed) = value.parse() {
                settings.default_volume = parsed;
            }
        }
        if let Some(value) = values.get("resume_playback") {
            settings.resume_playback = value == "true";
        }
        if let Some(value) = values.get("remember_position") {
            settings.remember_position = value == "true";
        }
        if let Some(value) = values.get("subtitle_size") {
            if let Ok(parsed) = value.parse() {
                settings.subtitle_size = parsed;
            }
        }
        if let Some(value) = values.get("subtitle_color") {
            settings.subtitle_color = value.clone();
        }
        if let Some(value) = values.get("hardware_acceleration") {
            settings.hardware_acceleration = value == "true";
        }
        Ok(settings)
    }

    pub fn settings_save(&self, settings: &AppSettings) -> AppResult<()> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let entries = [
            ("theme", settings.theme.clone()),
            ("language", settings.language.clone()),
            ("default_volume", settings.default_volume.to_string()),
            ("resume_playback", settings.resume_playback.to_string()),
            ("remember_position", settings.remember_position.to_string()),
            ("subtitle_size", settings.subtitle_size.to_string()),
            ("subtitle_color", settings.subtitle_color.clone()),
            (
                "hardware_acceleration",
                settings.hardware_acceleration.to_string(),
            ),
        ];
        for (key, value) in entries {
            transaction.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP",
                params![key, value],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn playlists_list(&self) -> AppResult<Vec<PlaylistSummary>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT p.id, p.name, p.created_at, p.updated_at, COUNT(i.id)
             FROM playlists p
             LEFT JOIN playlist_items i ON i.playlist_id = p.id
             GROUP BY p.id
             ORDER BY p.updated_at DESC, p.id DESC",
        )?;
        let rows = statement.query_map([], playlist_summary_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn playlist_create(&self, name: &str) -> AppResult<PlaylistSummary> {
        let connection = self.lock()?;
        connection.execute("INSERT INTO playlists (name) VALUES (?1)", params![name])?;
        let id = connection.last_insert_rowid();
        playlist_summary(&connection, id)
    }

    pub fn playlist_rename(&self, id: i64, name: &str) -> AppResult<()> {
        let connection = self.lock()?;
        let updated = connection.execute(
            "UPDATE playlists SET name = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![name, id],
        )?;
        if updated == 0 {
            return Err(AppError::NotFound(format!("playlist {id}")));
        }
        Ok(())
    }

    pub fn playlist_delete(&self, id: i64) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM playlists WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn playlist_items(&self, playlist_id: i64) -> AppResult<Vec<PlaylistItem>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, playlist_id, path, title, kind, position
             FROM playlist_items WHERE playlist_id = ?1 ORDER BY position, id",
        )?;
        let rows = statement.query_map(params![playlist_id], |row| {
            Ok(PlaylistItem {
                id: row.get(0)?,
                playlist_id: row.get(1)?,
                path: row.get(2)?,
                title: row.get(3)?,
                kind: row.get(4)?,
                position: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn playlist_add_item(
        &self,
        playlist_id: i64,
        path: &str,
        title: &str,
        kind: &str,
    ) -> AppResult<PlaylistItem> {
        let connection = self.lock()?;
        let exists: Option<i64> = connection
            .query_row(
                "SELECT id FROM playlists WHERE id = ?1",
                params![playlist_id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(AppError::NotFound(format!("playlist {playlist_id}")));
        }

        let position: i64 = connection.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_items WHERE playlist_id = ?1",
            params![playlist_id],
            |row| row.get(0),
        )?;

        connection.execute(
            "INSERT INTO playlist_items (playlist_id, path, title, kind, position)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![playlist_id, path, title, kind, position],
        )?;
        let id = connection.last_insert_rowid();
        connection.execute(
            "UPDATE playlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            params![playlist_id],
        )?;

        Ok(PlaylistItem {
            id,
            playlist_id,
            path: path.to_string(),
            title: title.to_string(),
            kind: kind.to_string(),
            position,
        })
    }

    pub fn playlist_remove_item(&self, item_id: i64) -> AppResult<()> {
        let connection = self.lock()?;
        let playlist_id: Option<i64> = connection
            .query_row(
                "SELECT playlist_id FROM playlist_items WHERE id = ?1",
                params![item_id],
                |row| row.get(0),
            )
            .optional()?;
        connection.execute("DELETE FROM playlist_items WHERE id = ?1", params![item_id])?;
        if let Some(playlist_id) = playlist_id {
            connection.execute(
                "UPDATE playlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
                params![playlist_id],
            )?;
        }
        Ok(())
    }

    pub fn playlist_reorder(&self, playlist_id: i64, item_ids: &[i64]) -> AppResult<()> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        for (position, item_id) in item_ids.iter().enumerate() {
            transaction.execute(
                "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
                params![position as i64, item_id, playlist_id],
            )?;
        }
        transaction.execute(
            "UPDATE playlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            params![playlist_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn history_list(&self, limit: i64) -> AppResult<Vec<HistoryEntry>> {
        let connection = self.lock()?;
        let limit = limit.clamp(1, 200);
        let mut statement = connection.prepare(
            "SELECT id, path, title, kind, position_ms, duration_ms, played_at
             FROM history ORDER BY played_at DESC, id DESC LIMIT ?1",
        )?;
        let rows = statement.query_map(params![limit], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                kind: row.get(3)?,
                position_ms: row.get(4)?,
                duration_ms: row.get(5)?,
                played_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn history_record(
        &self,
        path: &str,
        title: &str,
        kind: &str,
        position_ms: i64,
        duration_ms: i64,
    ) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO history (path, title, kind, position_ms, duration_ms, played_at)
             VALUES (?1, ?2, ?3, ?4, ?5, CURRENT_TIMESTAMP)
             ON CONFLICT(path) DO UPDATE SET
                title = excluded.title,
                kind = excluded.kind,
                position_ms = excluded.position_ms,
                duration_ms = excluded.duration_ms,
                played_at = CURRENT_TIMESTAMP",
            params![path, title, kind, position_ms, duration_ms],
        )?;
        Ok(())
    }

    pub fn history_get(&self, path: &str) -> AppResult<Option<HistoryEntry>> {
        let connection = self.lock()?;
        connection
            .query_row(
                "SELECT id, path, title, kind, position_ms, duration_ms, played_at
                 FROM history WHERE path = ?1",
                params![path],
                |row| {
                    Ok(HistoryEntry {
                        id: row.get(0)?,
                        path: row.get(1)?,
                        title: row.get(2)?,
                        kind: row.get(3)?,
                        position_ms: row.get(4)?,
                        duration_ms: row.get(5)?,
                        played_at: row.get(6)?,
                    })
                },
            )
            .optional()
            .map_err(AppError::from)
    }

    pub fn history_clear(&self) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM history", [])?;
        Ok(())
    }

    pub fn favorites_list(&self) -> AppResult<Vec<Favorite>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT path, title, kind, added_at FROM favorites ORDER BY added_at DESC, path",
        )?;
        let rows = statement.query_map([], favorite_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn favorite_add(&self, path: &str, title: &str, kind: &str) -> AppResult<Favorite> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO favorites (path, title, kind) VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET title = excluded.title, kind = excluded.kind",
            params![path, title, kind],
        )?;
        connection
            .query_row(
                "SELECT path, title, kind, added_at FROM favorites WHERE path = ?1",
                params![path],
                favorite_row,
            )
            .map_err(AppError::from)
    }

    pub fn favorite_remove(&self, path: &str) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM favorites WHERE path = ?1", params![path])?;
        Ok(())
    }

    pub fn library_roots(&self) -> AppResult<Vec<LibraryRoot>> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT id, path, added_at FROM library_roots ORDER BY added_at, id")?;
        let rows = statement.query_map([], |row| {
            Ok(LibraryRoot {
                id: row.get(0)?,
                path: row.get(1)?,
                added_at: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn library_add_root(&self, path: &str) -> AppResult<LibraryRoot> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO library_roots (path) VALUES (?1) ON CONFLICT(path) DO NOTHING",
            params![path],
        )?;
        connection
            .query_row(
                "SELECT id, path, added_at FROM library_roots WHERE path = ?1",
                params![path],
                |row| {
                    Ok(LibraryRoot {
                        id: row.get(0)?,
                        path: row.get(1)?,
                        added_at: row.get(2)?,
                    })
                },
            )
            .map_err(AppError::from)
    }

    pub fn library_remove_root(&self, id: i64) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM library_roots WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn library_items(&self, root_id: Option<i64>) -> AppResult<Vec<LibraryItem>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT path, root_id, title, kind, size_bytes, modified_at, indexed_at
             FROM library_items
             WHERE (?1 IS NULL OR root_id = ?1)
             ORDER BY title COLLATE NOCASE",
        )?;
        let rows = statement.query_map(params![root_id], |row| {
            Ok(LibraryItem {
                path: row.get(0)?,
                root_id: row.get(1)?,
                title: row.get(2)?,
                kind: row.get(3)?,
                size_bytes: row.get(4)?,
                modified_at: row.get(5)?,
                indexed_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn library_scan<F>(
        &self,
        root_id: i64,
        root_path: &str,
        mut on_progress: F,
    ) -> AppResult<usize>
    where
        F: FnMut(usize),
    {
        let root = Path::new(root_path);
        if !root.is_dir() {
            return Err(AppError::NotFound(root.display().to_string()));
        }

        {
            let connection = self.lock()?;
            let exists: Option<i64> = connection
                .query_row(
                    "SELECT id FROM library_roots WHERE id = ?1",
                    params![root_id],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                return Err(AppError::NotFound(format!("bibliothèque {root_id}")));
            }
        }

        let mut files = Vec::new();
        collect_media_files(root, &mut files, 0, &mut on_progress)?;
        on_progress(files.len());

        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM library_items WHERE root_id = ?1",
            params![root_id],
        )?;

        let mut count = 0;
        for path in files {
            let metadata = std::fs::metadata(&path)?;
            let modified_at = metadata
                .modified()
                .ok()
                .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
                .map(|value| value.as_secs() as i64);
            let title = path
                .file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| path.display().to_string());
            transaction.execute(
                "INSERT INTO library_items
                    (path, root_id, title, kind, size_bytes, modified_at, indexed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5,
                    CASE WHEN ?6 IS NULL THEN NULL ELSE datetime(?6, 'unixepoch') END,
                    CURRENT_TIMESTAMP)
                 ON CONFLICT(path) DO UPDATE SET
                    root_id = excluded.root_id,
                    title = excluded.title,
                    kind = excluded.kind,
                    size_bytes = excluded.size_bytes,
                    modified_at = excluded.modified_at,
                    indexed_at = CURRENT_TIMESTAMP",
                params![
                    path.to_string_lossy().into_owned(),
                    root_id,
                    title,
                    crate::library::media_kind(&path),
                    metadata.len() as i64,
                    modified_at
                ],
            )?;
            count += 1;
            if count % 200 == 0 {
                on_progress(count);
            }
        }
        transaction.commit()?;
        on_progress(count);
        Ok(count)
    }

    pub fn streaming_sources(&self) -> AppResult<Vec<StreamSource>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, name, url, kind, created_at FROM stream_sources ORDER BY created_at DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(StreamSource {
                id: row.get(0)?,
                name: row.get(1)?,
                url: row.get(2)?,
                kind: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
    }

    pub fn streaming_add_source(
        &self,
        name: &str,
        url: &str,
        kind: &str,
    ) -> AppResult<StreamSource> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO stream_sources (name, url, kind) VALUES (?1, ?2, ?3)",
            params![name, url, kind],
        )?;
        let id = connection.last_insert_rowid();
        connection
            .query_row(
                "SELECT id, name, url, kind, created_at FROM stream_sources WHERE id = ?1",
                params![id],
                |row| {
                    Ok(StreamSource {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        url: row.get(2)?,
                        kind: row.get(3)?,
                        created_at: row.get(4)?,
                    })
                },
            )
            .map_err(AppError::from)
    }

    pub fn streaming_remove_source(&self, id: i64) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM stream_sources WHERE id = ?1", params![id])?;
        Ok(())
    }
}

fn playlist_summary_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PlaylistSummary> {
    Ok(PlaylistSummary {
        id: row.get(0)?,
        name: row.get(1)?,
        created_at: row.get(2)?,
        updated_at: row.get(3)?,
        item_count: row.get(4)?,
    })
}

fn playlist_summary(connection: &Connection, id: i64) -> AppResult<PlaylistSummary> {
    connection
        .query_row(
            "SELECT p.id, p.name, p.created_at, p.updated_at, COUNT(i.id)
             FROM playlists p
             LEFT JOIN playlist_items i ON i.playlist_id = p.id
             WHERE p.id = ?1
             GROUP BY p.id",
            params![id],
            playlist_summary_row,
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("playlist {id}")))
}

fn favorite_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Favorite> {
    Ok(Favorite {
        path: row.get(0)?,
        title: row.get(1)?,
        kind: row.get(2)?,
        added_at: row.get(3)?,
    })
}

fn column_exists(connection: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name == column {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Database {
        Database::open(":memory:").expect("database")
    }

    #[test]
    fn stores_and_reads_settings() {
        let database = database();
        let mut settings = database.settings_get_all().unwrap();
        settings.theme = "light".to_string();
        settings.default_volume = 42;
        database.settings_save(&settings).unwrap();
        let loaded = database.settings_get_all().unwrap();
        assert_eq!(loaded.theme, "light");
        assert_eq!(loaded.default_volume, 42);
    }

    #[test]
    fn creates_playlist_and_items() {
        let database = database();
        let playlist = database.playlist_create("Test").unwrap();
        let item = database
            .playlist_add_item(playlist.id, "/tmp/a.mp4", "A", "video")
            .unwrap();
        let items = database.playlist_items(playlist.id).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, item.id);
        database.playlist_remove_item(item.id).unwrap();
        assert!(database.playlist_items(playlist.id).unwrap().is_empty());
    }

    #[test]
    fn records_history_once_per_path() {
        let database = database();
        database
            .history_record("/tmp/a.mp4", "A", "video", 1000, 5000)
            .unwrap();
        database
            .history_record("/tmp/a.mp4", "A", "video", 2000, 5000)
            .unwrap();
        let history = database.history_list(10).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].position_ms, 2000);
    }

    #[test]
    fn reads_history_for_a_path() {
        let database = database();
        database
            .history_record("/tmp/a.mp4", "A", "video", 1500, 6000)
            .unwrap();
        let entry = database.history_get("/tmp/a.mp4").unwrap().unwrap();
        assert_eq!(entry.position_ms, 1500);
        assert_eq!(entry.duration_ms, 6000);
        assert!(database.history_get("/tmp/missing.mp4").unwrap().is_none());
    }

    #[test]
    fn adds_updates_and_removes_favorite() {
        let database = database();
        let favorite = database.favorite_add("/tmp/a.mp4", "A", "video").unwrap();
        assert_eq!(favorite.kind, "video");

        let updated = database
            .favorite_add("/tmp/a.mp4", "Titre modifié", "audio")
            .unwrap();
        assert_eq!(updated.title, "Titre modifié");
        assert_eq!(updated.kind, "audio");
        assert_eq!(database.favorites_list().unwrap().len(), 1);

        database.favorite_remove("/tmp/a.mp4").unwrap();
        assert!(database.favorites_list().unwrap().is_empty());
    }

    #[test]
    fn migrates_legacy_favorites_table() {
        use std::time::SystemTime;

        let path = std::env::temp_dir().join(format!(
            "vireo-migration-{}-{}.db",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let legacy = Connection::open(&path).unwrap();
            legacy
                .execute_batch(
                    "CREATE TABLE favorites (
                         path TEXT PRIMARY KEY NOT NULL,
                         title TEXT NOT NULL,
                         added_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                     );
                     PRAGMA user_version = 1;",
                )
                .unwrap();
        }

        let database = Database::open(&path).unwrap();
        let version: i32 = database
            .lock()
            .unwrap()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        assert_eq!(
            database
                .favorite_add("/tmp/a.mp4", "A", "video")
                .unwrap()
                .kind,
            "video"
        );

        drop(database);
        let _ = std::fs::remove_file(path);
    }
}

fn collect_media_files<F>(
    directory: &Path,
    output: &mut Vec<PathBuf>,
    depth: usize,
    on_progress: &mut F,
) -> AppResult<()>
where
    F: FnMut(usize),
{
    if depth > 32 {
        return Ok(());
    }
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let hidden = path
                .file_name()
                .map(|value| value.to_string_lossy().starts_with('.'))
                .unwrap_or(false);
            if !hidden {
                collect_media_files(&path, output, depth + 1, on_progress)?;
            }
        } else if is_media_file(&path) {
            output.push(path);
            if output.len() % 100 == 0 {
                on_progress(output.len());
            }
        }
    }
    Ok(())
}

fn is_media_file(path: &Path) -> bool {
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
