use std::collections::HashSet;
use std::time::Duration;

use tauri::AppHandle;

use crate::adb::discovery::AdbDiscovery;
use crate::adb::parser::AdbParser;
use crate::adb::types::{
    AdbConnectionStatus, AdbDevice, AdbDeviceState, AdbExecutable, AdbSettings, AdbState,
    AdbVersion,
};
use crate::apps::actions::AppActionRunner;
use crate::apps::list::AppListReader;
use crate::apps::types::{AppFilter, AppSort, InstalledApp};
use crate::compat::capabilities::DeviceCapabilities;
use crate::errors::AppError;
use crate::files::actions::{detect_root, FileActionRunner};
use crate::files::browser::{is_allowed, FileBrowser};
use crate::files::transfer::FileTransfer;
use crate::files::types::{FileContent, FileEntry, FileManagerState};
use crate::utils::command_runner::{CommandOutput, CommandRunner};
use crate::utils::retry::RetryPolicy;

pub struct AdbClient {
    runner: CommandRunner,
    retry_policy: RetryPolicy,
}

impl AdbClient {
    pub fn new() -> Self {
        Self {
            runner: CommandRunner::new(Duration::from_secs(60)),
            retry_policy: RetryPolicy::new(2, Duration::from_millis(250)),
        }
    }

