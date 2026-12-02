use crate::backup::{export_backup, import_backup};
use crate::db::{CloudProviderRow, Database};
use crate::error::{AppError, AppResult};
use crate::security;
use chrono::Utc;
use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CLOUD_CONFIG_ID: &str = "default";
const LATEST_BACKUP_FILE_NAME: &str = "vireoplayer-backup.latest.vireoplayer-backup";
const LATEST_S3_BACKUP_KEY: &str = "vireoplayer/vireoplayer-backup.latest.vireoplayer-backup";
const BACKUP_MANIFEST_NAME: &str = "vireoplayer-backups.json";
const S3_MANIFEST_KEY: &str = "vireoplayer/vireoplayer-backups.json";

fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("clé HMAC valide");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn backup_timestamp() -> String {
    Utc::now().format("%Y%m%dT%H%M%SZ").to_string()
}

fn versioned_backup_name(timestamp: &str) -> String {
    format!("vireoplayer-backup-{timestamp}.vireoplayer-backup")
}

fn versioned_s3_key(timestamp: &str) -> String {
    format!("vireoplayer/{}", versioned_backup_name(timestamp))
}

fn s3_key_for_name(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return LATEST_S3_BACKUP_KEY.to_string();
    }
    if name.contains('/') {
        name.to_string()
    } else {
        format!("vireoplayer/{name}")
    }
}

fn sibling_url(url: &str, name: &str) -> AppResult<String> {
    let mut parsed = reqwest::Url::parse(url)
        .map_err(|error| AppError::Validation(format!("URL WebDAV invalide : {error}")))?;
    let mut segments: Vec<String> = parsed
        .path_segments()
        .map(|segments| segments.map(str::to_string).collect())
        .unwrap_or_default();
    if segments.last().map(|last| last.is_empty()).unwrap_or(true) {
        segments.push(name.to_string());
    } else if let Some(last) = segments.last_mut() {
        *last = name.to_string();
    }
    parsed.set_path(&segments.join("/"));
    Ok(parsed.to_string())
}

fn parse_backup_manifest(bytes: &[u8]) -> Vec<CloudBackupInfo> {
    serde_json::from_slice(bytes).unwrap_or_default()
}

async fn webdav_request(
    method: Method,
    url: &str,
    username: &str,
    password: &str,
    body: Option<Vec<u8>>,
) -> AppResult<reqwest::Response> {
    let client = Client::new();
    let mut request = client.request(method, url);
    if !username.is_empty() {
        request = request.basic_auth(username, Some(password));
    } else {
        request = request.bearer_auth(password);
    }
    if let Some(bytes) = body {
        request = request.body(bytes);
    }
    request
        .send()
        .await
        .map_err(|error| AppError::Validation(format!("échec de connexion WebDAV : {error}")))
}

async fn webdav_put(url: &str, username: &str, password: &str, body: Vec<u8>) -> AppResult<()> {
    let response = webdav_request(Method::PUT, url, username, password, Some(body)).await?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "envoi WebDAV échoué (HTTP {})",
            response.status()
        )))
    }
}

/// Dérive la clé de signature AWS SigV4 (chaîne HMAC).
fn signing_key(secret: &str, date_stamp: &str, region: &str, service: &str) -> Vec<u8> {
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    hmac_sha256(&k_service, b"aws4_request")
}

