pub mod audio;
pub mod commands;
pub mod database;
#[path = "discord-rcp.rs"]
pub mod discord_rcp;
pub mod models;
pub mod shortcuts;

use database::core::Database;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if window.label() == "miniplayer" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(shortcuts::handle_shortcut_event)
                .build(),
        )
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            let database = Database::open(app_dir).map_err(std::io::Error::other)?;
            database::initialize_schema(&database).map_err(std::io::Error::other)?;
            app.manage(database);
            let audio_engine =
                audio::AudioEngine::new(app.handle().clone()).map_err(std::io::Error::other)?;
            app.manage(audio_engine);
            app.manage(discord_rcp::DiscordState::default());
            shortcuts::register_shortcuts(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::tracks::import_track,
            commands::tracks::get_library,
            commands::tracks::record_track_play,
            commands::tracks::delete_track,
            commands::data::delete_all_data,
            commands::tracks::search_library,
            commands::tracks::edit_metadata_track,
            commands::playlists::create_playlist,
            commands::playlists::get_playlists,
            commands::playlists::add_track_to_playlist,
            commands::playlists::remove_track_from_playlist,
            commands::playlists::replace_track_playlist,
            commands::playlists::delete_playlist,
            commands::playlists::edit_metadata_playlist,
            commands::covers::get_covers,
            commands::covers::set_cover,
            commands::downloader::download_tracks,
            commands::downloader::cleanup_download,
            commands::recently_played::get_recently_played,
            commands::recently_played::add_recently_played,
            commands::player_config::get_player_config,
            commands::player_config::save_player_config,
            commands::audio::play_audio,
            commands::audio::pause_audio,
            commands::audio::resume_audio,
            commands::audio::stop_audio,
            commands::audio::seek_audio,
            commands::audio::set_audio_volume,
            commands::audio::set_equalizer,
            commands::audio::set_transition_duration,
            commands::audio::create_and_render_remix,
            commands::playback::get_next_track_id,
            commands::playback::get_previous_track_id,
            commands::window::minimize_app,
            commands::window::toggle_maximize,
            commands::window::close_app,
            discord_rcp::update_discord_presence,
            discord_rcp::clear_discord_presence
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
