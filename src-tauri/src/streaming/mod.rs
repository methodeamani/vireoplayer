use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamSource {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub kind: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamInfo {
    pub url: String,
    pub scheme: String,
    pub host: Option<String>,
}

const ALLOWED_SCHEMES: [&str; 4] = ["http", "https", "rtsp", "rtmp"];

pub fn validate_stream_url(value: &str) -> AppResult<StreamInfo> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::Validation("URL vide".to_string()));
    }

    let parsed = Url::parse(value)
        .map_err(|error| AppError::Validation(format!("URL invalide : {error}")))?;

    if !ALLOWED_SCHEMES.contains(&parsed.scheme()) {
        return Err(AppError::Validation(format!(
            "schéma non autorisé : {}. Schémas acceptés : http, https, rtsp, rtmp",
            parsed.scheme()
        )));
    }

    if parsed.host_str().is_none() {
        return Err(AppError::Validation(
            "l'URL doit contenir un hôte valide".to_string(),
        ));
    }

    Ok(StreamInfo {
        url: parsed.to_string(),
        scheme: parsed.scheme().to_string(),
        host: parsed.host_str().map(ToString::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_streams() {
        let info = validate_stream_url("https://example.org/live.m3u8").unwrap();
        assert_eq!(info.scheme, "https");
        assert_eq!(info.host.as_deref(), Some("example.org"));
    }
    #[test]
    fn rejects_script_schemes() {
        assert!(validate_stream_url("javascript:alert(1)").is_err())
    }

    #[test]
    fn accepts_ipv4_host() {
        let info = validate_stream_url("http://192.168.1.1/stream.m3u8").unwrap();
        assert_eq!(info.scheme, "http");
        assert_eq!(info.host, Some("192.168.1.1".to_string()))
    }

    #[test]
    fn accepts_localhost() {
        let info = validate_stream_url("http://localhost/stream.m3u8").unwrap();
        assert_eq!(info.host, Some("localhost".to_string()))
    }

    #[test]
    fn accepts_https_stream_with_port() {
        let info = validate_stream_url("https://example.org:8080/live.m3u8").unwrap();
        assert_eq!(info.scheme, "https");
        assert_eq!(info.host, Some("example.org".to_string()))
    }
}
