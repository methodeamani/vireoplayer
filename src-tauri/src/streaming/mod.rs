//! Streaming module for video platform metadata extraction.

use std::process::Command;

/// Enum representing supported video platforms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoPlatform {
    Youtube,
    Vimeo,
    Dailymotion,
    Twitter,
    Facebook,
    TikTok,
    Twitch,
    Unknown,
}

/// Struct holding generic video metadata.
#[derive(Debug, Clone)]
pub struct VideoMetadata {
    pub platform: VideoPlatform,
    pub url: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub duration: Option<u64>, // in seconds
    pub view_count: Option<u64>,
    pub author: Option<String>,
}

/// Enum for URL analysis result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlAnalysis {
    Youtube(String), // contains video id
    Vimeo(String),   // contains video id
    Dailymotion(String),
    Twitter,
    Facebook,
    TikTok,
    Twitch,
    Unknown,
}

/// Analyze a URL to determine the platform and extract the video ID if possible.
pub fn analyze_url(url: &str) -> UrlAnalysis {
    let lower = url.to_lowercase();
    if lower.contains("youtube.com") || lower.contains("youtu.be") {
        UrlAnalysis::Youtube(url.to_string())
    } else if lower.contains("vimeo.com") {
        UrlAnalysis::Vimeo(url.to_string())
    } else if lower.contains("dailymotion.com") {
        UrlAnalysis::Dailymotion(url.to_string())
    } else if lower.contains("twitter.com") || lower.contains("x.com") {
        UrlAnalysis::Twitter
    } else if lower.contains("facebook.com") || lower.contains("fb.watch") {
        UrlAnalysis::Facebook
    } else if lower.contains("tiktok.com") {
        UrlAnalysis::TikTok
    } else if lower.contains("twitch.tv") {
        UrlAnalysis::Twitch
    } else {
        UrlAnalysis::Unknown
    }
}

/// Extract the YouTube video ID from a URL.
pub fn extract_youtube_id(url: &str) -> Option<String> {
    let valid = |id: &str| {
        id.len() == 11
            && id
                .chars()
                .all(|value| value.is_ascii_alphanumeric() || value == '_' || value == '-')
    };

    let lower = url.to_ascii_lowercase();
    if let Some(index) = lower.find("youtu.be/") {
        let rest = &url[index + "youtu.be/".len()..];
        let id = rest.split(['?', '#', '/']).next().unwrap_or("");
        if valid(id) {
            return Some(id.to_string());
        }
    }

    if let Some((_, query)) = url.split_once('?') {
        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                if key.eq_ignore_ascii_case("v") && valid(value) {
                    return Some(value.to_string());
                }
            }
        }
    }

    for prefix in ["/embed/", "/shorts/", "/live/", "/v/"] {
        if let Some(index) = lower.find(prefix) {
            let rest = &url[index + prefix.len()..];
            let id = rest.split(['?', '#', '/']).next().unwrap_or("");
            if valid(id) {
                return Some(id.to_string());
            }
        }
    }

    None
}

/// Metadata for a YouTube video.
#[derive(Debug, Clone)]
pub struct YoutubeMetadata {
    pub video_id: String,
    pub title: Option<String>,
    pub uploader: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
}

/// Base YouTube metadata with just the video ID.
pub fn base_youtube_metadata(video_id: &str) -> YoutubeMetadata {
    YoutubeMetadata {
        video_id: video_id.to_string(),
        title: None,
        uploader: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    }
}

/// Extract metadata for a YouTube video.
pub fn extract_youtube_metadata(url: &str) -> Result<YoutubeMetadata, String> {
    let video_id =
        extract_youtube_id(url).ok_or_else(|| "Could not extract YouTube ID".to_string())?;
    Ok(YoutubeMetadata {
        video_id,
        title: None,
        uploader: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    })
}

/// Metadata for a Vimeo video.
#[derive(Debug, Clone)]
pub struct VimeoMetadata {
    pub video_id: String,
    pub title: Option<String>,
    pub uploader: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
}

/// Extract metadata for a Vimeo video.
pub fn extract_vimeo_metadata(url: &str) -> Result<VimeoMetadata, String> {
    let video_id = url.split('/').last().unwrap_or("").to_string();
    Ok(VimeoMetadata {
        video_id,
        title: None,
        uploader: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    })
}

/// Metadata for a Dailymotion video.
#[derive(Debug, Clone)]
pub struct DailymotionMetadata {
    pub video_id: String,
    pub title: Option<String>,
    pub uploader: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
}

