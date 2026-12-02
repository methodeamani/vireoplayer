use chacha20poly1305::aead::{Aead, KeyInit, OsRng};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::favorites::Favorite;
use crate::following::FollowingUser;
use crate::history::HistoryEntry;
use crate::identity::UserIdentity;
use crate::library::{LibraryItem, LibraryRoot};
use crate::playlist::{PlaylistItem, PlaylistSummary};
use crate::security;
use crate::settings::AppSettings;

const BACKUP_VERSION: u32 = 1;
const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 12;
const SALT_LENGTH: usize = 16;
const BACKUP_MAGIC: &[u8] = b"VIREOPLAYER_BACKUP_V1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub version: u32,
    pub created_at: String,
    pub app_version: String,
    pub user_id: String,
    pub tables: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupData {
    pub manifest: BackupManifest,
    pub settings: AppSettings,
    pub identity: Option<UserIdentity>,
    pub identity_private_key: Option<String>,
    pub library_roots: Vec<LibraryRoot>,
    pub library_items: Vec<LibraryItem>,
    pub playlists: Vec<PlaylistSummary>,
    pub playlist_items: Vec<PlaylistItem>,
    pub history: Vec<HistoryEntry>,
    pub favorites: Vec<Favorite>,
    pub stream_sources: Vec<crate::streaming::StreamSource>,
    pub user_pages: Vec<crate::commands::pages::UserPage>,
    pub following: Vec<FollowingUser>,
    pub remote_pages: Vec<RemotePageBackup>,
    pub page_likes: Vec<PageLikeBackup>,
    pub page_comments: Vec<crate::commands::pages::PageComment>,
    pub page_bookmarks: Vec<PageBookmarkBackup>,
    pub page_reports: Vec<PageReportBackup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageLikeBackup {
    pub page_id: String,
    pub user_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageBookmarkBackup {
    pub page_id: String,
    pub user_id: String,
    pub title: String,
    pub saved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageReportBackup {
    pub id: String,
    pub page_id: String,
    pub reporter_id: String,
    pub reason: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePageBackup {
    #[serde(flatten)]
    pub page: crate::sharing::SharedPage,
    pub source_uri: String,
    pub received_at: String,
    pub last_seen_at: String,
}

/// Dérive une clé de chiffrement à partir d'un mot de passe (PBKDF2-HMAC-SHA256, 100k itérations)
fn derive_key(password: &str, salt: &[u8; SALT_LENGTH]) -> [u8; KEY_LENGTH] {
    use pbkdf2::pbkdf2_hmac_array;
    use sha2::Sha256;
    pbkdf2_hmac_array::<Sha256, KEY_LENGTH>(password.as_bytes(), salt, 100_000)
}

/// Chiffre les données avec ChaCha20-Poly1305 (nonce aléatoire)
fn encrypt_data(key: &[u8; KEY_LENGTH], plaintext: &[u8]) -> AppResult<Vec<u8>> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut nonce = [0u8; NONCE_LENGTH];
    OsRng.fill_bytes(&mut nonce);
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext)
        .map_err(|_| AppError::Validation("chiffrement impossible".to_string()))?;
    let mut result = Vec::with_capacity(NONCE_LENGTH + ciphertext.len());
    result.extend_from_slice(&nonce);
    result.extend_from_slice(&ciphertext);
    Ok(result)
}

/// Déchiffre les données
fn decrypt_data(key: &[u8; KEY_LENGTH], ciphertext: &[u8]) -> AppResult<Vec<u8>> {
    if ciphertext.len() < NONCE_LENGTH {
        return Err(AppError::Validation(
            "données chiffrées invalides".to_string(),
        ));
    }
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let (nonce_bytes, ciphertext) = ciphertext.split_at(NONCE_LENGTH);
    let nonce: [u8; NONCE_LENGTH] = nonce_bytes.try_into().unwrap();
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext)
        .map_err(|_| {
            AppError::Validation("déchiffrement impossible: mot de passe incorrect".to_string())
        })?;
    Ok(plaintext)
}

/// Exporte toutes les données utilisateur vers un blob chiffré
pub fn export_backup(
    database: &Database,
    _identity_key: &[u8; 32],
    password: &str,
) -> AppResult<Vec<u8>> {
    let settings = database.settings_get_all()?;
    let user_id = settings.user_id.clone();

    let identity = database.identity_get()?;
    let identity_private_key = identity.as_ref().map(|i| i.private_key.clone());
    let library_roots = database.library_roots()?;
    let library_items = database.library_items(None)?;
    let playlists = database.playlists_list()?;
    let mut playlist_items = Vec::new();
    for playlist in &playlists {
        playlist_items.extend(database.playlist_items(playlist.id)?);
    }
    let history = database.history_list(1000)?;
    let favorites = database.favorites_list()?;
    let stream_sources = database.streaming_sources()?;
    let user_pages = database.pages_list(&user_id, "private")?;
    let following = database.following_list()?;
    let remote_pages = {
        let connection = database.lock()?;
        let mut stmt = connection.prepare(
            "SELECT owner_id, page_id, owner_name, title, payload, source_uri, received_at, last_seen_at
             FROM remote_pages ORDER BY last_seen_at DESC LIMIT 500",
        )?;
        let rows = stmt.query_map([], |row| {
            let payload: String = row.get(4)?;
            let page: crate::sharing::SharedPage =
                serde_json::from_str(&payload).unwrap_or_else(|_| crate::sharing::SharedPage {
                    schema: "vireoplayer.page".to_string(),
                    version: 1,
                    page_id: row.get(1).unwrap_or_default(),
                    owner_id: row.get(0).unwrap_or_default(),
                    owner_name: row.get(2).unwrap_or_default(),
                    title: row.get(3).unwrap_or_default(),
                    bio: String::new(),
                    avatar_url: String::new(),
                    support_url: String::new(),
                    links: Vec::new(),
                    show_favorites: true,
                    show_playlists: true,
                    show_following: true,
                    visibility: "private".to_string(),
                    created_at: row.get(6).unwrap_or_default(),
                });
            Ok(RemotePageBackup {
                page,
                source_uri: row.get(5).unwrap_or_default(),
                received_at: row.get(6).unwrap_or_default(),
                last_seen_at: row.get(7).unwrap_or_default(),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let page_likes = {
        let connection = database.lock()?;
        let mut stmt = connection.prepare("SELECT page_id, user_id, created_at FROM page_likes")?;
        let rows = stmt.query_map([], |row| {
            Ok(PageLikeBackup {
                page_id: row.get(0)?,
                user_id: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let page_comments = {
        let connection = database.lock()?;
        let mut stmt = connection.prepare(
            "SELECT id, page_id, user_id, author_name, content, created_at FROM page_comments",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(crate::commands::pages::PageComment {
                id: row.get(0)?,
                page_id: row.get(1)?,
                user_id: row.get(2)?,
                author_name: row.get(3)?,
                content: row.get(4)?,
                created_at: row.get(5)?,
                is_owner: false,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let page_bookmarks = {
        let connection = database.lock()?;
        let mut stmt =
            connection.prepare("SELECT page_id, user_id, title, saved_at FROM page_bookmarks")?;
        let rows = stmt.query_map([], |row| {
            Ok(PageBookmarkBackup {
                page_id: row.get(0)?,
                user_id: row.get(1)?,
                title: row.get(2)?,
                saved_at: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let page_reports = {
        let connection = database.lock()?;
        let mut stmt = connection
            .prepare("SELECT id, page_id, reporter_id, reason, created_at FROM page_reports")?;
        let rows = stmt.query_map([], |row| {
            Ok(PageReportBackup {
                id: row.get(0)?,
                page_id: row.get(1)?,
                reporter_id: row.get(2)?,
                reason: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let manifest = BackupManifest {
        version: BACKUP_VERSION,
        created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        user_id: user_id.clone(),
        tables: vec![
            "settings".to_string(),
            "identity".to_string(),
            "library_roots".to_string(),
            "library_items".to_string(),
            "playlists".to_string(),
            "playlist_items".to_string(),
            "history".to_string(),
            "favorites".to_string(),
            "stream_sources".to_string(),
            "user_pages".to_string(),
            "following".to_string(),
            "remote_pages".to_string(),
            "page_likes".to_string(),
            "page_comments".to_string(),
            "page_bookmarks".to_string(),
            "page_reports".to_string(),
        ],
    };

    let backup = BackupData {
        manifest,
        settings,
        identity,
        identity_private_key,
        library_roots,
        library_items,
        playlists,
        playlist_items,
        history,
        favorites,
        stream_sources,
        user_pages,
        following,
        remote_pages,
        page_likes,
        page_comments,
        page_bookmarks,
        page_reports,
    };

    let json = serde_json::to_vec(&backup).map_err(|e| AppError::Validation(e.to_string()))?;

    let mut salt = [0u8; SALT_LENGTH];
    OsRng.fill_bytes(&mut salt);
    let key = derive_key(password, &salt);
    let encrypted = encrypt_data(&key, &json)?;

    let mut result = Vec::with_capacity(BACKUP_MAGIC.len() + SALT_LENGTH + encrypted.len());
    result.extend_from_slice(BACKUP_MAGIC);
    result.extend_from_slice(&salt);
    result.extend_from_slice(&encrypted);

    Ok(result)
}

/// Importe les données depuis un blob chiffré
pub fn import_backup(
    database: &Database,
    identity_key: &[u8; 32],
    password: &str,
    data: &[u8],
) -> AppResult<()> {
    if data.len() < BACKUP_MAGIC.len() + SALT_LENGTH {
        return Err(AppError::Validation(
            "fichier de sauvegarde invalide".to_string(),
        ));
    }

    if &data[..BACKUP_MAGIC.len()] != BACKUP_MAGIC {
        return Err(AppError::Validation(
            "format de sauvegarde non reconnu".to_string(),
        ));
    }

    let salt_start = BACKUP_MAGIC.len();
    let salt_end = salt_start + SALT_LENGTH;
    let salt: [u8; SALT_LENGTH] = data[salt_start..salt_end]
        .try_into()
        .map_err(|_| AppError::Validation("fichier de sauvegarde corrompu".to_string()))?;

    let encrypted = &data[salt_end..];
    let key = derive_key(password, &salt);
    let decrypted = decrypt_data(&key, encrypted)?;

    let backup: BackupData = serde_json::from_slice(&decrypted)
        .map_err(|e| AppError::Validation(format!("données de sauvegarde invalides: {e}")))?;

    if backup.manifest.version != BACKUP_VERSION {
        return Err(AppError::Validation(format!(
            "version de sauvegarde non supportée: {} (attendue: {})",
            backup.manifest.version, BACKUP_VERSION
        )));
    }

    let mut connection = database.lock()?;
    let transaction = connection.transaction()?;

    if let Some(identity) = &backup.identity {
        let private_key_plaintext = backup
            .identity_private_key
            .as_deref()
            .unwrap_or(&identity.private_key);
        let private_key = security::encrypt_secret(identity_key, private_key_plaintext)?;
        transaction.execute("DELETE FROM user_identity", [])?;
        transaction.execute(
            "INSERT INTO user_identity (
                user_id, public_key, private_key_encrypted, qr_code_base64,
                created_at, is_verified, friend_since, recommended_friends, friends_count
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            [
                &identity.id,
                &identity.public_key,
                &private_key,
                &identity.qr_code_base64,
                &identity.created_at,
                &(identity.is_verified as i32).to_string(),
                &identity.friend_since.clone().unwrap_or_default(),
                &serde_json::to_string(&identity.recommended_friends).unwrap_or_default(),
                &identity.friends_count.to_string(),
            ],
        )?;
    }

    for (key, value) in [
        ("theme", backup.settings.theme.clone()),
        ("language", backup.settings.language.clone()),
        ("default_volume", backup.settings.default_volume.to_string()),
        (
            "resume_playback",
            backup.settings.resume_playback.to_string(),
        ),
        (
            "remember_position",
            backup.settings.remember_position.to_string(),
        ),
        ("subtitle_size", backup.settings.subtitle_size.to_string()),
        ("subtitle_color", backup.settings.subtitle_color.clone()),
        (
            "hardware_acceleration",
            backup.settings.hardware_acceleration.to_string(),
        ),
        (
            "hdr_tone_mapping",
            backup.settings.hdr_tone_mapping.to_string(),
        ),
        ("user_id", backup.settings.user_id.clone()),
        ("profile_name", backup.settings.profile_name.clone()),
        ("privacy_level", backup.settings.privacy_level.clone()),
        (
            "share_statistics",
            backup.settings.share_statistics.to_string(),
        ),
        (
            "share_playlists",
            backup.settings.share_playlists.to_string(),
        ),
        ("cloud_storage", backup.settings.cloud_storage.clone()),
        (
            "equalizer_enabled",
            backup.settings.equalizer_enabled.to_string(),
        ),
        ("equalizer_preset", backup.settings.equalizer_preset.clone()),
        (
            "equalizer_bands",
            backup
                .settings
                .equalizer_bands
                .iter()
                .map(|g| g.to_string())
                .collect::<Vec<_>>()
                .join(","),
        ),
        (
            "recommendations_enabled",
            backup.settings.recommendations_enabled.to_string(),
        ),
        (
            "recommendations_type",
            backup.settings.recommendations_type.clone(),
        ),
        (
            "ai_menu_expanded",
            backup.settings.ai_menu_expanded.to_string(),
        ),
    ] {
        transaction.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP",
            [key, &value],
        )?;
    }

    for root in &backup.library_roots {
        transaction.execute(
            "INSERT INTO library_roots (id, path, added_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(path) DO UPDATE SET added_at = excluded.added_at",
            [&root.id.to_string(), &root.path, &root.added_at],
        )?;
    }

    for item in &backup.library_items {
        transaction.execute(
            "INSERT INTO library_items (path, root_id, title, kind, size_bytes, modified_at, indexed_at)
             VALUES (?1, ?2, ?3, ?4, ?5,
                 CASE WHEN ?6 IS NULL OR ?6 = '' THEN NULL ELSE datetime(?6, 'unixepoch') END,
                 ?7)
             ON CONFLICT(path) DO UPDATE SET
                 root_id = excluded.root_id,
                 title = excluded.title,
                 kind = excluded.kind,
                 size_bytes = excluded.size_bytes,
                 modified_at = excluded.modified_at,
                 indexed_at = CURRENT_TIMESTAMP",
            [
                &item.path,
                &item.root_id.map(|v| v.to_string()).unwrap_or_default(),
                &item.title,
                &item.kind,
                &item.size_bytes.to_string(),
                &item.modified_at.clone().unwrap_or_default(),
                &item.indexed_at,
            ],
        )?;
    }

    for playlist in &backup.playlists {
        transaction.execute(
            "INSERT INTO playlists (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, updated_at = excluded.updated_at",
            [
                &playlist.id.to_string(),
                &playlist.name,
                &playlist.created_at,
                &playlist.updated_at,
            ],
        )?;
    }

    for item in &backup.playlist_items {
        transaction.execute(
            "INSERT INTO playlist_items (id, playlist_id, path, title, kind, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                 playlist_id = excluded.playlist_id,
                 path = excluded.path,
                 title = excluded.title,
                 kind = excluded.kind,
                 position = excluded.position",
            [
                &item.id.to_string(),
                &item.playlist_id.to_string(),
                &item.path,
                &item.title,
                &item.kind,
                &item.position.to_string(),
            ],
        )?;
    }

    for entry in &backup.history {
        transaction.execute(
            "INSERT INTO history (id, path, title, kind, position_ms, duration_ms, played_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(path) DO UPDATE SET
                 title = excluded.title,
                 kind = excluded.kind,
                 position_ms = excluded.position_ms,
                 duration_ms = excluded.duration_ms,
                 played_at = excluded.played_at",
            [
                &entry.id.to_string(),
                &entry.path,
                &entry.title,
                &entry.kind,
                &entry.position_ms.to_string(),
                &entry.duration_ms.to_string(),
                &entry.played_at,
            ],
        )?;
    }

    for fav in &backup.favorites {
        transaction.execute(
            "INSERT INTO favorites (path, title, kind, added_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(path) DO UPDATE SET title = excluded.title, kind = excluded.kind",
            [&fav.path, &fav.title, &fav.kind, &fav.added_at],
        )?;
    }

    for source in &backup.stream_sources {
        if let crate::streaming::StreamSource::Remote {
            id,
            name,
            url,
            kind,
            created_at,
        } = source
        {
            transaction.execute(
                "INSERT INTO stream_sources (id, name, url, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET name = excluded.name, url = excluded.url, kind = excluded.kind",
                [&id.to_string(), name, url, kind, created_at],
            )?;
        }
    }

    for page in &backup.user_pages {
        let links = serde_json::to_string(&page.links)?;
        transaction.execute(
            "INSERT INTO user_pages (
                id, user_id, title, html_content, bio, avatar_url, support_url, links,
                show_favorites, show_playlists, show_following, visibility,
                created_at, visit_count, is_public
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             ON CONFLICT(id) DO UPDATE SET
                 title = excluded.title,
                 html_content = excluded.html_content,
                 bio = excluded.bio,
                 avatar_url = excluded.avatar_url,
                 support_url = excluded.support_url,
                 links = excluded.links,
                 show_favorites = excluded.show_favorites,
                 show_playlists = excluded.show_playlists,
                 show_following = excluded.show_following,
                 visibility = excluded.visibility,
                 is_public = excluded.is_public",
            [
                &page.id,
                &page.user_id,
                &page.title,
                &page.html_content,
                &page.bio,
                &page.avatar_url,
                &page.support_url,
                &links,
                &page.show_favorites.to_string(),
                &page.show_playlists.to_string(),
                &page.show_following.to_string(),
                &page.visibility,
                &page.created_at,
                &page.visit_count.to_string(),
                &page.is_public.to_string(),
            ],
        )?;
    }

    for follow in &backup.following {
        transaction.execute(
            "INSERT INTO following (user_id, display_name, public_key, followed_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(user_id) DO UPDATE SET
                 display_name = excluded.display_name,
                 public_key = excluded.public_key,
                 followed_at = excluded.followed_at",
            [&follow.user_id, &follow.display_name, &follow.public_key, &follow.followed_at],
        )?;
    }

    for page in &backup.remote_pages {
        let payload = serde_json::to_string(&page.page)?;
        transaction.execute(
            "INSERT INTO remote_pages (owner_id, page_id, owner_name, title, payload, source_uri, received_at, last_seen_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(owner_id, page_id) DO UPDATE SET
                 owner_name = excluded.owner_name,
                 title = excluded.title,
                 payload = excluded.payload,
                 source_uri = excluded.source_uri,
                 last_seen_at = excluded.last_seen_at",
            [
                &page.page.owner_id,
                &page.page.page_id,
                &page.page.owner_name,
                &page.page.title,
                &payload,
                &page.source_uri,
                &page.received_at,
                &page.last_seen_at,
            ],
        )?;
    }

    for like in &backup.page_likes {
        transaction.execute(
            "INSERT INTO page_likes (page_id, user_id, created_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(page_id, user_id) DO NOTHING",
            [&like.page_id, &like.user_id, &like.created_at],
        )?;
    }

    for comment in &backup.page_comments {
        transaction.execute(
            "INSERT INTO page_comments (id, page_id, user_id, author_name, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                 page_id = excluded.page_id,
                 user_id = excluded.user_id,
                 author_name = excluded.author_name,
                 content = excluded.content,
                 created_at = excluded.created_at",
            [
                &comment.id,
                &comment.page_id,
                &comment.user_id,
                &comment.author_name,
                &comment.content,
                &comment.created_at,
            ],
        )?;
    }

    for bookmark in &backup.page_bookmarks {
        transaction.execute(
            "INSERT INTO page_bookmarks (page_id, user_id, title, saved_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(page_id, user_id) DO UPDATE SET
                 title = excluded.title,
                 saved_at = excluded.saved_at",
            [
                &bookmark.page_id,
                &bookmark.user_id,
                &bookmark.title,
                &bookmark.saved_at,
            ],
        )?;
    }

    for report in &backup.page_reports {
        transaction.execute(
            "INSERT INTO page_reports (id, page_id, reporter_id, reason, created_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(page_id, reporter_id) DO NOTHING",
            [&report.id, &report.page_id, &report.reporter_id, &report.reason, &report.created_at],
        )?;
    }

    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AppSettings;
    use tempfile::tempdir;

    #[test]
    fn test_derive_key_deterministic() {
        let salt = [42u8; SALT_LENGTH];
        let key1 = derive_key("test-password", &salt);
        let key2 = derive_key("test-password", &salt);
        assert_eq!(key1, key2);
    }

    #[test]
    fn test_derive_key_different_passwords() {
        let salt = [42u8; SALT_LENGTH];
        let key1 = derive_key("password1", &salt);
        let key2 = derive_key("password2", &salt);
        assert_ne!(key1, key2);
    }

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = [7u8; KEY_LENGTH];
        let plaintext = b"test data for encryption";
        let encrypted = encrypt_data(&key, plaintext).unwrap();
        let decrypted = decrypt_data(&key, &encrypted).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_decrypt_wrong_key_fails() {
        let key1 = [7u8; KEY_LENGTH];
        let key2 = [8u8; KEY_LENGTH];
        let plaintext = b"test data";
        let encrypted = encrypt_data(&key1, plaintext).unwrap();
        assert!(decrypt_data(&key2, &encrypted).is_err());
    }

    #[test]
    fn test_export_import_roundtrip() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.sqlite3");
        let key_path = dir.path().join("identity.key");

        let identity_key = security::load_or_create_key(&key_path).unwrap();
        let database = Database::open_with_identity_key(&db_path, Some(identity_key)).unwrap();

        let settings = AppSettings::default();
        database.settings_save(&settings).unwrap();
        let user_id = database.ensure_local_user_id().unwrap();

        let identity = crate::identity::IdentityManager::generate_identity(&user_id);
        database.identity_replace(&identity).unwrap();

        let password = "test-backup-password";
        let exported = export_backup(&database, &identity_key, password).unwrap();
        assert!(exported.len() > BACKUP_MAGIC.len() + SALT_LENGTH);
        assert_eq!(&exported[..BACKUP_MAGIC.len()], BACKUP_MAGIC);

        let dir2 = tempdir().unwrap();
        let db_path2 = dir2.path().join("test2.sqlite3");
        let key_path2 = dir2.path().join("identity.key");
        std::fs::copy(&key_path, &key_path2).unwrap();

        let identity_key2 = security::load_or_create_key(&key_path2).unwrap();
        let database2 = Database::open_with_identity_key(&db_path2, Some(identity_key2)).unwrap();

        import_backup(&database2, &identity_key2, password, &exported).unwrap();

        let settings2 = database2.settings_get_all().unwrap();
        assert_eq!(settings2.theme, settings.theme);
        assert_eq!(settings2.user_id, user_id);

        let identity2 = database2.identity_get().unwrap().unwrap();
        assert_eq!(identity2.id, identity.id);
        assert_eq!(identity2.public_key, identity.public_key);
        assert_eq!(identity2.private_key, identity.private_key);
    }
}
