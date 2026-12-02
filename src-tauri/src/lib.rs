mod ai;
mod backup;
mod camera;
mod cast;
mod cloud;
mod commands;
mod db;
mod equalizer;
mod error;
mod favorites;
mod following;
mod history;
mod identity;
mod library;
mod media;
mod pages;
mod peerstream;
mod playlist;
mod security;
mod settings;
mod sharing;
mod state;
mod streaming;
#[cfg(target_os = "linux")]
mod video_surface;

use tauri::{Emitter, Manager};
use tauri_plugin_deep_link::DeepLinkExt;

use crate::db::Database;
use crate::identity::IdentityManager;
use crate::media::EngineManager;
use crate::state::AppState;

#[cfg(target_os = "linux")]
fn configure_webkit_media(app: &tauri::App) {
    use webkit2gtk::glib::prelude::*;
    use webkit2gtk::{
        DeviceInfoPermissionRequest, PermissionRequestExt, SettingsExt, UserMediaPermissionRequest,
        WebViewExt,
    };

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.with_webview(|webview| {
        let webview = webview.inner();
        if let Some(settings) = webview.settings() {
            settings.set_enable_media_stream(true);
            settings.set_enable_webrtc(true);
            settings.set_enable_mediasource(true);
            #[cfg(debug_assertions)]
            settings.set_enable_developer_extras(true);
        }
        webview.connect_permission_request(|_, request| {
            if request.is::<UserMediaPermissionRequest>()
                || request.is::<DeviceInfoPermissionRequest>()
            {
                request.allow();
                true
            } else {
                false
            }
        });
        crate::video_surface::install(&webview);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(url) = argv.iter().find(|arg| arg.starts_with("vireoplayer://")) {
                let _ = app.emit("vireoplayer-open-url", url.clone());
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            #[cfg(target_os = "linux")]
            configure_webkit_media(app);
            #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
            {
                if let Err(error) = app.deep_link().register_all() {
                    eprintln!("enregistrement du schéma vireoplayer:// impossible : {error}");
                }
            }
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    let _ = handle.emit("vireoplayer-open-url", url.to_string());
                }
            });
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let log_dir = data_dir.join("logs");
            std::fs::create_dir_all(&log_dir)?;
            let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
            let database = Database::open_with_identity_key(
                data_dir.join("vireoplayer.sqlite3"),
                Some(identity_key),
            )?;
            let user_id = database.ensure_local_user_id()?;
            let local_peer_id = database.ensure_local_peer_id()?;
            let identity = match database.identity_get() {
                Ok(Some(identity)) if identity.id == user_id => identity,
                Ok(_) => {
                    let identity = IdentityManager::generate_identity(&user_id);
                    database.identity_replace(&identity)?;
                    identity
                }
                Err(error) => {
                    eprintln!(
                        "identité locale illisible ({error}) ; génération d'une nouvelle identité"
                    );
                    let identity = IdentityManager::generate_identity(&user_id);
                    database.identity_replace(&identity)?;
                    identity
                }
            };
            let settings = database.settings_get_all().unwrap_or_default();
            app.manage(AppState::new(
                database,
                EngineManager::new(&settings, log_dir.join("libvlc.log")),
                local_peer_id,
                IdentityManager::with_identity(identity),
            ));
            app.state::<AppState>()
                .peer_manager
                .start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::media::engine_status,
            commands::diagnostics::diagnostics_report,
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
            commands::media::set_video_surface,
            commands::media::load_subtitle,
            commands::media::set_subtitle_delay,
            commands::media::set_audio_track,
            commands::media::set_subtitle_track,
            commands::media::subtitle_save_srt,
            commands::equalizer::equalizer_status,
            commands::equalizer::equalizer_set_enabled,
            commands::equalizer::equalizer_set_preset,
            commands::equalizer::equalizer_set_band,
            commands::equalizer::equalizer_set_bands,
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
            commands::playlist::playlist_add_items,
            commands::playlist::playlist_remove_item,
            commands::playlist::playlist_reorder,
            commands::playlist::playlist_import_m3u,
            commands::playlist::playlist_export_m3u,
            commands::library::library_roots,
            commands::library::library_add_root,
            commands::library::library_remove_root,
            commands::library::library_items,
            commands::library::library_scan,
            commands::library::scan_directory_for_media,
            commands::cast::cast_start,
            commands::cast::cast_stop,
            commands::cast::cast_status,
            commands::cast::cast_add_files,
            commands::camera::camera_start,
            commands::camera::camera_stop,
            commands::live::live_create_session,
            commands::live::live_stop_session,
            commands::live::live_session_status,
            commands::live::live_viewers,
            commands::live::live_poll_signals,
            commands::live::live_list_sessions,
            commands::live::live_join_session,
            commands::live::live_send_signal,
            commands::streaming::streaming_validate_url,
            commands::streaming::streaming_sources,
            commands::streaming::streaming_add_source,
            commands::streaming::streaming_remove_source,
            commands::streaming::streaming_import_m3u,
            commands::streaming::streaming_platform,
            commands::streaming::streaming_ytdlp_status,
            commands::streaming::streaming_resolve,
            commands::streaming::streaming_metadata,
            commands::settings::settings_get_all,
            commands::settings::settings_save,
            commands::user_profile::get_user_profile,
            commands::user_profile::set_user_profile,
            commands::pages::create_user_page,
            commands::pages::get_user_page,
            commands::pages::update_user_page,
            commands::pages::delete_user_page,
            commands::pages::list_shared_pages,
            commands::pages::record_page_visit,
            commands::pages::page_stats,
            commands::pages::set_page_like,
            commands::pages::list_page_comments,
            commands::pages::add_page_comment,
            commands::pages::delete_page_comment,
            commands::pages::set_page_bookmark,
            commands::pages::list_page_bookmarks,
            commands::pages::report_page,
            commands::pages::generate_qr_svg,
            commands::sharing::create_page_share_link,
            commands::sharing::create_playlist_share_link,
            commands::sharing::parse_page_share_link,
            commands::sharing::cache_page_share_link,
            commands::sharing::get_cached_page,
            commands::sharing::list_cached_pages,
            commands::peerstream::list_peers,
            commands::peerstream::peer_network_status,
            commands::peerstream::fetch_remote_page,
            commands::peerstream::fetch_remote_interactions,
            commands::peerstream::set_remote_page_like,
            commands::peerstream::comment_remote_page,
            commands::peerstream::remote_page_bookmarked,
            commands::peerstream::set_remote_page_bookmark,
            commands::identity::get_user_identity,
            commands::identity::regenerate_identity,
            commands::identity::get_identity_status,
            commands::identity::get_identity_link,
            commands::identity::parse_identity_link,
            commands::following::following_list,
            commands::following::following_add,
            commands::following::following_remove,
            commands::backup::backup_export,
            commands::backup::backup_import,
            commands::backup::backup_share_start,
            commands::backup::backup_share_stop,
            commands::backup::backup_share_status,
            commands::backup::pull_remote_backup,
            commands::cloud::cloud_configure,
            commands::cloud::cloud_get_config,
            commands::cloud::cloud_test_connection,
            commands::cloud::cloud_upload_backup,
            commands::cloud::cloud_download_backup,
            commands::cloud::cloud_list_backups,
            commands::cloud::cloud_clear,
            commands::ai::ai_providers_list,
            commands::ai::ai_provider_upsert,
            commands::ai::ai_provider_delete,
            commands::ai::ai_provider_test,
            commands::ai::ai_transcribe_file,
            commands::ai::ai_transcribe_pcm,
            commands::ai::ai_tts_synthesize,
            commands::ai::ai_llm_generate,
            commands::ai::ai_llm_chat,
            commands::ai::ai_separate,
            commands::ai::ai_audio_transform,
            commands::ai::ai_audio_read,
        ])
        .build(tauri::generate_context!())
        .expect("erreur au lancement de VireoPlayer")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                let _ = app_handle.state::<AppState>().camera.stop();
            }
        });
}