    pub async fn state(&self, app: &AppHandle) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        self.state_for_executable(app, executable).await
    }

    /// Connect to a wireless device by `host:port` (e.g. `192.168.1.10:5555`).
    ///
    /// `adb connect` exits non-zero on failure (unreachable host, already
    /// connected, auth rejected) with a human-readable message on stdout, so
    /// we surface that message directly instead of a generic error.
    pub async fn connect(&self, app: &AppHandle, host_port: &str) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        let connect_args: Vec<String> = vec!["connect".to_string(), host_port.to_string()];

        let output: CommandOutput = self
            .runner
            .run_allow_failure(&executable.path, &connect_args)
            .await?;

        if output.status_code != Some(0) {
            let detail: String = out_text(&output);
            return Err(AppError::AdbCommandFailed {
                message: format!("Could not connect to {host_port}. {detail}"),
                context: crate::errors::CommandContext {
                    program: executable.path.clone(),
                    args: connect_args.clone(),
                },
                status_code: output.status_code,
                stdout: output.stdout.clone(),
                stderr: output.stderr.clone(),
            });
        }

        // `adb connect` may print "connected to …" but the device still needs
        // a moment to become visible; poll the device list until the target
        // appears (a few quick attempts) so the returned state is not an
        // empty `NoDevice` snapshot.
        let target: String = host_port.to_string();
        let mut attempts: u8 = 0;
        while attempts < 12 {
            let devices: Vec<AdbDevice> = self.devices(&executable).await?;

            if devices.iter().any(|device| device.serial_number == target) {
                break;
            }

            attempts += 1;
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        }

        self.state_for_executable(app, executable).await
    }

    /// Pair with a wireless device using its 6-digit pairing code.
    pub async fn pair(
        &self,
        app: &AppHandle,
        host_port: &str,
        pairing_code: &str,
    ) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        let pair_args: Vec<String> = vec![
            "pair".to_string(),
            host_port.to_string(),
            pairing_code.to_string(),
        ];

        let output: CommandOutput = self
            .runner
            .run_allow_failure(&executable.path, &pair_args)
            .await?;

        if output.status_code != Some(0) {
            let detail = out_text(&output);
            return Err(AppError::AdbCommandFailed {
                message: format!("Pairing with {host_port} failed. {detail}"),
                context: crate::errors::CommandContext {
                    program: executable.path.clone(),
                    args: pair_args.clone(),
                },
                status_code: output.status_code,
                stdout: output.stdout.clone(),
                stderr: output.stderr.clone(),
            });
        }

        self.state_for_executable(app, executable).await
    }

    pub async fn reconnect(&self, app: &AppHandle) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        let reconnect_args: Vec<String> = vec!["reconnect".to_string()];

        self.retry_policy
            .run(|| self.runner.run(&executable.path, &reconnect_args))
            .await?;

        self.state_for_executable(app, executable).await
    }

    pub fn settings(&self, app: &AppHandle) -> Result<AdbSettings, AppError> {
        AdbDiscovery::load_settings(app)
    }

    pub fn command_runner(&self) -> &CommandRunner {
        &self.runner
    }

    pub async fn set_active_device(
        &self,
        app: &AppHandle,
        serial: &str,
    ) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        let devices: Vec<AdbDevice> = self.devices(&executable).await?;

        if !devices.iter().any(|device| device.serial_number == serial) {
            return Err(AppError::Parse {
                message: format!(
                    "The device '{serial}' was not found among connected USB and wireless devices."
                ),
                command_output: String::new(),
            });
        }

        let mut settings: AdbSettings = AdbDiscovery::load_settings(app)?;
        settings.selected_device_serial = Some(serial.to_string());
        AdbDiscovery::save_settings(app, &settings)?;

        self.state_for_executable(app, executable).await
    }

    pub async fn set_custom_path(&self, app: &AppHandle, path: &str) -> Result<AdbState, AppError> {
        AdbDiscovery::set_custom_path(app, path)?;
        self.state(app).await
    }

    pub async fn clear_custom_path(&self, app: &AppHandle) -> Result<AdbState, AppError> {
        AdbDiscovery::clear_custom_path(app)?;
        self.state(app).await
    }

    async fn state_for_executable(
        &self,
        app: &AppHandle,
        executable: AdbExecutable,
    ) -> Result<AdbState, AppError> {
        let version: AdbVersion = self.version(&executable).await?;
        let devices: Vec<AdbDevice> = self.devices(&executable).await?;
        let preferred_serial: Option<String> = AdbDiscovery::load_settings(app)
            .ok()
            .and_then(|settings| settings.selected_device_serial)
            .filter(|serial| devices.iter().any(|device| &device.serial_number == serial));
        let selected_device: Option<AdbDevice> =
            Self::select_device(&devices, preferred_serial.as_deref());
        let status: AdbConnectionStatus = Self::connection_status(&devices);
        let message: String = Self::status_message(&status);

        Ok(AdbState {
            executable: Some(executable),
            version: Some(version),
            devices,
            selected_device,
            status,
            message,
        })
    }

    async fn version(&self, executable: &AdbExecutable) -> Result<AdbVersion, AppError> {
        let args: Vec<String> = vec!["version".to_string()];
        let output: CommandOutput = self.runner.run(&executable.path, &args).await?;

        AdbParser::parse_version(&output.stdout)
    }

    async fn devices(&self, executable: &AdbExecutable) -> Result<Vec<AdbDevice>, AppError> {
        let args: Vec<String> = vec!["devices".to_string(), "-l".to_string()];
        let output: CommandOutput = self.runner.run(&executable.path, &args).await?;

        AdbParser::parse_devices(&output.stdout)
    }

    fn select_device(devices: &[AdbDevice], preferred_serial: Option<&str>) -> Option<AdbDevice> {
        if let Some(serial) = preferred_serial {
            if let Some(device) = devices
                .iter()
                .find(|device| device.serial_number == serial)
                .filter(|device| device.state == AdbDeviceState::Connected)
            {
                return Some(device.clone());
            }
        }

        devices
            .iter()
            .find(|device| device.state == AdbDeviceState::Connected)
            .cloned()
            .or_else(|| devices.first().cloned())
    }

    fn connection_status(devices: &[AdbDevice]) -> AdbConnectionStatus {
        let connected_physical_count: usize = Self::physical_connected_count(devices);

        if connected_physical_count > 1 {
            return AdbConnectionStatus::MultipleDevices;
        }

        if connected_physical_count == 1 {
            return AdbConnectionStatus::Connected;
        }

        if devices
            .iter()
            .any(|device| device.state == AdbDeviceState::Unauthorized)
        {
            return AdbConnectionStatus::Unauthorized;
        }

        if devices
            .iter()
            .any(|device| device.state == AdbDeviceState::Offline)
        {
            return AdbConnectionStatus::Offline;
        }

        AdbConnectionStatus::NoDevice
    }

    /// A single physical device may expose multiple ADB connections (e.g. IP:port and an
    /// mDNS-style `adb-<serial>._adb-tls-connect._tcp` entry with the same model/device).
    /// Count only unique physical devices based on their model + device identity.
    fn physical_connected_count(devices: &[AdbDevice]) -> usize {
        let mut identities: HashSet<String> = HashSet::new();

        for device in devices
            .iter()
            .filter(|device| device.state == AdbDeviceState::Connected)
        {
            match Self::device_identity(device) {
                Some(identity) => {
                    identities.insert(identity);
                }
                None => {
                    identities.insert(device.serial_number.clone());
                }
            }
        }

        identities.len()
    }

    /// Extracts a stable `model:device` identity from the device description when available.
    fn device_identity(device: &AdbDevice) -> Option<String> {
        let description: &str = device.description.as_deref()?;
        let model: Option<&str> = Self::find_field(&description, "model");
        let device_name: Option<&str> = Self::find_field(&description, "device");

        match (model, device_name) {
            (Some(model), Some(device_name)) => Some(format!("{model}:{device_name}")),
            _ => None,
        }
    }

    fn find_field<'a>(description: &'a str, key: &str) -> Option<&'a str> {
        let prefix: String = format!("{key}:");
        description.split_whitespace().find_map(|token: &str| {
            let value: &str = token.strip_prefix(&prefix)?;
            if value.is_empty() {
                None
            } else {
                Some(value)
            }
        })
    }

    fn status_message(status: &AdbConnectionStatus) -> String {
        match status {
            AdbConnectionStatus::AdbNotFound => {
                "ADB could not be found. Set a custom ADB executable path.".to_string()
            }
            AdbConnectionStatus::NoDevice => "No Android device is connected over ADB.".to_string(),
            AdbConnectionStatus::Connected => "One Android device is connected.".to_string(),
            AdbConnectionStatus::Unauthorized => {
                "The connected Android device has not authorized this computer.".to_string()
            }
            AdbConnectionStatus::Offline => {
                "The connected Android device is currently offline.".to_string()
            }
            AdbConnectionStatus::MultipleDevices => {
                "Multiple Android devices are connected. Version 1.0 supports one active device."
                    .to_string()
            }
        }
    }

    async fn resolve_target(
        &self,
        app: &AppHandle,
    ) -> Result<(AdbExecutable, AdbDevice), AppError> {
        let adb_state: AdbState = self.state(app).await?;

        let executable: AdbExecutable = adb_state.executable.ok_or_else(|| AppError::Parse {
            message: "ADB executable was missing from the connected state.".to_string(),
            command_output: String::new(),
        })?;

        let device: AdbDevice = adb_state.selected_device.ok_or_else(|| AppError::Parse {
            message: "Connected ADB state did not include an active device.".to_string(),
            command_output: String::new(),
        })?;

        if device.state != AdbDeviceState::Connected {
            return Err(AppError::Parse {
                message: "The selected Android device is not in a connected state.".to_string(),
                command_output: String::new(),
            });
        }

        Ok((executable, device))
    }

    pub async fn list_installed_apps(
        &self,
        app: &AppHandle,
        filter: AppFilter,
        sort: AppSort,
    ) -> Result<Vec<InstalledApp>, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let reader: AppListReader = AppListReader::new(self.command_runner());

        reader.read(app, &executable, &device, &filter, &sort).await
    }

    pub async fn get_installed_app(
        &self,
        app: &AppHandle,
        package: String,
    ) -> Result<InstalledApp, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let reader: AppListReader = AppListReader::new(self.command_runner());

        reader
            .read_detail(app, &executable, &device, &package)
            .await
    }

    pub async fn set_app_enabled(
        &self,
        app: &AppHandle,
        package: String,
        enabled: bool,
    ) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner
            .set_enabled(app, &executable, &device, &package, enabled)
            .await
    }

    pub async fn force_stop_app(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.force_stop(app, &executable, &device, &package).await
    }

    pub async fn clear_app_cache(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner
            .clear_cache(app, &executable, &device, &package)
            .await
    }

    pub async fn clear_app_data(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.clear_data(app, &executable, &device, &package).await
    }

    pub async fn uninstall_app(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.uninstall(app, &executable, &device, &package).await
    }

    pub async fn file_manager_state(&self, app: &AppHandle) -> Result<FileManagerState, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let capabilities: DeviceCapabilities =
            DeviceCapabilities::detect(self.command_runner(), &executable, &device).await?;

        Ok(FileManagerState {
            root_available: capabilities.root_available,
            roots: capabilities.storage_roots,
        })
    }

    pub async fn list_directory(
        &self,
        app: &AppHandle,
        path: String,
    ) -> Result<Vec<FileEntry>, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool = detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&path, root_available) {
            return Err(AppError::Parse {
                message: "This location is not accessible without root access.".to_string(),
                command_output: String::new(),
            });
        }

        let browser: FileBrowser = FileBrowser::new(self.command_runner());
        browser.list_directory(&executable, &device, &path).await
    }

    pub async fn create_directory(&self, app: &AppHandle, path: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool = detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&path, root_available) {
            return Err(AppError::Parse {
                message:
                    "Cannot create directories outside accessible storage without root access."
                        .to_string(),
                command_output: String::new(),
            });
        }

        let runner: FileActionRunner = FileActionRunner::new(self.command_runner());
        runner
            .create_directory(app, &executable, &device, &path)
            .await
    }

    pub async fn delete_path(&self, app: &AppHandle, path: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool = detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&path, root_available) {
            return Err(AppError::Parse {
                message: "Cannot delete outside accessible storage without root access."
                    .to_string(),
                command_output: String::new(),
            });
        }

        let runner: FileActionRunner = FileActionRunner::new(self.command_runner());
        runner.delete_path(app, &executable, &device, &path).await
    }

    pub async fn upload_file(
        &self,
        app: &AppHandle,
        device_dir: String,
        filename: String,
        data_base64: String,
    ) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool = detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&device_dir, root_available) {
            return Err(AppError::Parse {
                message: "Cannot upload outside accessible storage without root access."
                    .to_string(),
                command_output: String::new(),
            });
        }

        let transfer: FileTransfer = FileTransfer::new(self.command_runner());
        transfer
            .upload_file(
                app,
                &executable,
                &device,
                &device_dir,
                &filename,
                &data_base64,
            )
            .await
    }

    pub async fn download_file(
        &self,
        app: &AppHandle,
        device_path: String,
    ) -> Result<FileContent, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool = detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&device_path, root_available) {
            return Err(AppError::Parse {
                message: "Cannot download outside accessible storage without root access."
                    .to_string(),
                command_output: String::new(),
            });
        }

        let transfer: FileTransfer = FileTransfer::new(self.command_runner());
        transfer
            .download_file(app, &executable, &device, &device_path)
            .await
    }

    /// Detect the connected device's Android version and runtime capabilities
    /// (root, supported commands, IMEI readability, storage roots).
    ///
    /// Only valid while a device is connected; callers should invoke this once
    /// per connection and cache the result on the frontend.
    pub async fn device_capabilities(
        &self,
        app: &AppHandle,
    ) -> Result<DeviceCapabilities, AppError> {
        let (executable, device) = self.resolve_target(app).await?;

        DeviceCapabilities::detect(self.command_runner(), &executable, &device).await
    }
}

