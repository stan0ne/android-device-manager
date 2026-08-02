use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbExecutable {
    pub path: String,
    pub source: AdbExecutableSource,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AdbExecutableSource {
    Custom,
    Environment,
    Path,
    CommonLocation,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbVersion {
    pub version_line: String,
    pub details: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbDevice {
    pub serial_number: String,
    pub state: AdbDeviceState,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdbDeviceState {
    Connected,
    Unauthorized,
    Offline,
    Recovery,
    Sideload,
    Bootloader,
    Unknown,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdbConnectionStatus {
    AdbNotFound,
    NoDevice,
    Connected,
    Unauthorized,
    Offline,
    MultipleDevices,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbState {
    pub executable: Option<AdbExecutable>,
    pub version: Option<AdbVersion>,
    pub devices: Vec<AdbDevice>,
    pub selected_device: Option<AdbDevice>,
    pub status: AdbConnectionStatus,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdbSettings {
    pub custom_adb_path: Option<String>,
    pub selected_device_serial: Option<String>,
}