/// Construit une requête S3 signée en SigV4 (adressage path-style).
fn s3_signed_request(
    endpoint: &str,
    bucket: &str,
    region: &str,
    access_key: &str,
    secret_key: &str,
    key: &str,
    method: Method,
    body: Option<&[u8]>,
) -> AppResult<reqwest::RequestBuilder> {
    let region = if region.trim().is_empty() {
        "us-east-1"
    } else {
        region
    };
    let base = endpoint.trim_end_matches('/');
    let raw_url = format!("{base}/{bucket}/{key}");
    let url = reqwest::Url::parse(&raw_url)
        .map_err(|e| AppError::Validation(format!("endpoint S3 invalide : {e}")))?;
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str().unwrap_or("")),
        None => url.host_str().unwrap_or("").to_string(),
    };
    let now = Utc::now();
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let payload = body.unwrap_or(&[]);
    let payload_hash = sha256_hex(payload);
    let canonical_uri = if url.path().is_empty() {
        "/".to_string()
    } else {
        url.path().to_string()
    };
    let canonical_headers =
        format!("host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n");
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let method_str = method.as_str();
    let canonical_request = format!(
        "{method_str}\n{canonical_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );
    let scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let key = signing_key(secret_key, &date_stamp, region, "s3");
    let signature = hex::encode(hmac_sha256(&key, string_to_sign.as_bytes()));
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    let mut builder = Client::new()
        .request(method, url)
        .header("x-amz-content-sha256", payload_hash)
        .header("x-amz-date", amz_date)
        .header("authorization", authorization);
    if let Some(bytes) = body {
        builder = builder.body(bytes.to_vec());
    }
    Ok(builder)
}

/// Destination de sauvegarde cloud. Les identifiants sont chiffrés au repos.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "provider")]
pub enum CloudDestination {
    #[serde(rename = "webdav")]
    WebDav {
        url: String,
        username: String,
        password: String,
    },
    S3 {
        endpoint: String,
        bucket: String,
        region: String,
        access_key: String,
        secret_key: String,
    },
    Local {
        path: String,
    },
}

impl CloudDestination {
    pub fn provider_name(&self) -> &'static str {
        match self {
            CloudDestination::WebDav { .. } => "webdav",
            CloudDestination::S3 { .. } => "s3",
            CloudDestination::Local { .. } => "local",
        }
    }

    pub fn endpoint(&self) -> &str {
        match self {
            CloudDestination::WebDav { url, .. } => url,
            CloudDestination::S3 { endpoint, .. } => endpoint,
            CloudDestination::Local { path } => path,
        }
    }

    pub fn bucket(&self) -> &str {
        match self {
            CloudDestination::WebDav { .. } => "",
            CloudDestination::S3 { bucket, .. } => bucket,
            CloudDestination::Local { .. } => "",
        }
    }

    pub fn path(&self) -> &str {
        match self {
            CloudDestination::WebDav { .. } => "",
            CloudDestination::S3 { .. } => "",
            CloudDestination::Local { path } => path,
        }
    }

    pub fn region(&self) -> &str {
        match self {
            CloudDestination::WebDav { .. } => "",
            CloudDestination::S3 { region, .. } => region,
            CloudDestination::Local { .. } => "",
        }
    }
}

/// Information sur une sauvegarde disponible à distance.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudBackupInfo {
    pub name: String,
    pub size: u64,
    pub updated_at: String,
}

/// Construit la ligne DB (identifiants chiffrés) à partir d'une destination.
pub fn build_row(
    destination: &CloudDestination,
    identity_key: &[u8; 32],
) -> AppResult<CloudProviderRow> {
    let id = CLOUD_CONFIG_ID.to_string();
    let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let credentials = serde_json::to_string(destination)?;
    let credentials_encrypted = security::encrypt_secret(identity_key, &credentials)?;
    Ok(CloudProviderRow {
        id,
        provider: destination.provider_name().to_string(),
        endpoint: destination.endpoint().to_string(),
        bucket: destination.bucket().to_string(),
        path: destination.path().to_string(),
        region: destination.region().to_string(),
        credentials_encrypted,
        created_at: now.clone(),
        updated_at: now,
    })
}

/// Reconstitue une destination depuis la ligne DB (déchiffre les identifiants).
pub fn destination_from_row(
    row: &CloudProviderRow,
    identity_key: &[u8; 32],
) -> AppResult<CloudDestination> {
    let credentials = security::decrypt_secret(identity_key, &row.credentials_encrypted)?;
    serde_json::from_str(&credentials).map_err(|e| AppError::Validation(e.to_string()))
}

/// Récupère la destination cloud configurée, si présente.
pub fn cloud_get_destination(
    database: &Database,
    identity_key: &[u8; 32],
) -> AppResult<Option<CloudDestination>> {
    match database.cloud_providers_get(CLOUD_CONFIG_ID)? {
        Some(row) => Ok(Some(destination_from_row(&row, identity_key)?)),
        None => Ok(None),
    }
}

