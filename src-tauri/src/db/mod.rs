use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::UNIX_EPOCH;

use rusqlite::{params, Connection, OptionalExtension};

use crate::commands::pages::{PageBookmark, PageComment};
use crate::error::{AppError, AppResult};
use crate::favorites::Favorite;
use crate::following::FollowingUser;
use crate::history::HistoryEntry;
use crate::identity::UserIdentity;
use crate::library::{LibraryItem, LibraryRoot};
use crate::playlist::{PlaylistItem, PlaylistSummary};
use crate::security;
use crate::settings::AppSettings;
use crate::sharing::SharedPage;
use crate::streaming::StreamSource;

const SCHEMA_VERSION: i32 = 9;

/// Ligne de configuration d'une destination de sauvegarde cloud.
#[derive(Debug, Clone)]
pub struct CloudProviderRow {
    pub id: String,
    pub provider: String,
    pub endpoint: String,
    pub bucket: String,
    pub path: String,
    pub region: String,
    pub credentials_encrypted: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Ligne de configuration d'un fournisseur d'IA (local ou cloud).
#[derive(Debug, Clone)]
pub struct AiProviderRow {
    pub id: String,
    pub provider: String,
    pub kind: String,
    pub capabilities: String,
    pub endpoint: String,
    pub model: String,
    pub credentials_encrypted: String,
    pub enabled: i64,
    pub created_at: String,
    pub updated_at: String,
}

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

CREATE TABLE IF NOT EXISTS user_identity (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT NOT NULL UNIQUE,
    public_key TEXT NOT NULL,
    private_key_encrypted TEXT NOT NULL,
    qr_code_base64 TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    is_verified INTEGER NOT NULL DEFAULT 0,
    friend_since TEXT,
    recommended_friends TEXT,
    friends_count INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS user_pages (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    title TEXT NOT NULL,
    html_content TEXT NOT NULL,
    bio TEXT NOT NULL DEFAULT '',
    avatar_url TEXT NOT NULL DEFAULT '',
    support_url TEXT NOT NULL DEFAULT '',
    links TEXT NOT NULL DEFAULT '[]',
    show_favorites INTEGER NOT NULL DEFAULT 1,
    show_playlists INTEGER NOT NULL DEFAULT 1,
    show_following INTEGER NOT NULL DEFAULT 1,
    visibility TEXT NOT NULL DEFAULT 'private',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    visit_count INTEGER NOT NULL DEFAULT 0,
    is_public INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS following (
    user_id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL DEFAULT '',
    public_key TEXT NOT NULL DEFAULT '',
    followed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS page_likes (
    page_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (page_id, user_id)
);

CREATE TABLE IF NOT EXISTS page_comments (
    id TEXT PRIMARY KEY NOT NULL,
    page_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    author_name TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS page_reports (
    id TEXT PRIMARY KEY NOT NULL,
    page_id TEXT NOT NULL,
    reporter_id TEXT NOT NULL,
    reason TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (page_id, reporter_id)
);

CREATE TABLE IF NOT EXISTS page_bookmarks (
    page_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (page_id, user_id)
);

CREATE TABLE IF NOT EXISTS remote_pages (
    owner_id TEXT NOT NULL,
    page_id TEXT NOT NULL,
    owner_name TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    payload TEXT NOT NULL,
    source_uri TEXT NOT NULL DEFAULT '',
    received_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_seen_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (owner_id, page_id)
);

CREATE INDEX IF NOT EXISTS idx_history_played_at ON history(played_at DESC);
CREATE INDEX IF NOT EXISTS idx_playlist_items_playlist ON playlist_items(playlist_id, position);
CREATE INDEX IF NOT EXISTS idx_library_items_root ON library_items(root_id);
CREATE INDEX IF NOT EXISTS idx_user_pages_user ON user_pages(user_id);
CREATE INDEX IF NOT EXISTS idx_following_followed_at ON following(followed_at DESC);
CREATE INDEX IF NOT EXISTS idx_page_comments_page ON page_comments(page_id, created_at);
CREATE INDEX IF NOT EXISTS idx_page_likes_page ON page_likes(page_id);
CREATE INDEX IF NOT EXISTS idx_page_bookmarks_user ON page_bookmarks(user_id, saved_at DESC);
CREATE INDEX IF NOT EXISTS idx_remote_pages_seen ON remote_pages(last_seen_at DESC);
"#;

pub struct Database {
    connection: Mutex<Connection>,
    identity_key: Option<[u8; 32]>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> AppResult<Self> {
        Self::open_with_identity_key(path, None)
    }

    pub fn open_with_identity_key(
        path: impl AsRef<Path>,
        identity_key: Option<[u8; 32]>,
    ) -> AppResult<Self> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let database = Self {
            connection: Mutex::new(connection),
            identity_key,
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
        if version < 3 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS user_pages (
                    id TEXT PRIMARY KEY NOT NULL,
                    user_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    html_content TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    visit_count INTEGER NOT NULL DEFAULT 0,
                    is_public INTEGER NOT NULL DEFAULT 0
                );
                CREATE INDEX IF NOT EXISTS idx_user_pages_user ON user_pages(user_id);",
            )?;
        }
        if version < 4 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS following (
                    user_id TEXT PRIMARY KEY NOT NULL,
                    display_name TEXT NOT NULL DEFAULT '',
                    public_key TEXT NOT NULL DEFAULT '',
                    followed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                );
                CREATE INDEX IF NOT EXISTS idx_following_followed_at ON following(followed_at DESC);",
            )?;
        }
        if version < 5 && !column_exists(&transaction, "user_pages", "bio")? {
            transaction.execute_batch(
                "ALTER TABLE user_pages ADD COLUMN bio TEXT NOT NULL DEFAULT '';
                 ALTER TABLE user_pages ADD COLUMN avatar_url TEXT NOT NULL DEFAULT '';
                 ALTER TABLE user_pages ADD COLUMN links TEXT NOT NULL DEFAULT '[]';
                 ALTER TABLE user_pages ADD COLUMN show_favorites INTEGER NOT NULL DEFAULT 1;
                 ALTER TABLE user_pages ADD COLUMN show_playlists INTEGER NOT NULL DEFAULT 1;
                 ALTER TABLE user_pages ADD COLUMN show_following INTEGER NOT NULL DEFAULT 1;
                 ALTER TABLE user_pages ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private';
                 UPDATE user_pages SET visibility = CASE WHEN is_public = 1 THEN 'public' ELSE 'private' END;",
            )?;
        }
        if version < 6 {
            if !column_exists(&transaction, "user_pages", "support_url")? {
                transaction.execute_batch(
                    "ALTER TABLE user_pages ADD COLUMN support_url TEXT NOT NULL DEFAULT '';",
                )?;
            }
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS page_likes (
                    page_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    PRIMARY KEY (page_id, user_id)
                );
                CREATE TABLE IF NOT EXISTS page_comments (
                    id TEXT PRIMARY KEY NOT NULL,
                    page_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    author_name TEXT NOT NULL DEFAULT '',
                    content TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                );
                CREATE TABLE IF NOT EXISTS page_reports (
                    id TEXT PRIMARY KEY NOT NULL,
                    page_id TEXT NOT NULL,
                    reporter_id TEXT NOT NULL,
                    reason TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    UNIQUE (page_id, reporter_id)
                );
                CREATE TABLE IF NOT EXISTS page_bookmarks (
                    page_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    title TEXT NOT NULL DEFAULT '',
                    saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    PRIMARY KEY (page_id, user_id)
                );
                CREATE INDEX IF NOT EXISTS idx_page_comments_page ON page_comments(page_id, created_at);
                CREATE INDEX IF NOT EXISTS idx_page_likes_page ON page_likes(page_id);
                CREATE INDEX IF NOT EXISTS idx_page_bookmarks_user ON page_bookmarks(user_id, saved_at DESC);",
            )?;
        }
        if version < 7 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS remote_pages (
                    owner_id TEXT NOT NULL,
                    page_id TEXT NOT NULL,
                    owner_name TEXT NOT NULL DEFAULT '',
                    title TEXT NOT NULL DEFAULT '',
                    payload TEXT NOT NULL,
                    source_uri TEXT NOT NULL DEFAULT '',
                    received_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    last_seen_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    PRIMARY KEY (owner_id, page_id)
                );
                CREATE INDEX IF NOT EXISTS idx_remote_pages_seen ON remote_pages(last_seen_at DESC);",
            )?;
        }
        if version < 8 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS cloud_providers (
                    id TEXT PRIMARY KEY NOT NULL,
                    provider TEXT NOT NULL DEFAULT 'webdav',
                    endpoint TEXT NOT NULL DEFAULT '',
                    bucket TEXT NOT NULL DEFAULT '',
                    path TEXT NOT NULL DEFAULT '',
                    region TEXT NOT NULL DEFAULT '',
                    credentials_encrypted TEXT NOT NULL DEFAULT '',
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                );",
            )?;
        }
        if version < 9 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS ai_providers (
                    id TEXT PRIMARY KEY NOT NULL,
                    provider TEXT NOT NULL DEFAULT '',
                    kind TEXT NOT NULL DEFAULT 'local',
                    capabilities TEXT NOT NULL DEFAULT '',
                    endpoint TEXT NOT NULL DEFAULT '',
                    model TEXT NOT NULL DEFAULT '',
                    credentials_encrypted TEXT NOT NULL DEFAULT '',
                    enabled INTEGER NOT NULL DEFAULT 1,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                );",
            )?;
        }
        transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn cloud_providers_list(&self) -> AppResult<Vec<CloudProviderRow>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, provider, endpoint, bucket, path, region, credentials_encrypted,
                    created_at, updated_at FROM cloud_providers ORDER BY updated_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(CloudProviderRow {
                id: row.get(0)?,
                provider: row.get(1)?,
                endpoint: row.get(2)?,
                bucket: row.get(3)?,
                path: row.get(4)?,
                region: row.get(5)?,
                credentials_encrypted: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<CloudProviderRow>, _>>()?)
    }

    pub fn cloud_providers_get(&self, id: &str) -> AppResult<Option<CloudProviderRow>> {
        let connection = self.lock()?;
        let row = connection.query_row(
            "SELECT id, provider, endpoint, bucket, path, region, credentials_encrypted,
                    created_at, updated_at FROM cloud_providers WHERE id = ?1",
            [id],
            |row| {
                Ok(CloudProviderRow {
                    id: row.get(0)?,
                    provider: row.get(1)?,
                    endpoint: row.get(2)?,
                    bucket: row.get(3)?,
                    path: row.get(4)?,
                    region: row.get(5)?,
                    credentials_encrypted: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        );
        match row {
            Ok(r) => Ok(Some(r)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn cloud_providers_upsert(&self, row: &CloudProviderRow) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO cloud_providers (
                id, provider, endpoint, bucket, path, region, credentials_encrypted,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
                provider = excluded.provider,
                endpoint = excluded.endpoint,
                bucket = excluded.bucket,
                path = excluded.path,
                region = excluded.region,
                credentials_encrypted = excluded.credentials_encrypted,
                updated_at = excluded.updated_at",
            params![
                row.id,
                row.provider,
                row.endpoint,
                row.bucket,
                row.path,
                row.region,
                row.credentials_encrypted,
                row.created_at,
                row.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn cloud_providers_delete(&self, id: &str) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM cloud_providers WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn ai_providers_list(&self) -> AppResult<Vec<AiProviderRow>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, provider, kind, capabilities, endpoint, model,
                    credentials_encrypted, enabled, created_at, updated_at
             FROM ai_providers ORDER BY updated_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(AiProviderRow {
                id: row.get(0)?,
                provider: row.get(1)?,
                kind: row.get(2)?,
                capabilities: row.get(3)?,
                endpoint: row.get(4)?,
                model: row.get(5)?,
                credentials_encrypted: row.get(6)?,
                enabled: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<AiProviderRow>, _>>()?)
    }

    pub fn ai_providers_get(&self, id: &str) -> AppResult<Option<AiProviderRow>> {
        let connection = self.lock()?;
        let row = connection.query_row(
            "SELECT id, provider, kind, capabilities, endpoint, model,
                    credentials_encrypted, enabled, created_at, updated_at
             FROM ai_providers WHERE id = ?1",
            [id],
            |row| {
                Ok(AiProviderRow {
                    id: row.get(0)?,
                    provider: row.get(1)?,
                    kind: row.get(2)?,
                    capabilities: row.get(3)?,
                    endpoint: row.get(4)?,
                    model: row.get(5)?,
                    credentials_encrypted: row.get(6)?,
                    enabled: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            },
        );
        match row {
            Ok(r) => Ok(Some(r)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn ai_providers_upsert(&self, row: &AiProviderRow) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO ai_providers (
                id, provider, kind, capabilities, endpoint, model,
                credentials_encrypted, enabled, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
                provider = excluded.provider,
                kind = excluded.kind,
                capabilities = excluded.capabilities,
                endpoint = excluded.endpoint,
                model = excluded.model,
                credentials_encrypted = excluded.credentials_encrypted,
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
            params![
                row.id,
                row.provider,
                row.kind,
                row.capabilities,
                row.endpoint,
                row.model,
                row.credentials_encrypted,
                row.enabled,
                row.created_at,
                row.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn ai_providers_delete(&self, id: &str) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute("DELETE FROM ai_providers WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn lock(&self) -> AppResult<MutexGuard<'_, Connection>> {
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
        if let Some(value) = values.get("hdr_tone_mapping") {
            settings.hdr_tone_mapping = value == "true";
        }
        if let Some(value) = values.get("user_id") {
            settings.user_id = value.clone();
        }
        if let Some(value) = values.get("profile_name") {
            settings.profile_name = value.clone();
        }
        if let Some(value) = values.get("privacy_level") {
            settings.privacy_level = value.clone();
        }
        if let Some(value) = values.get("share_statistics") {
            settings.share_statistics = value == "true";
        }
        if let Some(value) = values.get("share_playlists") {
            settings.share_playlists = value == "true";
        }
        if let Some(value) = values.get("cloud_storage") {
            settings.cloud_storage = value.clone();
        }
        if let Some(value) = values.get("equalizer_enabled") {
            settings.equalizer_enabled = value == "true";
        }
        if let Some(value) = values.get("equalizer_preset") {
            settings.equalizer_preset = value.clone();
        }
        if let Some(value) = values.get("equalizer_bands") {
            // Parse the bands - expect format like "1.0,0.5,0.25,..."
            let bands: Result<Vec<f32>, _> =
                value.split(',').map(|s| s.trim().parse::<f32>()).collect();
            if let Ok(bands) = bands {
                if let Ok(bands) = <[f32; 10]>::try_from(bands) {
                    settings.equalizer_bands = bands;
                }
            }
        }
        if let Some(value) = values.get("recommendations_enabled") {
            settings.recommendations_enabled = value == "true";
        }
        if let Some(value) = values.get("recommendations_type") {
            settings.recommendations_type = value.clone();
        }
        if let Some(value) = values.get("ai_menu_expanded") {
            settings.ai_menu_expanded = value == "true";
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
            ("hdr_tone_mapping", settings.hdr_tone_mapping.to_string()),
            ("user_id", settings.user_id.clone()),
            ("profile_name", settings.profile_name.clone()),
            ("privacy_level", settings.privacy_level.clone()),
            ("share_statistics", settings.share_statistics.to_string()),
            ("share_playlists", settings.share_playlists.to_string()),
            ("cloud_storage", settings.cloud_storage.clone()),
            ("equalizer_enabled", settings.equalizer_enabled.to_string()),
            ("equalizer_preset", settings.equalizer_preset.clone()),
            (
                "equalizer_bands",
                settings
                    .equalizer_bands
                    .iter()
                    .map(|gain| gain.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            (
                "recommendations_enabled",
                settings.recommendations_enabled.to_string(),
            ),
            (
                "recommendations_type",
                settings.recommendations_type.clone(),
            ),
            ("ai_menu_expanded", settings.ai_menu_expanded.to_string()),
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

    /// Garantit un identifiant utilisateur stable et unique pour le réseau local.
    /// Les anciennes installations utilisent `vireoplayer-default-user` ; on le remplace
    /// et on migre les données locales qui y sont rattachées.
    pub fn ensure_local_user_id(&self) -> AppResult<String> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let current: Option<String> = transaction
            .query_row(
                "SELECT value FROM settings WHERE key = 'user_id'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let current = current.unwrap_or_default();
        let normalized = current.trim();
        if !normalized.is_empty() && normalized != "vireoplayer-default-user" {
            return Ok(normalized.to_string());
        }

        let user_id = uuid::Uuid::new_v4().to_string();
        transaction.execute(
            "INSERT INTO settings (key, value) VALUES ('user_id', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP",
            params![user_id],
        )?;
        let mut previous_ids = vec![current.clone()];
        if current != "vireoplayer-default-user" {
            previous_ids.push("vireoplayer-default-user".to_string());
        }
        for previous_id in previous_ids {
            if previous_id == user_id {
                continue;
            }
            for (table, column) in [
                ("user_pages", "user_id"),
                ("page_likes", "user_id"),
                ("page_comments", "user_id"),
                ("page_reports", "reporter_id"),
                ("page_bookmarks", "user_id"),
                ("remote_pages", "owner_id"),
            ] {
                transaction.execute(
                    &format!("UPDATE {table} SET {column} = ?1 WHERE {column} = ?2"),
                    params![user_id, previous_id],
                )?;
            }
        }
        transaction.commit()?;
        Ok(user_id)
    }

    /// Garantit un identifiant de pair local distinct de l'identité utilisateur.
    pub fn ensure_local_peer_id(&self) -> AppResult<String> {
        let connection = self.lock()?;
        let current: Option<String> = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'local_peer_id'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(peer_id) = current {
            let peer_id = peer_id.trim().to_string();
            if !peer_id.is_empty() {
                return Ok(peer_id);
            }
        }

        let peer_id = uuid::Uuid::new_v4().to_string();
        connection.execute(
            "INSERT INTO settings (key, value) VALUES ('local_peer_id', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP",
            params![peer_id],
        )?;
        Ok(peer_id)
    }

    pub fn identity_get(&self) -> AppResult<Option<UserIdentity>> {
        let connection = self.lock()?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_identity (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id TEXT NOT NULL UNIQUE,
                public_key TEXT NOT NULL,
                private_key_encrypted TEXT NOT NULL,
                qr_code_base64 TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                is_verified INTEGER NOT NULL DEFAULT 0,
                friend_since TEXT,
                recommended_friends TEXT,
                friends_count INTEGER NOT NULL DEFAULT 0
            )",
        )?;
        let identity = connection
            .query_row(
                "SELECT user_id, public_key, private_key_encrypted, qr_code_base64,
                        created_at, is_verified, friend_since, recommended_friends, friends_count
                 FROM user_identity ORDER BY id DESC LIMIT 1",
                [],
                |row| {
                    let recommended: Option<String> = row.get(7)?;
                    let friends_count: i64 = row.get(8)?;
                    Ok(UserIdentity {
                        id: row.get(0)?,
                        public_key: row.get(1)?,
                        private_key: row.get(2)?,
                        qr_code_base64: row.get(3)?,
                        created_at: row.get(4)?,
                        is_verified: row.get(5)?,
                        friend_since: row.get(6)?,
                        recommended_friends: recommended
                            .and_then(|value| serde_json::from_str(&value).ok())
                            .unwrap_or_default(),
                        friends_count: friends_count.max(0) as usize,
                    })
                },
            )
            .optional()?;
        let Some(mut identity) = identity else {
            return Ok(None);
        };
        if let Some(key) = self.identity_key.as_ref() {
            let was_encrypted = identity.private_key.starts_with("v1:");
            let plaintext = security::decrypt_secret(key, &identity.private_key)?;
            if !was_encrypted {
                let encrypted = security::encrypt_secret(key, &plaintext)?;
                connection.execute(
                    "UPDATE user_identity SET private_key_encrypted = ?1 WHERE user_id = ?2",
                    params![encrypted, identity.id],
                )?;
            }
            identity.private_key = plaintext;
        }
        Ok(Some(identity))
    }

    pub fn identity_replace(&self, identity: &UserIdentity) -> AppResult<()> {
        let private_key = match self.identity_key.as_ref() {
            Some(key) => security::encrypt_secret(key, &identity.private_key)?,
            None => identity.private_key.clone(),
        };
        let mut connection = self.lock()?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_identity (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id TEXT NOT NULL UNIQUE,
                public_key TEXT NOT NULL,
                private_key_encrypted TEXT NOT NULL,
                qr_code_base64 TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                is_verified INTEGER NOT NULL DEFAULT 0,
                friend_since TEXT,
                recommended_friends TEXT,
                friends_count INTEGER NOT NULL DEFAULT 0
            )",
        )?;
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM user_identity", [])?;
        transaction.execute(
            "INSERT INTO user_identity (
                user_id, public_key, private_key_encrypted, qr_code_base64,
                created_at, is_verified, friend_since, recommended_friends, friends_count
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                identity.id,
                identity.public_key,
                private_key,
                identity.qr_code_base64,
                identity.created_at,
                identity.is_verified as i32,
                identity.friend_since,
                serde_json::to_string(&identity.recommended_friends)?,
                identity.friends_count as i64
            ],
        )?;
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
        let items = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppError::from)?;
        Ok(items
            .into_iter()
            .filter(|item| !crate::library::is_hidden_or_resource_fork(Path::new(&item.path)))
            .collect())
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
            Ok(StreamSource::Remote {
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
                    Ok(StreamSource::Remote {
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

    pub fn pages_create(&self, page: &crate::commands::pages::UserPage) -> AppResult<()> {
        let connection = self.lock()?;
        let links = serde_json::to_string(&page.links)?;
        connection.execute(
            "INSERT INTO user_pages (
                id, user_id, title, html_content, bio, avatar_url, support_url, links,
                show_favorites, show_playlists, show_following, visibility,
                created_at, visit_count, is_public
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                page.id,
                page.user_id,
                page.title,
                page.html_content,
                page.bio,
                page.avatar_url,
                page.support_url,
                links,
                page.show_favorites as i32,
                page.show_playlists as i32,
                page.show_following as i32,
                page.visibility,
                page.created_at,
                page.visit_count,
                page.is_public as i32
            ],
        )?;
        Ok(())
    }

    pub fn pages_get(&self, page_id: &str) -> AppResult<Option<crate::commands::pages::UserPage>> {
        let connection = self.lock()?;
        let row = connection
            .query_row(
                "SELECT id, user_id, title, html_content, bio, avatar_url, support_url, links,
                        show_favorites, show_playlists, show_following, visibility,
                        created_at, visit_count, is_public
                 FROM user_pages WHERE id = ?1",
                params![page_id],
                user_page_row,
            )
            .optional()?;
        Ok(row)
    }

    pub fn pages_update(&self, page: &crate::commands::pages::UserPage) -> AppResult<bool> {
        let connection = self.lock()?;
        let links = serde_json::to_string(&page.links)?;
        let updated = connection.execute(
            "UPDATE user_pages
             SET title = ?1, html_content = ?2, bio = ?3, avatar_url = ?4, support_url = ?5,
                 links = ?6, show_favorites = ?7, show_playlists = ?8, show_following = ?9,
                 visibility = ?10, is_public = ?11
             WHERE id = ?12 AND user_id = ?13",
            params![
                page.title,
                page.html_content,
                page.bio,
                page.avatar_url,
                page.support_url,
                links,
                page.show_favorites as i32,
                page.show_playlists as i32,
                page.show_following as i32,
                page.visibility,
                page.is_public as i32,
                page.id,
                page.user_id
            ],
        )?;
        Ok(updated > 0)
    }

    pub fn pages_delete(&self, page_id: &str, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let deleted = connection.execute(
            "DELETE FROM user_pages WHERE id = ?1 AND user_id = ?2",
            params![page_id, user_id],
        )?;
        Ok(deleted > 0)
    }

    pub fn pages_list(
        &self,
        user_id: &str,
        visibility: &str,
    ) -> AppResult<Vec<crate::commands::pages::UserPage>> {
        let connection = self.lock()?;
        let filter = match visibility {
            "public" => "visibility = 'public'",
            "friends" => "visibility IN ('public', 'friends') OR user_id = ?1",
            "private" => "user_id = ?1",
            _ => "visibility = 'public'",
        };
        let mut statement = connection.prepare(&format!(
            "SELECT id, user_id, title, html_content, bio, avatar_url, support_url, links,
                    show_favorites, show_playlists, show_following, visibility,
                    created_at, visit_count, is_public
             FROM user_pages WHERE {} ORDER BY created_at DESC",
            filter
        ))?;
        let pages = match visibility {
            "friends" | "private" => statement
                .query_map(params![user_id], user_page_row)?
                .collect::<Result<Vec<_>, _>>()?,
            _ => statement
                .query_map([], user_page_row)?
                .collect::<Result<Vec<_>, _>>()?,
        };
        Ok(pages)
    }

    pub fn pages_increment_visit(&self, page_id: &str) -> AppResult<()> {
        let connection = self.lock()?;
        connection.execute(
            "UPDATE user_pages SET visit_count = visit_count + 1 WHERE id = ?1",
            params![page_id],
        )?;
        Ok(())
    }

    pub fn remote_page_upsert(&self, page: &SharedPage, source_uri: &str) -> AppResult<()> {
        let connection = self.lock()?;
        let payload = serde_json::to_string(page)?;
        connection.execute(
            "INSERT INTO remote_pages (
                owner_id, page_id, owner_name, title, payload, source_uri, received_at, last_seen_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT(owner_id, page_id) DO UPDATE SET
                owner_name = excluded.owner_name,
                title = excluded.title,
                payload = excluded.payload,
                source_uri = excluded.source_uri,
                last_seen_at = CURRENT_TIMESTAMP",
            params![
                page.owner_id,
                page.page_id,
                page.owner_name,
                page.title,
                payload,
                source_uri
            ],
        )?;
        Ok(())
    }

    pub fn remote_page_get(&self, owner_id: &str, page_id: &str) -> AppResult<Option<SharedPage>> {
        let connection = self.lock()?;
        let payload = connection
            .query_row(
                "SELECT payload FROM remote_pages WHERE owner_id = ?1 AND page_id = ?2",
                params![owner_id, page_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        match payload {
            Some(payload) => Ok(Some(serde_json::from_str(&payload)?)),
            None => Ok(None),
        }
    }

    pub fn remote_pages_list(&self, limit: i64) -> AppResult<Vec<SharedPage>> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT payload FROM remote_pages ORDER BY last_seen_at DESC LIMIT ?1")?;
        let rows = statement.query_map(params![limit.max(1)], |row| row.get::<_, String>(0))?;
        let mut pages = Vec::new();
        for row in rows {
            pages.push(serde_json::from_str(&row?)?);
        }
        Ok(pages)
    }

    pub fn page_like(&self, page_id: &str, user_id: &str, liked: bool) -> AppResult<()> {
        let connection = self.lock()?;
        if liked {
            connection.execute(
                "INSERT INTO page_likes (page_id, user_id) VALUES (?1, ?2)
                 ON CONFLICT(page_id, user_id) DO NOTHING",
                params![page_id, user_id],
            )?;
        } else {
            connection.execute(
                "DELETE FROM page_likes WHERE page_id = ?1 AND user_id = ?2",
                params![page_id, user_id],
            )?;
        }
        Ok(())
    }

    pub fn page_liked(&self, page_id: &str, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_likes WHERE page_id = ?1 AND user_id = ?2",
            params![page_id, user_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn page_like_count(&self, page_id: &str) -> AppResult<i64> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_likes WHERE page_id = ?1",
            params![page_id],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn page_comments(&self, page_id: &str) -> AppResult<Vec<PageComment>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, page_id, user_id, author_name, content, created_at
             FROM page_comments WHERE page_id = ?1
             ORDER BY created_at ASC, id ASC",
        )?;
        let comments = statement
            .query_map(params![page_id], |row| {
                Ok(PageComment {
                    id: row.get(0)?,
                    page_id: row.get(1)?,
                    user_id: row.get(2)?,
                    author_name: row.get(3)?,
                    content: row.get(4)?,
                    created_at: row.get(5)?,
                    is_owner: false,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(comments)
    }

    pub fn page_comment_add(
        &self,
        page_id: &str,
        user_id: &str,
        author_name: &str,
        content: &str,
    ) -> AppResult<PageComment> {
        let connection = self.lock()?;
        let id = uuid::Uuid::new_v4().to_string();
        let created_at = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let author_name = author_name.trim();
        let author_name = if author_name.is_empty() {
            user_id
        } else {
            author_name
        };
        connection.execute(
            "INSERT INTO page_comments (id, page_id, user_id, author_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, page_id, user_id, author_name, content, created_at],
        )?;
        Ok(PageComment {
            id,
            page_id: page_id.to_string(),
            user_id: user_id.to_string(),
            author_name: author_name.to_string(),
            content: content.to_string(),
            created_at,
            is_owner: true,
        })
    }

    pub fn page_comment_delete(&self, comment_id: &str, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let deleted = connection.execute(
            "DELETE FROM page_comments WHERE id = ?1 AND user_id = ?2",
            params![comment_id, user_id],
        )?;
        Ok(deleted > 0)
    }

    pub fn page_comment_count(&self, page_id: &str) -> AppResult<i64> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_comments WHERE page_id = ?1",
            params![page_id],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn page_report(&self, page_id: &str, reporter_id: &str, reason: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let id = uuid::Uuid::new_v4().to_string();
        let inserted = connection.execute(
            "INSERT INTO page_reports (id, page_id, reporter_id, reason)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(page_id, reporter_id) DO NOTHING",
            params![id, page_id, reporter_id, reason],
        )?;
        Ok(inserted > 0)
    }

    pub fn page_report_count(&self, page_id: &str) -> AppResult<i64> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_reports WHERE page_id = ?1",
            params![page_id],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn page_bookmark(
        &self,
        page_id: &str,
        user_id: &str,
        title: &str,
        saved: bool,
    ) -> AppResult<()> {
        let connection = self.lock()?;
        if saved {
            connection.execute(
                "INSERT INTO page_bookmarks (page_id, user_id, title)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(page_id, user_id) DO UPDATE SET
                     title = excluded.title,
                     saved_at = CURRENT_TIMESTAMP",
                params![page_id, user_id, title],
            )?;
        } else {
            connection.execute(
                "DELETE FROM page_bookmarks WHERE page_id = ?1 AND user_id = ?2",
                params![page_id, user_id],
            )?;
        }
        Ok(())
    }

    pub fn page_bookmarked(&self, page_id: &str, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_bookmarks WHERE page_id = ?1 AND user_id = ?2",
            params![page_id, user_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn page_bookmark_count(&self, page_id: &str) -> AppResult<i64> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM page_bookmarks WHERE page_id = ?1",
            params![page_id],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn page_bookmarks(&self, user_id: &str) -> AppResult<Vec<PageBookmark>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT page_id, title, saved_at
             FROM page_bookmarks WHERE user_id = ?1
             ORDER BY saved_at DESC",
        )?;
        let bookmarks = statement
            .query_map(params![user_id], |row| {
                Ok(PageBookmark {
                    page_id: row.get(0)?,
                    title: row.get(1)?,
                    saved_at: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(bookmarks)
    }

    pub fn following_contains(&self, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM following WHERE user_id = ?1",
            params![user_id.trim()],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn following_get(&self, user_id: &str) -> AppResult<Option<FollowingUser>> {
        let connection = self.lock()?;
        let user = connection
            .query_row(
                "SELECT user_id, display_name, public_key, followed_at
                 FROM following WHERE user_id = ?1",
                params![user_id.trim()],
                |row| {
                    Ok(FollowingUser {
                        user_id: row.get(0)?,
                        display_name: row.get(1)?,
                        public_key: row.get(2)?,
                        followed_at: row.get(3)?,
                    })
                },
            )
            .optional()?;
        Ok(user)
    }

    pub fn following_list(&self) -> AppResult<Vec<FollowingUser>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT user_id, display_name, public_key, followed_at
             FROM following ORDER BY followed_at DESC, user_id",
        )?;
        let users = statement
            .query_map([], |row| {
                Ok(FollowingUser {
                    user_id: row.get(0)?,
                    display_name: row.get(1)?,
                    public_key: row.get(2)?,
                    followed_at: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(users)
    }

    pub fn following_add(
        &self,
        user_id: &str,
        display_name: &str,
        public_key: &str,
    ) -> AppResult<FollowingUser> {
        let user_id = user_id.trim();
        if user_id.is_empty() {
            return Err(AppError::Validation(
                "identifiant utilisateur requis".to_string(),
            ));
        }
        let display_name = display_name.trim();
        let display_name = if display_name.is_empty() {
            user_id
        } else {
            display_name
        };
        let public_key = public_key.trim();

        let connection = self.lock()?;
        connection.execute(
            "INSERT INTO following (user_id, display_name, public_key)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(user_id) DO UPDATE SET
                 display_name = excluded.display_name,
                 public_key = CASE
                     WHEN excluded.public_key = '' THEN following.public_key
                     ELSE excluded.public_key
                 END",
            params![user_id, display_name, public_key],
        )?;
        let user = connection.query_row(
            "SELECT user_id, display_name, public_key, followed_at
             FROM following WHERE user_id = ?1",
            params![user_id],
            |row| {
                Ok(FollowingUser {
                    user_id: row.get(0)?,
                    display_name: row.get(1)?,
                    public_key: row.get(2)?,
                    followed_at: row.get(3)?,
                })
            },
        )?;
        Ok(user)
    }

    pub fn following_remove(&self, user_id: &str) -> AppResult<bool> {
        let connection = self.lock()?;
        let deleted = connection.execute(
            "DELETE FROM following WHERE user_id = ?1",
            params![user_id.trim()],
        )?;
        Ok(deleted > 0)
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

fn user_page_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<crate::commands::pages::UserPage> {
    let links: String = row.get(7)?;
    Ok(crate::commands::pages::UserPage {
        id: row.get(0)?,
        user_id: row.get(1)?,
        title: row.get(2)?,
        html_content: row.get(3)?,
        bio: row.get(4)?,
        avatar_url: row.get(5)?,
        support_url: row.get(6)?,
        links: serde_json::from_str(&links).unwrap_or_default(),
        show_favorites: row.get::<_, i32>(8)? != 0,
        show_playlists: row.get::<_, i32>(9)? != 0,
        show_following: row.get::<_, i32>(10)? != 0,
        visibility: row.get(11)?,
        created_at: row.get(12)?,
        visit_count: row.get(13)?,
        is_public: row.get::<_, i32>(14)? != 0,
    })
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
    fn stores_and_replaces_identity() {
        use crate::identity::IdentityManager;

        let database = database();
        let identity = IdentityManager::generate_identity("user-1");
        database.identity_replace(&identity).unwrap();
        let loaded = database.identity_get().unwrap().unwrap();
        assert_eq!(loaded.id, "user-1");
        assert_eq!(loaded.public_key, identity.public_key);
        assert_eq!(loaded.private_key, identity.private_key);

        let regenerated = IdentityManager::generate_identity("user-1");
        database.identity_replace(&regenerated).unwrap();
        let loaded = database.identity_get().unwrap().unwrap();
        assert_eq!(loaded.public_key, regenerated.public_key);
    }

    #[test]
    fn encrypts_private_key_at_rest_with_identity_key() {
        use crate::identity::IdentityManager;

        let database = Database::open_with_identity_key(":memory:", Some([5u8; 32])).unwrap();
        let identity = IdentityManager::generate_identity("user-secret");
        database.identity_replace(&identity).unwrap();

        let stored: String = database
            .lock()
            .unwrap()
            .query_row(
                "SELECT private_key_encrypted FROM user_identity LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(stored.starts_with("v1:"));
        assert!(!stored.contains(&identity.private_key));

        let loaded = database.identity_get().unwrap().unwrap();
        assert_eq!(loaded.private_key, identity.private_key);
        assert_eq!(loaded.public_key, identity.public_key);
    }

    #[test]
    fn migrates_legacy_plaintext_private_key() {
        use crate::identity::IdentityManager;

        let database = Database::open_with_identity_key(":memory:", Some([6u8; 32])).unwrap();
        let identity = IdentityManager::generate_identity("user-legacy");
        database
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO user_identity (
                    user_id, public_key, private_key_encrypted, qr_code_base64,
                    created_at, is_verified, friend_since, recommended_friends, friends_count
                 ) VALUES (?1, ?2, ?3, ?4, ?5, 0, NULL, '[]', 0)",
                params![
                    identity.id,
                    identity.public_key,
                    identity.private_key,
                    identity.qr_code_base64,
                    identity.created_at
                ],
            )
            .unwrap();

        let loaded = database.identity_get().unwrap().unwrap();
        assert_eq!(loaded.private_key, identity.private_key);
        let stored: String = database
            .lock()
            .unwrap()
            .query_row(
                "SELECT private_key_encrypted FROM user_identity LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(stored.starts_with("v1:"));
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
    fn generates_and_migrates_local_user_id() {
        use crate::commands::pages::UserPage;

        let database = database();
        let page = UserPage {
            id: "page-1".to_string(),
            user_id: "vireoplayer-default-user".to_string(),
            title: "Page locale".to_string(),
            html_content: String::new(),
            bio: String::new(),
            avatar_url: String::new(),
            support_url: String::new(),
            links: Vec::new(),
            show_favorites: true,
            show_playlists: true,
            show_following: true,
            visibility: "private".to_string(),
            created_at: "2026-01-01 00:00:00".to_string(),
            visit_count: 0,
            is_public: false,
        };
        database.pages_create(&page).unwrap();

        let user_id = database.ensure_local_user_id().unwrap();
        assert_ne!(user_id, "vireoplayer-default-user");
        assert_eq!(database.settings_get_all().unwrap().user_id, user_id);
        assert_eq!(
            database.pages_get("page-1").unwrap().unwrap().user_id,
            user_id
        );

        let again = database.ensure_local_user_id().unwrap();
        assert_eq!(again, user_id);
    }

    #[test]
    fn generates_local_peer_id_separate_from_user_id() {
        let database = database();
        let user_id = database.ensure_local_user_id().unwrap();
        let peer_id = database.ensure_local_peer_id().unwrap();

        assert_ne!(peer_id, user_id);
        assert_ne!(peer_id, "vireoplayer-default-user");
        assert_eq!(database.ensure_local_peer_id().unwrap(), peer_id);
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
    fn stores_and_updates_structured_pages() {
        use crate::commands::pages::UserPage;

        let database = database();
        let page = UserPage {
            id: "page-1".to_string(),
            user_id: "user-1".to_string(),
            title: "Ma page".to_string(),
            html_content: String::new(),
            bio: "Présentation".to_string(),
            avatar_url: "https://example.test/avatar.png".to_string(),
            support_url: "https://example.test/support".to_string(),
            links: vec!["https://example.test".to_string()],
            show_favorites: true,
            show_playlists: false,
            show_following: true,
            visibility: "public".to_string(),
            created_at: "2026-01-01 00:00:00".to_string(),
            visit_count: 0,
            is_public: true,
        };
        database.pages_create(&page).unwrap();
        let loaded = database.pages_get("page-1").unwrap().unwrap();
        assert_eq!(loaded.bio, "Présentation");
        assert_eq!(loaded.links, vec!["https://example.test"]);
        assert!(loaded.show_favorites);
        assert!(!loaded.show_playlists);

        let updated = UserPage {
            title: "Titre modifié".to_string(),
            visibility: "private".to_string(),
            is_public: false,
            ..loaded
        };
        assert!(database.pages_update(&updated).unwrap());
        assert_eq!(database.pages_list("user-1", "private").unwrap().len(), 1);
        assert!(database.pages_list("user-2", "public").unwrap().is_empty());
    }

    #[test]
    fn stores_page_interactions() {
        let database = database();

        database.page_like("page-1", "user-1", true).unwrap();
        assert!(database.page_liked("page-1", "user-1").unwrap());
        assert_eq!(database.page_like_count("page-1").unwrap(), 1);
        database.page_like("page-1", "user-1", false).unwrap();
        assert!(!database.page_liked("page-1", "user-1").unwrap());

        let comment = database
            .page_comment_add("page-1", "user-1", "Alice", "Bonjour")
            .unwrap();
        assert_eq!(database.page_comments("page-1").unwrap().len(), 1);
        assert_eq!(database.page_comment_count("page-1").unwrap(), 1);
        assert!(!database.page_comment_delete(&comment.id, "user-2").unwrap());
        assert!(database.page_comment_delete(&comment.id, "user-1").unwrap());

        assert!(database
            .page_report("page-1", "user-2", "contenu inapproprié")
            .unwrap());
        assert!(!database.page_report("page-1", "user-2", "doublon").unwrap());
        assert_eq!(database.page_report_count("page-1").unwrap(), 1);

        database
            .page_bookmark("page-1", "user-1", "Ma page", true)
            .unwrap();
        assert!(database.page_bookmarked("page-1", "user-1").unwrap());
        assert_eq!(database.page_bookmark_count("page-1").unwrap(), 1);
        assert_eq!(database.page_bookmarks("user-1").unwrap().len(), 1);
        database
            .page_bookmark("page-1", "user-1", "Ma page", false)
            .unwrap();
        assert!(!database.page_bookmarked("page-1", "user-1").unwrap());

        database.following_add("user-1", "Alice", "").unwrap();
        assert!(database.following_contains("user-1").unwrap());
        assert!(!database.following_contains("user-2").unwrap());
    }

    #[test]
    fn stores_remote_pages() {
        use crate::sharing::{SharedPage, SHARE_SCHEMA, SHARE_VERSION};

        let database = database();
        let page = SharedPage {
            schema: SHARE_SCHEMA.to_string(),
            version: SHARE_VERSION,
            page_id: "page-1".to_string(),
            owner_id: "user-1".to_string(),
            owner_name: "Alice".to_string(),
            title: "Page distante".to_string(),
            bio: "Depuis un pair".to_string(),
            avatar_url: String::new(),
            support_url: String::new(),
            links: vec!["https://example.test".to_string()],
            show_favorites: true,
            show_playlists: true,
            show_following: false,
            visibility: "public".to_string(),
            created_at: "2026-01-01 00:00:00".to_string(),
        };

        database
            .remote_page_upsert(&page, "vireoplayer://page/user-1/page-1?v=1")
            .unwrap();
        let loaded = database
            .remote_page_get("user-1", "page-1")
            .unwrap()
            .unwrap();
        assert_eq!(loaded.title, "Page distante");
        assert_eq!(database.remote_pages_list(10).unwrap().len(), 1);

        let updated = SharedPage {
            title: "Titre mis à jour".to_string(),
            ..page
        };
        database
            .remote_page_upsert(&updated, "vireoplayer://page/user-1/page-1?v=1")
            .unwrap();
        assert_eq!(
            database
                .remote_page_get("user-1", "page-1")
                .unwrap()
                .unwrap()
                .title,
            "Titre mis à jour"
        );
        assert_eq!(database.remote_pages_list(10).unwrap().len(), 1);
    }

    #[test]
    fn adds_updates_and_removes_following() {
        let database = database();
        let user = database
            .following_add("peer-1", "Alice", "public-key")
            .unwrap();
        assert_eq!(user.display_name, "Alice");
        assert_eq!(
            database
                .following_get("peer-1")
                .unwrap()
                .unwrap()
                .public_key,
            "public-key"
        );

        let updated = database.following_add("peer-1", "", "").unwrap();
        assert_eq!(updated.display_name, "peer-1");
        assert_eq!(updated.public_key, "public-key");
        assert_eq!(database.following_list().unwrap().len(), 1);

        assert!(database.following_remove("peer-1").unwrap());
        assert!(database.following_list().unwrap().is_empty());
        assert!(!database.following_remove("peer-1").unwrap());
    }

    #[test]
    fn rejects_empty_following_id() {
        let database = database();
        assert!(database.following_add("  ", "Alice", "").is_err());
    }

    #[test]
    fn migrates_legacy_favorites_table() {
        use std::time::SystemTime;

        let path = std::env::temp_dir().join(format!(
            "vireoplayer-migration-{}-{}.db",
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
    crate::library::is_media_file(path)
}
