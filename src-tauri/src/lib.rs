mod commands;
mod db;
mod error;
mod favorites;
mod history;
mod library;
mod media;
mod playlist;
mod settings;
mod state;
mod streaming;

use tauri::Manager;

use crate::db::Database;
use crate::media::EngineManager;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let database = Database::open(data_dir.join("vireo.sqlite3"))?;
            let settings = database.settings_get_all().unwrap_or_default();
            app.manage(AppState::new(database, EngineManager::new(&settings)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::media::engine_status,
            commands::media::open_media,
            commands::media::open_stream,
            commands::media::play,
            commands::media::pause,
            commands::media::stop,
            commands::media::seek,
            commands::media::set_volume,
            commands::media::set_muted,
            commands::media::set_rate,
            commands::media::set_aspect_ratio,
            commands::media::get_playback_state,
            commands::media::media_tracks,
            commands::media::attach_video_surface,
            commands::media::load_subtitle,
            commands::media::set_subtitle_delay,
            commands::media::set_audio_track,
            commands::media::set_subtitle_track,
            commands::history::history_list,
            commands::history::history_record,
            commands::history::history_get,
            commands::history::history_clear,
            commands::favorites::favorites_list,
            commands::favorites::favorites_add,
            commands::favorites::favorites_remove,
            commands::playlist::playlist_list,
            commands::playlist::playlist_create,
            commands::playlist::playlist_rename,
            commands::playlist::playlist_delete,
            commands::playlist::playlist_items,
            commands::playlist::playlist_add_item,
            commands::playlist::playlist_remove_item,
            commands::playlist::playlist_reorder,
            commands::playlist::playlist_import_m3u,
            commands::playlist::playlist_export_m3u,
            commands::library::library_roots,
            commands::library::library_add_root,
            commands::library::library_remove_root,
            commands::library::library_items,
            commands::library::library_scan,
            commands::streaming::streaming_validate_url,
            commands::streaming::streaming_sources,
            commands::streaming::streaming_add_source,
            commands::streaming::streaming_remove_source,
            commands::settings::settings_get_all,
            commands::settings::settings_save,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Vireo");
}