/// Enregistre (ou remplace) la destination cloud configurée.
pub fn cloud_set_destination(
    database: &Database,
    identity_key: &[u8; 32],
    destination: &CloudDestination,
) -> AppResult<()> {
    let mut row = build_row(destination, identity_key)?;
    let existing = database.cloud_providers_get(CLOUD_CONFIG_ID)?;
    row.created_at = existing
        .map(|e| e.created_at)
        .unwrap_or_else(|| Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
    row.updated_at = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    database.cloud_providers_upsert(&row)?;
    Ok(())
}

/// Supprime la configuration cloud.
pub fn cloud_clear_destination(database: &Database) -> AppResult<()> {
    database.cloud_providers_delete(CLOUD_CONFIG_ID)
}

/// Nom du fichier de sauvegarde utilisé sur la destination.
fn backup_file_path(destination: &CloudDestination) -> AppResult<PathBuf> {
    match destination {
        CloudDestination::Local { path } => {
            let mut p = PathBuf::from(path);
            std::fs::create_dir_all(path).map_err(|e| AppError::Io(e.into()))?;
            p.push(LATEST_BACKUP_FILE_NAME);
            Ok(p)
        }
        _ => Err(AppError::Validation("fichier local attendu".to_string())),
    }
}

/// Exporte puis envoie la sauvegarde chiffrée vers la destination configurée.
pub async fn upload_backup_cloud(
    database: &Database,
    identity_key: &[u8; 32],
    password: &str,
) -> AppResult<()> {
    let destination = cloud_get_destination(database, identity_key)?
        .ok_or_else(|| AppError::NotFound("aucune destination cloud configurée".to_string()))?;
    let blob = export_backup(database, identity_key, password)?;
    let timestamp = backup_timestamp();
    let updated_at = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let versioned_name = versioned_backup_name(&timestamp);
    let versioned_key = versioned_s3_key(&timestamp);
    let manifest = serde_json::to_vec(&vec![
        CloudBackupInfo {
            name: versioned_name.clone(),
            size: blob.len() as u64,
            updated_at: updated_at.clone(),
        },
        CloudBackupInfo {
            name: LATEST_BACKUP_FILE_NAME.to_string(),
            size: blob.len() as u64,
            updated_at: updated_at.clone(),
        },
    ])?;

    match destination {
        CloudDestination::WebDav {
            url,
            username,
            password: webdav_password,
        } => {
            let versioned_url = sibling_url(&url, &versioned_name)?;
            let manifest_url = sibling_url(&url, BACKUP_MANIFEST_NAME)?;
            webdav_put(&url, &username, &webdav_password, blob.clone()).await?;
            webdav_put(&versioned_url, &username, &webdav_password, blob).await?;
            webdav_put(&manifest_url, &username, &webdav_password, manifest).await?;
        }
        CloudDestination::Local { path } => {
            let directory = Path::new(&path);
            std::fs::create_dir_all(directory).map_err(|error| AppError::Io(error.into()))?;
            std::fs::write(directory.join(LATEST_BACKUP_FILE_NAME), &blob)
                .map_err(|error| AppError::Io(error.into()))?;
            std::fs::write(directory.join(&versioned_name), &blob)
                .map_err(|error| AppError::Io(error.into()))?;
            std::fs::write(directory.join(BACKUP_MANIFEST_NAME), manifest)
                .map_err(|error| AppError::Io(error.into()))?;
        }
        CloudDestination::S3 {
            endpoint,
            bucket,
            region,
            access_key,
            secret_key,
        } => {
            for (key, body) in [
                (LATEST_S3_BACKUP_KEY.to_string(), blob.clone()),
                (versioned_key, blob),
                (S3_MANIFEST_KEY.to_string(), manifest),
            ] {
                let request = s3_signed_request(
                    &endpoint,
                    &bucket,
                    &region,
                    &access_key,
                    &secret_key,
                    &key,
                    Method::PUT,
                    Some(&body),
                )?;
                let response = request.send().await.map_err(|error| {
                    AppError::Validation(format!("échec de connexion S3 : {error}"))
                })?;
                if !response.status().is_success() {
                    return Err(AppError::Validation(format!(
                        "envoi S3 échoué (HTTP {})",
                        response.status()
                    )));
                }
            }
        }
    }
    Ok(())
}

/// Télécharge la sauvegarde chiffrée depuis la destination et l'importe.
pub async fn download_backup_cloud(
    database: &Database,
    identity_key: &[u8; 32],
    password: &str,
    name: Option<&str>,
) -> AppResult<()> {
    let destination = cloud_get_destination(database, identity_key)?
        .ok_or_else(|| AppError::NotFound("aucune destination cloud configurée".to_string()))?;
    let blob = match destination {
        CloudDestination::WebDav {
            url,
            username,
            password: webdav_password,
        } => {
            let target = match name {
                Some(name) if !name.trim().is_empty() => sibling_url(&url, name.trim())?,
                _ => url,
            };
            let response =
                webdav_request(Method::GET, &target, &username, &webdav_password, None).await?;
            if !response.status().is_success() {
                return Err(AppError::NotFound(format!(
                    "sauvegarde introuvable (HTTP {})",
                    response.status()
                )));
            }
            response
                .bytes()
                .await
                .map_err(|error| AppError::Io(std::io::Error::other(error)))?
                .to_vec()
        }
        CloudDestination::Local { path } => {
            let file_name = name
                .map(|name| Path::new(name).file_name().and_then(|value| value.to_str()))
                .flatten()
                .filter(|name| !name.is_empty())
                .unwrap_or(LATEST_BACKUP_FILE_NAME);
            let file_path = Path::new(&path).join(file_name);
            if !file_path.exists() {
                return Err(AppError::NotFound(
                    "aucune sauvegarde locale trouvée".to_string(),
                ));
            }
            std::fs::read(&file_path).map_err(|error| AppError::Io(error.into()))?
        }
        CloudDestination::S3 {
            endpoint,
            bucket,
            region,
            access_key,
            secret_key,
        } => {
            let key = s3_key_for_name(name.unwrap_or(LATEST_S3_BACKUP_KEY));
            let request = s3_signed_request(
                &endpoint,
                &bucket,
                &region,
                &access_key,
                &secret_key,
                &key,
                Method::GET,
                None,
            )?;
            let response = request.send().await.map_err(|error| {
                AppError::Validation(format!("échec de connexion S3 : {error}"))
            })?;
            if !response.status().is_success() {
                return Err(AppError::NotFound(format!(
                    "sauvegarde S3 introuvable (HTTP {})",
                    response.status()
                )));
            }
            response
                .bytes()
                .await
                .map_err(|error| AppError::Io(std::io::Error::other(error)))?
                .to_vec()
        }
    };
    import_backup(database, identity_key, password, &blob)
}

/// Liste les sauvegardes disponibles sur la destination.
pub async fn list_backups_cloud(
    database: &Database,
    identity_key: &[u8; 32],
) -> AppResult<Vec<CloudBackupInfo>> {
    let destination = cloud_get_destination(database, identity_key)?
        .ok_or_else(|| AppError::NotFound("aucune destination cloud configurée".to_string()))?;
    match destination {
        CloudDestination::Local { path } => {
            let dir = Path::new(&path);
            if !dir.exists() {
                return Ok(vec![]);
            }
            let mut entries: Vec<CloudBackupInfo> = vec![];
            for entry in std::fs::read_dir(dir).map_err(|e| AppError::Io(e.into()))? {
                let entry = entry.map_err(|e| AppError::Io(e.into()))?;
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("vireoplayer-backup") {
                    continue;
                }
                let metadata = entry.metadata().map_err(|e| AppError::Io(e.into()))?;
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("sauvegarde")
                    .to_string();
                let size = metadata.len();
                let updated_at = metadata
                    .modified()
                    .ok()
                    .map(|t| {
                        let dt: chrono::DateTime<Utc> = t.into();
                        dt.format("%Y-%m-%d %H:%M:%S").to_string()
                    })
                    .unwrap_or_else(|| Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
                entries.push(CloudBackupInfo {
                    name,
                    size,
                    updated_at,
                });
            }
            entries.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
            Ok(entries)
        }
        CloudDestination::WebDav {
            url,
            username,
            password: webdav_password,
        } => {
            let manifest_url = sibling_url(&url, BACKUP_MANIFEST_NAME)?;
            if let Ok(response) = webdav_request(
                Method::GET,
                &manifest_url,
                &username,
                &webdav_password,
                None,
            )
            .await
            {
                if response.status().is_success() {
                    if let Ok(bytes) = response.bytes().await {
                        let entries = parse_backup_manifest(&bytes);
                        if !entries.is_empty() {
                            return Ok(entries);
                        }
                    }
                }
            }

            let response =
                webdav_request(Method::HEAD, &url, &username, &webdav_password, None).await?;
            if !response.status().is_success() {
                return Ok(vec![]);
            }
            let name = url
                .rsplit('/')
                .next()
                .unwrap_or(LATEST_BACKUP_FILE_NAME)
                .to_string();
            let size = response
                .headers()
                .get("content-length")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let updated_at = response
                .headers()
                .get("last-modified")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            Ok(vec![CloudBackupInfo {
                name,
                size,
                updated_at: if updated_at.is_empty() {
                    Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
                } else {
                    updated_at
                },
            }])
        }
        CloudDestination::S3 {
            endpoint,
            bucket,
            region,
            access_key,
            secret_key,
        } => {
            let manifest_request = s3_signed_request(
                &endpoint,
                &bucket,
                &region,
                &access_key,
                &secret_key,
                S3_MANIFEST_KEY,
                Method::GET,
                None,
            )?;
            if let Ok(response) = manifest_request.send().await {
                if response.status().is_success() {
                    if let Ok(bytes) = response.bytes().await {
                        let entries = parse_backup_manifest(&bytes);
                        if !entries.is_empty() {
                            return Ok(entries);
                        }
                    }
                }
            }

            let request = s3_signed_request(
                &endpoint,
                &bucket,
                &region,
                &access_key,
                &secret_key,
                LATEST_S3_BACKUP_KEY,
                Method::HEAD,
                None,
            )?;
            let response = request.send().await.map_err(|error| {
                AppError::Validation(format!("échec de connexion S3 : {error}"))
            })?;
            if response.status().as_u16() == 404 {
                return Ok(vec![]);
            }
            if !response.status().is_success() {
                return Err(AppError::Validation(format!(
                    "destination S3 inaccessible (HTTP {})",
                    response.status()
                )));
            }
            let size = response
                .headers()
                .get("content-length")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let updated_at = response
                .headers()
                .get("last-modified")
                .and_then(|value| value.to_str().ok())
                .unwrap_or("")
                .to_string();
            Ok(vec![CloudBackupInfo {
                name: LATEST_S3_BACKUP_KEY.to_string(),
                size,
                updated_at: if updated_at.is_empty() {
                    Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
                } else {
                    updated_at
                },
            }])
        }
    }
}

/// Teste l'accessibilité et l'authentification de la destination.
pub async fn test_destination(destination: &CloudDestination) -> AppResult<()> {
    match destination {
        CloudDestination::WebDav {
            url,
            username,
            password,
        } => {
            let client = Client::new();
            let mut request = client.head(url);
            if !username.is_empty() {
                request = request.basic_auth(username, Some(password));
            } else {
                request = request.bearer_auth(password);
            }
            let response = request
                .send()
                .await
                .map_err(|e| AppError::Validation(format!("échec de connexion WebDAV : {e}")))?;
            let status = response.status().as_u16();
            if response.status().is_success() || status == 404 {
                Ok(())
            } else if status == 401 || status == 403 {
                Err(AppError::Validation(
                    "identifiants WebDAV refusés".to_string(),
                ))
            } else {
                Err(AppError::Validation(format!(
                    "destination WebDAV inaccessible (HTTP {})",
                    response.status()
                )))
            }
        }
        CloudDestination::Local { path } => {
            let p = Path::new(path);
            if p.exists() && p.is_dir() {
                Ok(())
            } else {
                Err(AppError::NotFound("dossier local introuvable".to_string()))
            }
        }
        CloudDestination::S3 {
            endpoint,
            bucket,
            region,
            access_key,
            secret_key,
        } => {
            let request = s3_signed_request(
                endpoint,
                bucket,
                region,
                access_key,
                secret_key,
                LATEST_S3_BACKUP_KEY,
                Method::HEAD,
                None,
            )?;
            let response = request
                .send()
                .await
                .map_err(|e| AppError::Validation(format!("échec de connexion S3 : {e}")))?;
            let status = response.status().as_u16();
            if status == 401 || status == 403 {
                Err(AppError::Validation("identifiants S3 refusés".to_string()))
            } else if response.status().is_success() || status == 404 {
                Ok(())
            } else {
                Err(AppError::Validation(format!(
                    "destination S3 inaccessible (HTTP {})",
                    response.status()
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_serialization_roundtrip() {
        let webdav = CloudDestination::WebDav {
            url: "https://example.com/dav/backup.vireoplayer-backup".to_string(),
            username: "alice".to_string(),
            password: "secret".to_string(),
        };
        let json = serde_json::to_string(&webdav).unwrap();
        assert!(json.contains("\"provider\":\"webdav\""));
        assert!(json.contains("\"url\":\"https://example.com/dav/backup.vireoplayer-backup\""));
        let parsed: CloudDestination = serde_json::from_str(&json).unwrap();
        assert_eq!(webdav.provider_name(), parsed.provider_name());
        assert_eq!(webdav.endpoint(), parsed.endpoint());

        let local = CloudDestination::Local {
            path: "/tmp/vireoplayer-backups".to_string(),
        };
        let json = serde_json::to_string(&local).unwrap();
        assert!(json.contains("\"provider\":\"local\""));
        let parsed: CloudDestination = serde_json::from_str(&json).unwrap();
        assert_eq!(local.path(), parsed.path());
    }

    #[test]
    fn s3_signing_key_matches_aws_example() {
        // Exemple officiel AWS : dérivation de la clé de signature.
        let key = signing_key(
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            "20120215",
            "us-east-1",
            "iam",
        );
        assert_eq!(
            hex::encode(key),
            "f4780e2d9f65fa895f9c67b32ce1baf0b0d8a43505a000a1a9e090d414db404d"
        );
    }

    #[test]
    fn backup_names_are_versioned() {
        let versioned = versioned_backup_name("20261127T120000Z");
        assert_eq!(
            versioned,
            "vireoplayer-backup-20261127T120000Z.vireoplayer-backup"
        );
        assert_eq!(
            versioned_s3_key("20261127T120000Z"),
            "vireoplayer/vireoplayer-backup-20261127T120000Z.vireoplayer-backup"
        );
        assert_eq!(s3_key_for_name(""), LATEST_S3_BACKUP_KEY);
        assert_eq!(
            s3_key_for_name("vireoplayer-backup-20261127T120000Z.vireoplayer-backup"),
            "vireoplayer/vireoplayer-backup-20261127T120000Z.vireoplayer-backup"
        );
    }

    #[test]
    fn sibling_url_replaces_last_segment() {
        let url = sibling_url(
            "https://example.com/dav/vireoplayer-backup.latest.vireoplayer-backup",
            BACKUP_MANIFEST_NAME,
        )
        .unwrap();
        assert_eq!(url, "https://example.com/dav/vireoplayer-backups.json");
    }

    #[test]
    fn sha256_empty_matches_known_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn s3_signed_request_builds_path_style_url() {
        let request = s3_signed_request(
            "https://s3.example.com",
            "my-bucket",
            "eu-west-1",
            "AKID",
            "secret",
            LATEST_S3_BACKUP_KEY,
            Method::PUT,
            Some(b"hello"),
        )
        .expect("requête signée");
        let built = request.build().expect("requête construite");
        assert_eq!(
            built.url().as_str(),
            "https://s3.example.com/my-bucket/vireoplayer/vireoplayer-backup.latest.vireoplayer-backup"
        );
        assert!(built
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .starts_with("AWS4-HMAC-SHA256 Credential=AKID/"));
    }
}
