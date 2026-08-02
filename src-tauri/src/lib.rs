pub mod adb;
pub mod apps;
pub mod commands;
pub mod compat;
pub mod device;
pub mod errors;
pub mod files;
pub mod utils;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::get_adb_settings,
            commands::refresh_adb_state,
            commands::reconnect_device,
            commands::connect_wireless,
            commands::pair_wireless,
            commands::set_custom_adb_path,
            commands::clear_custom_adb_path,
            commands::select_device,
            commands::get_dashboard_state,
            commands::get_device_info_state,
            commands::get_device_usage,
            commands::get_device_capabilities,
            commands::list_installed_apps,
            commands::get_installed_app,
            commands::set_app_enabled,
            commands::force_stop_app,
            commands::clear_app_cache,
            commands::clear_app_data,
            commands::uninstall_app,
            commands::file_manager_state,
            commands::list_directory,
            commands::create_directory,
            commands::delete_path,
            commands::upload_file,
            commands::download_file
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Android Device Manager Professional");
}
