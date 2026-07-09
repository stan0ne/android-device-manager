use serde::Serialize;
use tauri::AppHandle;

use crate::adb::client::AdbClient;
use crate::adb::types::{AdbSettings, AdbState};
use crate::device::dashboard::DashboardState;
use crate::device::info::DeviceInfoState;
use crate::errors::AppError;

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
pub async fn get_dashboard_state(app: AppHandle) -> Result<DashboardState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.dashboard_state(&app).await
}

#[tauri::command]
pub async fn get_device_info_state(app: AppHandle) -> Result<DeviceInfoState, AppError> {
    let client: AdbClient = AdbClient::new();

    client.device_info_state(&app).await
}