impl Default for AdbClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adb::types::AdbConnectionStatus;

    fn device(serial: &str, description: Option<&str>, state: AdbDeviceState) -> AdbDevice {
        AdbDevice {
            serial_number: serial.to_string(),
            state,
            description: description.map(ToString::to_string),
        }
    }

    const IDENTITY: &str = "product:X model:AC2001 device:Nord transport_id:1";

    #[test]
    fn single_connected_device_yields_connected() {
        let devices: Vec<AdbDevice> = vec![device(
            "serial-1",
            Some(IDENTITY),
            AdbDeviceState::Connected,
        )];
        assert_eq!(
            AdbClient::connection_status(&devices),
            AdbConnectionStatus::Connected
        );
    }

    #[test]
    fn same_physical_device_through_multiple_adb_entries_yields_connected() {
        let devices: Vec<AdbDevice> = vec![
            device(
                "192.168.1.97:41595",
                Some(IDENTITY),
                AdbDeviceState::Connected,
            ),
            device("adb-abc._tcp", Some(IDENTITY), AdbDeviceState::Connected),
        ];
        assert_eq!(
            AdbClient::connection_status(&devices),
            AdbConnectionStatus::Connected
        );
    }

    #[test]
    fn two_distinct_physical_devices_yield_multiple_devices() {
        let devices: Vec<AdbDevice> = vec![
            device(
                "serial-a",
                Some("product:P1 model:M1 device:D1"),
                AdbDeviceState::Connected,
            ),
            device(
                "serial-b",
                Some("product:P2 model:M2 device:D2"),
                AdbDeviceState::Connected,
            ),
        ];
        assert_eq!(
            AdbClient::connection_status(&devices),
            AdbConnectionStatus::MultipleDevices
        );
    }

    #[test]
    fn offline_entry_without_model_uses_serial_identity() {
        let devices: Vec<AdbDevice> = vec![
            device(
                "offline-serial",
                Some("product:P model:M device:D"),
                AdbDeviceState::Offline,
            ),
            device("live-serial", Some(IDENTITY), AdbDeviceState::Connected),
        ];
        assert_eq!(
            AdbClient::connection_status(&devices),
            AdbConnectionStatus::Connected
        );
    }
}

/// Combine stdout then stderr into a single trimmed string for error messages.
fn out_text(output: &CommandOutput) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !output.stdout.trim().is_empty() {
        parts.push(output.stdout.trim().to_string());
    }
    if !output.stderr.trim().is_empty() {
        parts.push(output.stderr.trim().to_string());
    }
    parts.join(" / ")
}