/// Extract metadata for a Dailymotion video.
pub fn extract_dailymotion_metadata(url: &str) -> Result<DailymotionMetadata, String> {
    let video_id = url.split('/').last().unwrap_or("").to_string();
    Ok(DailymotionMetadata {
        video_id,
        title: None,
        uploader: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    })
}

/// Metadata for a Twitter/X video.
#[derive(Debug, Clone)]
pub struct TwitterMetadata {
    pub text: Option<String>,
    pub author: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub media_url: Option<String>,
}

/// Extract metadata for a Twitter/X video.
pub fn extract_twitter_metadata(_url: &str) -> Result<TwitterMetadata, String> {
    // Stub implementation
    Ok(TwitterMetadata {
        text: None,
        author: None,
        duration: None,
        view_count: None,
        media_url: None,
    })
}

/// Metadata for a Facebook video.
#[derive(Debug, Clone)]
pub struct FacebookMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
}

/// Extract metadata for a Facebook video.
pub fn extract_facebook_metadata(_url: &str) -> Result<FacebookMetadata, String> {
    // Stub implementation
    Ok(FacebookMetadata {
        title: None,
        description: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    })
}

/// Metadata for a TikTok video.
#[derive(Debug, Clone)]
pub struct TikTokMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub author: Option<String>,
    pub thumbnail: Option<String>,
}

/// Extract metadata for a TikTok video.
pub fn extract_tiktok_metadata(_url: &str) -> Result<TikTokMetadata, String> {
    // Stub implementation
    Ok(TikTokMetadata {
        title: None,
        description: None,
        duration: None,
        view_count: None,
        author: None,
        thumbnail: None,
    })
}

/// Metadata for a Twitch video.
#[derive(Debug, Clone)]
pub struct TwitchMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
}

/// Extract metadata for a Twitch video.
pub fn extract_twitch_metadata(_url: &str) -> Result<TwitchMetadata, String> {
    // Stub implementation
    Ok(TwitchMetadata {
        title: None,
        description: None,
        duration: None,
        view_count: None,
        thumbnail: None,
    })
}

