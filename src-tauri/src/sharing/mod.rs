use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::commands::pages::UserPage;
use crate::error::{AppError, AppResult};
use crate::playlist::{PlaylistItem, PlaylistSummary};

pub const SHARE_SCHEMA: &str = "vireoplayer.page/v1";
pub const SHARE_VERSION: u32 = 1;
pub const PLAYLIST_SHARE_SCHEMA: &str = "vireoplayer.playlist/v1";
pub const PLAYLIST_SHARE_VERSION: u32 = 1;
const MAX_PAYLOAD_BYTES: usize = 32 * 1024;
const MAX_ID_CHARS: usize = 128;
const MAX_PLAYLIST_ITEMS: usize = 100;
const MAX_PLAYLIST_TITLE_CHARS: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SharedPage {
    pub schema: String,
    pub version: u32,
    pub page_id: String,
    pub owner_id: String,
    pub owner_name: String,
    pub title: String,
    pub bio: String,
    pub avatar_url: String,
    pub support_url: String,
    pub links: Vec<String>,
    pub show_favorites: bool,
    pub show_playlists: bool,
    pub show_following: bool,
    pub visibility: String,
    pub created_at: String,
}

impl SharedPage {
    pub fn from_user_page(page: &UserPage, owner_name: &str) -> Self {
        Self {
            schema: SHARE_SCHEMA.to_string(),
            version: SHARE_VERSION,
            page_id: page.id.clone(),
            owner_id: page.user_id.clone(),
            owner_name: owner_name.trim().to_string(),
            title: page.title.clone(),
            bio: page.bio.clone(),
            avatar_url: page.avatar_url.clone(),
            support_url: page.support_url.clone(),
            links: page.links.clone(),
            show_favorites: page.show_favorites,
            show_playlists: page.show_playlists,
            show_following: page.show_following,
            visibility: page.visibility.clone(),
            created_at: page.created_at.clone(),
        }
    }

