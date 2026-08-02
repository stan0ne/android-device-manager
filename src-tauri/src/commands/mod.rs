use serde::Serialize;
use tauri::AppHandle;

use crate::adb::client::AdbClient;
use crate::adb::types::{AdbSettings, AdbState};
use crate::apps::types::{AppFilter, AppSort, InstalledApp};
use crate::compat::capabilities::DeviceCapabilities;
use crate::device::dashboard::DashboardState;
use crate::device::info::{DeviceInfoState, DeviceUsage};
use crate::errors::AppError;
use crate::files::types::{FileContent, FileEntry, FileManagerState};

#[derive(Debug, Serialize)]
pub struct AppStatus {
    pub name: String,
    pub version: String,
}

#[tauri::command]
pub async fn app_status() -> AppStatus {
    AppStatus {
        name: "Android Device Manager Professional".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub async fn get_adb_settings(app: AppHandle) -> Result<AdbSettings, AppError> {
    let client: AdbClient = AdbClient::new();

    client.settings(&app)
}

#[tauri::command]
pub async fn refresh_adb_state(app: AppHandle) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.state(&app).await
}

#[tauri::command]
pub async fn reconnect_device(app: AppHandle) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.reconnect(&app).await
}

#[tauri::command]
pub async fn connect_wireless(app: AppHandle, host_port: String) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.connect(&app, &host_port).await
}

#[tauri::command]
pub async fn pair_wireless(
    app: AppHandle,
    host_port: String,
    pairing_code: String,
) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.pair(&app, &host_port, &pairing_code).await
}

#[tauri::command]
pub async fn set_custom_adb_path(app: AppHandle, path: String) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.set_custom_path(&app, &path).await
}

#[tauri::command]
pub async fn clear_custom_adb_path(app: AppHandle) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.clear_custom_path(&app).await
}

#[tauri::command]
pub async fn select_device(app: AppHandle, serial: String) -> Result<AdbState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.set_active_device(&app, &serial).await
}

#[tauri::command]
pub async fn get_dashboard_state(app: AppHandle) -> Result<DashboardState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.dashboard_state(&app).await
}

#[tauri::command]
pub async fn get_device_info_state(app: AppHandle) -> Result<DeviceInfoState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.device_info_state(&app).await
}

#[tauri::command]
pub async fn get_device_usage(app: AppHandle) -> Result<DeviceUsage, AppError> {
    let client: AdbClient = AdbClient::new();

    client.device_usage(&app).await
}

#[tauri::command]
pub async fn get_device_capabilities(app: AppHandle) -> Result<DeviceCapabilities, AppError> {
    AdbClient::new().device_capabilities(&app).await
}

#[tauri::command]
pub async fn list_installed_apps(
    app: AppHandle,
    filter: AppFilter,
    sort: AppSort,
) -> Result<Vec<InstalledApp>, AppError> {
    AdbClient::new()
        .list_installed_apps(&app, filter, sort)
        .await
}

#[tauri::command]
pub async fn get_installed_app(app: AppHandle, package: String) -> Result<InstalledApp, AppError> {
    AdbClient::new().get_installed_app(&app, package).await
}

#[tauri::command]
pub async fn set_app_enabled(
    app: AppHandle,
    package: String,
    enabled: bool,
) -> Result<(), AppError> {
    AdbClient::new()
        .set_app_enabled(&app, package, enabled)
        .await
}

#[tauri::command]
pub async fn force_stop_app(app: AppHandle, package: String) -> Result<(), AppError> {
    AdbClient::new().force_stop_app(&app, package).await
}

#[tauri::command]
pub async fn clear_app_cache(app: AppHandle, package: String) -> Result<(), AppError> {
    AdbClient::new().clear_app_cache(&app, package).await
}

#[tauri::command]
pub async fn clear_app_data(app: AppHandle, package: String) -> Result<(), AppError> {
    AdbClient::new().clear_app_data(&app, package).await
}

#[tauri::command]
pub async fn uninstall_app(app: AppHandle, package: String) -> Result<(), AppError> {
    AdbClient::new().uninstall_app(&app, package).await
}

#[tauri::command]
pub async fn file_manager_state(app: AppHandle) -> Result<FileManagerState, AppError> {
    AdbClient::new().file_manager_state(&app).await
}

#[tauri::command]
pub async fn list_directory(app: AppHandle, path: String) -> Result<Vec<FileEntry>, AppError> {
    AdbClient::new().list_directory(&app, path).await
}

#[tauri::command]
pub async fn create_directory(app: AppHandle, path: String) -> Result<(), AppError> {
    AdbClient::new().create_directory(&app, path).await
}

#[tauri::command]
pub async fn delete_path(app: AppHandle, path: String) -> Result<(), AppError> {
    AdbClient::new().delete_path(&app, path).await
}

#[tauri::command]
pub async fn upload_file(
    app: AppHandle,
    device_dir: String,
    filename: String,
    data_base64: String,
) -> Result<(), AppError> {
    AdbClient::new()
        .upload_file(&app, device_dir, filename, data_base64)
        .await
}

#[tauri::command]
pub async fn download_file(app: AppHandle, device_path: String) -> Result<FileContent, AppError> {
    AdbClient::new().download_file(&app, device_path).await
}