/// Get video metadata for a given URL by detecting platform and extracting metadata.
pub fn get_video_metadata(url: &str) -> Result<VideoMetadata, String> {
    let platform = analyze_url(url);
    let platform_type = match &platform {
        UrlAnalysis::Youtube(_) => VideoPlatform::Youtube,
        UrlAnalysis::Vimeo(_) => VideoPlatform::Vimeo,
        UrlAnalysis::Dailymotion(_) => VideoPlatform::Dailymotion,
        UrlAnalysis::Twitter => VideoPlatform::Twitter,
        UrlAnalysis::Facebook => VideoPlatform::Facebook,
        UrlAnalysis::TikTok => VideoPlatform::TikTok,
        UrlAnalysis::Twitch => VideoPlatform::Twitch,
        UrlAnalysis::Unknown => VideoPlatform::Unknown,
    };
    let (title, description, duration, view_count, author) = match platform {
        UrlAnalysis::Youtube(url) => {
            let meta = extract_youtube_metadata(&url)?;
            (meta.title, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Vimeo(url) => {
            let meta = extract_vimeo_metadata(&url)?;
            (None, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Dailymotion(url) => {
            let meta = extract_dailymotion_metadata(&url)?;
            (None, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Twitter => {
            let meta = extract_twitter_metadata(&url)?;
            (None, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Facebook => {
            let meta = extract_facebook_metadata(&url)?;
            (meta.title, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::TikTok => {
            let meta = extract_tiktok_metadata(&url)?;
            (meta.title, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Twitch => {
            let meta = extract_twitch_metadata(&url)?;
            (meta.title, None, meta.duration, meta.view_count, None)
        }
        UrlAnalysis::Unknown => return Err("Unsupported video platform".to_string()),
    };

    Ok(VideoMetadata {
        platform: platform_type,
        url: url.to_string(),
        title,
        description,
        duration,
        view_count,
        author,
    })
}

/// Check if `yt-dlp` is available on the system.
pub fn is_ytdlp_available() -> bool {
    Command::new("yt-dlp")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Validate a stream URL and return the normalized stream information.
pub fn validate_stream_url(url: &str) -> Result<StreamInfo, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("L'URL du flux est vide".to_string());
    }

    let (scheme, rest) = url.split_once("://").ok_or_else(|| {
        "L'URL doit contenir un protocole (http, https, rtsp, rtmp ou rtmps)".to_string()
    })?;
    let scheme = scheme.to_ascii_lowercase();
    if !matches!(
        scheme.as_str(),
        "http" | "https" | "rtsp" | "rtmp" | "rtmps"
    ) {
        return Err(format!("Protocole non pris en charge : {scheme}"));
    }
    if rest.is_empty() || rest.contains(char::is_whitespace) {
        return Err("L'URL du flux est invalide".to_string());
    }

    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority
        .rsplit('@')
        .next()
        .unwrap_or(authority)
        .split(':')
        .next()
        .unwrap_or(authority)
        .trim()
        .to_ascii_lowercase();
    if host.is_empty() {
        return Err("Le nom d'hôte du flux est vide".to_string());
    }

    Ok(StreamInfo {
        url: url.to_string(),
        scheme,
        host: Some(host),
    })
}

/// Information about a validated stream URL.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamInfo {
    pub url: String,
    pub scheme: String,
    pub host: Option<String>,
}

/// Source of a stream (local or remote).
/// Source de diffusion (stream source), soit locale soit distante avec métadonnées.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum StreamSource {
    /// Source locale par défaut
    Local,
    /// Source distante avec métadonnées
    Remote {
        id: i64,
        name: String,
        url: String,
        kind: String,
        created_at: String,
    },
}

/// Get the version string of `yt-dlp` if available.
pub fn get_ytdlp_version() -> Option<String> {
    Command::new("yt-dlp")
        .arg("--version")
        .output()
        .ok()
        .and_then(|output| {
            String::from_utf8(output.stdout)
                .ok()
                .map(|s| s.trim().to_string())
        })
}

/// Platform detection result exposed to the frontend.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamPlatformInfo {
    pub platform: String,
    pub supported: bool,
}

/// Detect the platform of a URL.
pub fn platform_info(url: &str) -> StreamPlatformInfo {
    let (platform, supported) = match analyze_url(url) {
        UrlAnalysis::Youtube(_) => ("youtube", true),
        UrlAnalysis::Vimeo(_) => ("vimeo", true),
        UrlAnalysis::Dailymotion(_) => ("dailymotion", true),
        UrlAnalysis::Twitter => ("twitter", true),
        UrlAnalysis::Facebook => ("facebook", true),
        UrlAnalysis::TikTok => ("tiktok", true),
        UrlAnalysis::Twitch => ("twitch", true),
        UrlAnalysis::Unknown => ("unknown", false),
    };
    StreamPlatformInfo {
        platform: platform.to_string(),
        supported,
    }
}

/// Availability status of the `yt-dlp` binary.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YtdlpStatus {
    pub available: bool,
    pub version: Option<String>,
}

/// Report whether `yt-dlp` is installed and its version.
pub fn ytdlp_status() -> YtdlpStatus {
    YtdlpStatus {
        available: is_ytdlp_available(),
        version: get_ytdlp_version(),
    }
}

/// Entry parsed from a remote M3U playlist.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamM3uEntry {
    pub name: String,
    pub url: String,
    pub kind: String,
}

fn m3u_kind(url: &str, scheme: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.contains(".m3u8") {
        "hls"
    } else if lower.contains(".mpd") {
        "dash"
    } else if scheme == "rtsp" {
        "rtsp"
    } else if scheme == "rtmp" || scheme == "rtmps" {
        "rtmp"
    } else {
        "stream"
    }
}

/// Fetch and parse a remote M3U playlist, resolving relative URLs.
pub fn fetch_m3u_entries(url: &str) -> Result<Vec<StreamM3uEntry>, String> {
    let info = validate_stream_url(url)?;
    if !matches!(info.scheme.as_str(), "http" | "https") {
        return Err("L'import M3U nécessite une URL http ou https".to_string());
    }

    let response = reqwest::blocking::get(&info.url)
        .map_err(|error| format!("impossible de télécharger la playlist : {error}"))?;
    if !response.status().is_success() {
        return Err(format!("playlist introuvable : HTTP {}", response.status()));
    }
    let body = response
        .text()
        .map_err(|error| format!("playlist illisible : {error}"))?;
    let base = url::Url::parse(&info.url).ok();
    let mut pending_name: Option<String> = None;
    let mut entries = Vec::new();

    for raw in body.lines().take(2000) {
        let line = raw.trim();
        if line.starts_with("#EXTINF:") {
            pending_name = line
                .split_once(',')
                .map(|(_, name)| name.trim().to_string())
                .filter(|name| !name.is_empty());
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let resolved = base
            .as_ref()
            .and_then(|base| base.join(line).ok())
            .map(|value| value.to_string())
            .unwrap_or_else(|| line.to_string());
        let validated = match validate_stream_url(&resolved) {
            Ok(validated) => validated,
            Err(_) => {
                pending_name = None;
                continue;
            }
        };
        let name = pending_name.take().unwrap_or_else(|| {
            validated
                .host
                .clone()
                .unwrap_or_else(|| validated.url.clone())
        });
        entries.push(StreamM3uEntry {
            name,
            kind: m3u_kind(&validated.url, &validated.scheme).to_string(),
            url: validated.url,
        });
    }

    if entries.is_empty() {
        return Err("Aucun flux lisible trouvé dans la playlist".to_string());
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_supported_stream_urls() {
        let info = validate_stream_url(" https://example.org/live/stream.m3u8 ").unwrap();
        assert_eq!(info.scheme, "https");
        assert_eq!(info.host.as_deref(), Some("example.org"));

        let rtsp = validate_stream_url("rtsp://192.168.1.10:554/cam").unwrap();
        assert_eq!(rtsp.scheme, "rtsp");
        assert_eq!(rtsp.host.as_deref(), Some("192.168.1.10"));
    }

    #[test]
    fn rejects_unsupported_stream_urls() {
        assert!(validate_stream_url("").is_err());
        assert!(validate_stream_url("file:///tmp/video.mp4").is_err());
        assert!(validate_stream_url("https://").is_err());
    }

    #[test]
    fn extracts_youtube_ids() {
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_youtube_id("https://youtu.be/dQw4w9WgXcQ?si=abc").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/shorts/dQw4w9WgXcQ").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(extract_youtube_id("https://example.org/video"), None);
    }
}

/// Metadata extracted from an online video page.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamMetadata {
    pub title: Option<String>,
    pub uploader: Option<String>,
    pub duration_seconds: Option<u64>,
    pub view_count: Option<u64>,
    pub thumbnail: Option<String>,
    pub webpage_url: Option<String>,
}

fn ytdlp_error(stderr: &[u8]) -> String {
    let message = String::from_utf8_lossy(stderr).trim().to_string();
    if message.is_empty() {
        "yt-dlp a échoué".to_string()
    } else {
        message
    }
}

/// Resolve a direct, playable media URL for an online video using `yt-dlp`.
pub fn resolve_stream_url(url: &str) -> Result<String, String> {
    if !is_ytdlp_available() {
        return Err("yt-dlp n'est pas installé sur ce système".to_string());
    }
    let output = Command::new("yt-dlp")
        .args([
            "-g",
            "-f",
            "best[acodec!=none][vcodec!=none]/best",
            "--no-playlist",
            "--no-warnings",
            url,
        ])
        .output()
        .map_err(|error| format!("impossible d'exécuter yt-dlp : {error}"))?;
    if !output.status.success() {
        return Err(ytdlp_error(&output.stderr));
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.to_string())
        .ok_or_else(|| "yt-dlp n'a renvoyé aucune URL lisible".to_string())
}

/// Fetch title, author and duration for an online video using `yt-dlp`.
pub fn fetch_stream_metadata(url: &str) -> Result<StreamMetadata, String> {
    if !is_ytdlp_available() {
        return Err("yt-dlp n'est pas installé sur ce système".to_string());
    }
    let output = Command::new("yt-dlp")
        .args(["--dump-single-json", "--no-playlist", "--no-warnings", url])
        .output()
        .map_err(|error| format!("impossible d'exécuter yt-dlp : {error}"))?;
    if !output.status.success() {
        return Err(ytdlp_error(&output.stderr));
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("réponse yt-dlp invalide : {error}"))?;
    let get_str = |key: &str| {
        value
            .get(key)
            .and_then(|item| item.as_str())
            .map(|item| item.to_string())
    };
    Ok(StreamMetadata {
        title: get_str("title"),
        uploader: get_str("uploader").or_else(|| get_str("channel")),
        duration_seconds: value.get("duration").and_then(|item| item.as_u64()),
        view_count: value.get("view_count").and_then(|item| item.as_u64()),
        thumbnail: get_str("thumbnail"),
        webpage_url: get_str("webpage_url"),
    })
}
