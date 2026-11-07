use tauri::State;
use super::*;

#[tauri::command]
pub fn analyze_video_url(url: String) -> Result<UrlAnalysis, String> {
    let result = analyze_url(&url);
    Ok(result)
}

#[tauri::command]
pub fn get_video_metadata(url: String) -> Result<VideoMetadata, String> {
    let metadata = get_video_metadata(&url);
    Ok(metadata)
}

#[tauri::command]
pub fn is_streaming_available() -> Result<bool, String> {
    let available = is_ytdlp_available();
    Ok(available)
}

#[tauri::command]
pub fn get_streaming_version() -> Result<String, String> {
    let version = get_ytdlp_version();
    Ok(version)
}

#[tauri::command]
pub fn download_video(url: String, output_path: String) -> Result<String, String> {
    let result = download_video_ytdlp(&url, &output_path);
    Ok(result.unwrap_or_else(|_| "Erreur inconnue".to_string()))
}

#[tauri::command]
pub fn get_available_formats(url: String) -> Result<Vec<String>, String> {
    let formats = get_available_formats(&url);
    Ok(formats.unwrap_or_default())
}