    pub fn validate(&self) -> AppResult<()> {
        if self.schema != SHARE_SCHEMA {
            return Err(AppError::Validation(format!(
                "schéma de page inconnu : {}",
                self.schema
            )));
        }
        if self.version != SHARE_VERSION {
            return Err(AppError::Unsupported(format!(
                "version de partage non prise en charge : {}",
                self.version
            )));
        }
        validate_id("page", &self.page_id)?;
        validate_id("propriétaire", &self.owner_id)?;
        if self.owner_name.chars().count() > 120 {
            return Err(AppError::Validation(
                "le nom du propriétaire est trop long".to_string(),
            ));
        }
        if self.title.trim().is_empty() || self.title.chars().count() > 120 {
            return Err(AppError::Validation("titre de page invalide".to_string()));
        }
        if self.bio.chars().count() > 280 {
            return Err(AppError::Validation(
                "la bio ne peut pas dépasser 280 caractères".to_string(),
            ));
        }
        if self.links.len() > 20 {
            return Err(AppError::Validation(
                "20 liens maximum par page".to_string(),
            ));
        }
        if self.links.iter().any(|link| link.len() > 2048) {
            return Err(AppError::Validation(
                "un lien ne peut pas dépasser 2048 caractères".to_string(),
            ));
        }
        if self.avatar_url.len() > 2048 || self.support_url.len() > 2048 {
            return Err(AppError::Validation(
                "une URL de page est trop longue".to_string(),
            ));
        }
        if !matches!(self.visibility.as_str(), "public" | "friends" | "private") {
            return Err(AppError::Validation(
                "visibilité de page invalide".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageShareLink {
    pub reference_uri: String,
    pub offline_uri: String,
    pub payload: SharedPage,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "type"
)]
pub enum ParsedShareLink {
    Reference {
        owner_id: String,
        page_id: String,
        version: u32,
    },
    Payload {
        page: SharedPage,
    },
}

fn validate_id(label: &str, value: &str) -> AppResult<()> {
    if value.trim().is_empty() {
        return Err(AppError::Validation(format!("identifiant {label} requis")));
    }
    if value.chars().count() > MAX_ID_CHARS {
        return Err(AppError::Validation(format!(
            "identifiant {label} trop long"
        )));
    }
    Ok(())
}

pub fn encode_payload(page: &SharedPage) -> AppResult<String> {
    page.validate()?;
    let bytes = serde_json::to_vec(page)?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(AppError::Validation(
            "la page partagée est trop volumineuse".to_string(),
        ));
    }
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub fn decode_payload(data: &str) -> AppResult<SharedPage> {
    if data.len() > MAX_PAYLOAD_BYTES * 2 {
        return Err(AppError::Validation(
            "la page partagée est trop volumineuse".to_string(),
        ));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(data)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(data))
        .map_err(|_| AppError::Validation("données de page invalides".to_string()))?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(AppError::Validation(
            "la page partagée est trop volumineuse".to_string(),
        ));
    }
    let page: SharedPage = serde_json::from_slice(&bytes)
        .map_err(|error| AppError::Validation(format!("page partagée invalide : {error}")))?;
    page.validate()?;
    Ok(page)
}

pub fn reference_uri(page: &SharedPage) -> AppResult<String> {
    let mut url = Url::parse("vireoplayer://page/")
        .map_err(|error| AppError::Validation(format!("lien VireoPlayer invalide : {error}")))?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| AppError::Validation("lien VireoPlayer invalide".to_string()))?;
        segments.clear().push(&page.owner_id).push(&page.page_id);
    }
    url.query_pairs_mut()
        .append_pair("v", &page.version.to_string());
    Ok(url.to_string())
}

pub fn offline_uri(page: &SharedPage) -> AppResult<String> {
    let data = encode_payload(page)?;
    let mut url = Url::parse("vireoplayer://share")
        .map_err(|error| AppError::Validation(format!("lien VireoPlayer invalide : {error}")))?;
    url.query_pairs_mut().append_pair("data", &data);
    Ok(url.to_string())
}

pub fn build_share_link(page: &SharedPage) -> AppResult<PageShareLink> {
    page.validate()?;
    Ok(PageShareLink {
        reference_uri: reference_uri(page)?,
        offline_uri: offline_uri(page)?,
        payload: page.clone(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SharedPlaylistItem {
    pub title: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SharedPlaylist {
    pub schema: String,
    pub version: u32,
    pub playlist_id: String,
    pub owner_id: String,
    pub owner_name: String,
    pub name: String,
    pub items: Vec<SharedPlaylistItem>,
    pub created_at: String,
    pub updated_at: String,
}

impl SharedPlaylist {
    pub fn from_playlist(
        playlist: &PlaylistSummary,
        items: &[PlaylistItem],
        owner_id: &str,
        owner_name: &str,
    ) -> Self {
        Self {
            schema: PLAYLIST_SHARE_SCHEMA.to_string(),
            version: PLAYLIST_SHARE_VERSION,
            playlist_id: playlist.id.to_string(),
            owner_id: owner_id.trim().to_string(),
            owner_name: owner_name.trim().to_string(),
            name: playlist.name.clone(),
            items: items
                .iter()
                .take(MAX_PLAYLIST_ITEMS)
                .map(|item| SharedPlaylistItem {
                    title: item.title.clone(),
                    kind: item.kind.clone(),
                })
                .collect(),
            created_at: playlist.created_at.clone(),
            updated_at: playlist.updated_at.clone(),
        }
    }

    pub fn validate(&self) -> AppResult<()> {
        if self.schema != PLAYLIST_SHARE_SCHEMA {
            return Err(AppError::Validation(format!(
                "schéma de playlist inconnu : {}",
                self.schema
            )));
        }
        if self.version != PLAYLIST_SHARE_VERSION {
            return Err(AppError::Unsupported(format!(
                "version de partage non prise en charge : {}",
                self.version
            )));
        }
        validate_id("playlist", &self.playlist_id)?;
        validate_id("propriétaire", &self.owner_id)?;
        if self.owner_name.chars().count() > 120 {
            return Err(AppError::Validation(
                "le nom du propriétaire est trop long".to_string(),
            ));
        }
        if self.name.trim().is_empty() || self.name.chars().count() > 120 {
            return Err(AppError::Validation("nom de playlist invalide".to_string()));
        }
        if self.items.len() > MAX_PLAYLIST_ITEMS {
            return Err(AppError::Validation(format!(
                "{MAX_PLAYLIST_ITEMS} titres maximum par playlist partagée"
            )));
        }
        for item in &self.items {
            if item.title.chars().count() > MAX_PLAYLIST_TITLE_CHARS {
                return Err(AppError::Validation(
                    "un titre de playlist est trop long".to_string(),
                ));
            }
            if item.kind.chars().count() > 32 {
                return Err(AppError::Validation("type de média invalide".to_string()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistShareLink {
    pub reference_uri: String,
    pub offline_uri: String,
    pub payload: SharedPlaylist,
}

pub fn encode_playlist_payload(playlist: &SharedPlaylist) -> AppResult<String> {
    playlist.validate()?;
    let bytes = serde_json::to_vec(playlist)?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(AppError::Validation(
            "la playlist partagée est trop volumineuse".to_string(),
        ));
    }
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub fn playlist_reference_uri(playlist: &SharedPlaylist) -> AppResult<String> {
    let mut url = Url::parse("vireoplayer://playlist/")
        .map_err(|error| AppError::Validation(format!("lien VireoPlayer invalide : {error}")))?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| AppError::Validation("lien VireoPlayer invalide".to_string()))?;
        segments
            .clear()
            .push(&playlist.owner_id)
            .push(&playlist.playlist_id);
    }
    url.query_pairs_mut()
        .append_pair("v", &playlist.version.to_string());
    Ok(url.to_string())
}

pub fn playlist_offline_uri(playlist: &SharedPlaylist) -> AppResult<String> {
    let data = encode_playlist_payload(playlist)?;
    let mut url = Url::parse("vireoplayer://playlist-share")
        .map_err(|error| AppError::Validation(format!("lien VireoPlayer invalide : {error}")))?;
    url.query_pairs_mut().append_pair("data", &data);
    Ok(url.to_string())
}

pub fn build_playlist_share_link(playlist: &SharedPlaylist) -> AppResult<PlaylistShareLink> {
    playlist.validate()?;
    Ok(PlaylistShareLink {
        reference_uri: playlist_reference_uri(playlist)?,
        offline_uri: playlist_offline_uri(playlist).unwrap_or_default(),
        payload: playlist.clone(),
    })
}

pub fn parse_share_uri(uri: &str) -> AppResult<ParsedShareLink> {
    let url = Url::parse(uri.trim())
        .map_err(|error| AppError::Validation(format!("lien VireoPlayer invalide : {error}")))?;
    if url.scheme() != "vireoplayer" {
        return Err(AppError::Validation(
            "le lien doit utiliser le schéma vireoplayer://".to_string(),
        ));
    }

    match url.host_str() {
        Some("page") => {
            let segments = url
                .path_segments()
                .map(|segments| {
                    segments
                        .filter(|segment| !segment.is_empty())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if segments.len() != 2 {
                return Err(AppError::Validation(
                    "lien de page VireoPlayer incomplet".to_string(),
                ));
            }
            let owner_id = decode_segment(segments[0])?;
            let page_id = decode_segment(segments[1])?;
            validate_id("propriétaire", &owner_id)?;
            validate_id("page", &page_id)?;
            let version = url
                .query_pairs()
                .find(|(key, _)| key == "v")
                .and_then(|(_, value)| value.parse::<u32>().ok())
                .unwrap_or(SHARE_VERSION);
            if version != SHARE_VERSION {
                return Err(AppError::Unsupported(format!(
                    "version de partage non prise en charge : {version}"
                )));
            }
            Ok(ParsedShareLink::Reference {
                owner_id,
                page_id,
                version,
            })
        }
        Some("share") => {
            let data = url
                .query_pairs()
                .find(|(key, _)| key == "data")
                .map(|(_, value)| value.into_owned())
                .ok_or_else(|| {
                    AppError::Validation("lien de partage VireoPlayer sans données".to_string())
                })?;
            let page = decode_payload(&data)?;
            Ok(ParsedShareLink::Payload { page })
        }
        _ => Err(AppError::Validation(
            "type de lien VireoPlayer inconnu".to_string(),
        )),
    }
}

fn decode_segment(segment: &str) -> AppResult<String> {
    percent_decode_str(segment)
        .decode_utf8()
        .map(|value| value.into_owned())
        .map_err(|_| AppError::Validation("identifiant VireoPlayer invalide".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_page() -> SharedPage {
        SharedPage {
            schema: SHARE_SCHEMA.to_string(),
            version: SHARE_VERSION,
            page_id: "page-1".to_string(),
            owner_id: "user-1".to_string(),
            owner_name: "Alice".to_string(),
            title: "Ma page".to_string(),
            bio: "Présentation".to_string(),
            avatar_url: "https://example.test/avatar.png".to_string(),
            support_url: "https://example.test/support".to_string(),
            links: vec!["https://example.test".to_string()],
            show_favorites: true,
            show_playlists: false,
            show_following: true,
            visibility: "public".to_string(),
            created_at: "2026-01-01 00:00:00".to_string(),
        }
    }

    #[test]
    fn roundtrips_offline_payload() {
        let page = sample_page();
        let link = build_share_link(&page).unwrap();
        assert!(link
            .reference_uri
            .starts_with("vireoplayer://page/user-1/page-1"));
        let parsed = parse_share_uri(&link.offline_uri).unwrap();
        assert_eq!(parsed, ParsedShareLink::Payload { page });
    }

    #[test]
    fn parses_reference_link() {
        let parsed = parse_share_uri("vireoplayer://page/user-1/page-1?v=1").unwrap();
        assert_eq!(
            parsed,
            ParsedShareLink::Reference {
                owner_id: "user-1".to_string(),
                page_id: "page-1".to_string(),
                version: 1,
            }
        );
        let json = serde_json::to_string(&parsed).unwrap();
        assert!(json.contains("\"ownerId\""));
        assert!(json.contains("\"pageId\""));
    }

    #[test]
    fn rejects_unknown_scheme_and_host() {
        assert!(parse_share_uri("https://example.test/page/1").is_err());
        assert!(parse_share_uri("vireoplayer://unknown").is_err());
    }

    #[test]
    fn rejects_invalid_payload_schema() {
        let mut page = sample_page();
        page.schema = "vireoplayer.page/v2".to_string();
        assert!(encode_payload(&page).is_err());
    }

    fn sample_playlist() -> SharedPlaylist {
        SharedPlaylist {
            schema: PLAYLIST_SHARE_SCHEMA.to_string(),
            version: PLAYLIST_SHARE_VERSION,
            playlist_id: "12".to_string(),
            owner_id: "user-1".to_string(),
            owner_name: "Alice".to_string(),
            name: "Soirée découverte".to_string(),
            items: vec![
                SharedPlaylistItem {
                    title: "Ambient session".to_string(),
                    kind: "audio".to_string(),
                },
                SharedPlaylistItem {
                    title: "Documentaire".to_string(),
                    kind: "video".to_string(),
                },
            ],
            created_at: "2026-01-01 00:00:00".to_string(),
            updated_at: "2026-01-02 00:00:00".to_string(),
        }
    }

    #[test]
    fn builds_playlist_share_link() {
        let playlist = sample_playlist();
        let link = build_playlist_share_link(&playlist).unwrap();
        assert_eq!(link.reference_uri, "vireoplayer://playlist/user-1/12?v=1");
        assert!(link
            .offline_uri
            .starts_with("vireoplayer://playlist-share?data="));
        assert_eq!(link.payload, playlist);
    }

    #[test]
    fn roundtrips_playlist_offline_payload() {
        let playlist = sample_playlist();
        let encoded = encode_playlist_payload(&playlist).unwrap();
        let decoded: SharedPlaylist =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(encoded).unwrap()).unwrap();
        assert_eq!(decoded, playlist);
    }

    #[test]
    fn rejects_invalid_playlist_schema() {
        let mut playlist = sample_playlist();
        playlist.schema = "vireoplayer.playlist/v2".to_string();
        assert!(build_playlist_share_link(&playlist).is_err());
    }
}
