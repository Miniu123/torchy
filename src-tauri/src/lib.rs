//! Torchy — unofficial launcher for Minecraft: Java Edition.
//! Not an official Minecraft product. Not approved by or associated with
//! Mojang or Microsoft.

mod auth;
mod commands;
mod config;
mod download;
mod error;
mod eula;
mod minecraft;
mod modrinth;
mod mods;
mod net;
mod paths;
mod profile_files;
mod profile_icon;
mod mrpack;
mod offline;
mod packs;
mod screenshots;
mod profiles;
mod legacy;
mod state;
mod updater;
mod torchy_mode;
mod version_art;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updater::PendingUpdate::default())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let data_dir = app.path().app_data_dir()?;
            // Settings and profiles saved under the launcher's earlier name.
            legacy::adopt_old_app_dir(&config_dir);
            legacy::adopt_old_app_dir(&data_dir);
            let profiles_dir = data_dir.join("profiles");
            let state = state::AppState::new(config_dir, profiles_dir).map_err(|e| e.to_string())?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_settings,
            commands::save_settings,
            commands::reset_settings,
            commands::pick_game_dir,
            commands::pick_java_path,
            commands::open_folder,
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::delete_profile,
            commands::select_profile,
            commands::list_loader_versions,
            commands::duplicate_profile,
            commands::profile_details,
            commands::backup_world,
            commands::trash_world,
            commands::trash_backup,
            commands::restore_backup,
            commands::pick_mrpack,
            commands::import_mrpack,
            commands::pick_profile_icon,
            commands::clear_profile_icon,
            commands::profile_icon,
            commands::version_art,
            commands::clear_version_art,
            commands::search_mods,
            commands::list_mods,
            commands::plan_mod_install,
            commands::install_mods,
            commands::set_mod_enabled,
            commands::remove_mod,
            commands::check_mod_updates,
            commands::check_update,
            commands::install_update,
            commands::search_packs,
            commands::list_packs,
            commands::install_pack,
            commands::remove_pack,
            commands::list_screenshots,
            commands::screenshot_thumb,
            commands::screenshot_preview,
            commands::open_screenshot,
            commands::delete_screenshot,
            commands::stop_game,
            commands::open_link,
            commands::delete_all_data,
            commands::eula_status,
            commands::eula_accept,
            commands::eula_revoke,
            commands::list_versions,
            commands::account_status,
            commands::restore_session,
            commands::sign_in,
            commands::cancel_sign_in,
            commands::cancel_prepare,
            commands::sign_out,
            commands::get_log,
            commands::play,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Torchy");
}
