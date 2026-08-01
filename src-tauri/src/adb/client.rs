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
        self.state_for_executable(executable).await
    }

    pub async fn reconnect(&self, app: &AppHandle) -> Result<AdbState, AppError> {
        let executable: AdbExecutable = AdbDiscovery::resolve(app)?;
        let reconnect_args: Vec<String> = vec!["reconnect".to_string()];

        self.retry_policy
            .run(|| self.runner.run(&executable.path, &reconnect_args))
            .await?;

        self.state_for_executable(executable).await
    }

    pub fn settings(&self, app: &AppHandle) -> Result<AdbSettings, AppError> {
        AdbDiscovery::load_settings(app)
    }

    pub fn command_runner(&self) -> &CommandRunner {
        &self.runner
    }

    pub async fn set_custom_path(&self, app: &AppHandle, path: &str) -> Result<AdbState, AppError> {
        AdbDiscovery::set_custom_path(app, path)?;
        self.state(app).await
    }

    pub async fn clear_custom_path(&self, app: &AppHandle) -> Result<AdbState, AppError> {
        AdbDiscovery::clear_custom_path(app)?;
        self.state(app).await
    }

    async fn state_for_executable(&self, executable: AdbExecutable) -> Result<AdbState, AppError> {
        let version: AdbVersion = self.version(&executable).await?;
        let devices: Vec<AdbDevice> = self.devices(&executable).await?;
        let selected_device: Option<AdbDevice> = Self::select_device(&devices);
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

    fn select_device(devices: &[AdbDevice]) -> Option<AdbDevice> {
        devices
            .iter()
            .find(|device| device.state == AdbDeviceState::Connected)
            .cloned()
            .or_else(|| devices.first().cloned())
    }

    fn connection_status(devices: &[AdbDevice]) -> AdbConnectionStatus {
        let connected_count: usize = devices
            .iter()
            .filter(|device| device.state == AdbDeviceState::Connected)
            .count();

        if connected_count > 1 {
            return AdbConnectionStatus::MultipleDevices;
        }

        if connected_count == 1 {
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

    async fn resolve_target(&self, app: &AppHandle) -> Result<(AdbExecutable, AdbDevice), AppError> {
        let adb_state: AdbState = self.state(app).await?;

        if adb_state.status != AdbConnectionStatus::Connected {
            return Err(AppError::Parse {
                message: "No connected Android device is available for this operation.".to_string(),
                command_output: String::new(),
            });
        }

        let executable: AdbExecutable = adb_state.executable.ok_or_else(|| AppError::Parse {
            message: "ADB executable was missing from the connected state.".to_string(),
            command_output: String::new(),
        })?;
        let device: AdbDevice = adb_state.selected_device.ok_or_else(|| AppError::Parse {
            message: "Connected ADB state did not include an active device.".to_string(),
            command_output: String::new(),
        })?;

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

        reader.read_detail(app, &executable, &device, &package).await
    }

    pub async fn set_app_enabled(
        &self,
        app: &AppHandle,
        package: String,
        enabled: bool,
    ) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.set_enabled(app, &executable, &device, &package, enabled).await
    }

    pub async fn force_stop_app(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.force_stop(app, &executable, &device, &package).await
    }

    pub async fn clear_app_cache(&self, app: &AppHandle, package: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let runner: AppActionRunner = AppActionRunner::new(self.command_runner());

        runner.clear_cache(app, &executable, &device, &package).await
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

    pub async fn list_directory(&self, app: &AppHandle, path: String) -> Result<Vec<FileEntry>, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool =
            detect_root(self.command_runner(), &executable, &device).await;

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
        let root_available: bool =
            detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&path, root_available) {
            return Err(AppError::Parse {
                message: "Cannot create directories outside accessible storage without root access.".to_string(),
                command_output: String::new(),
            });
        }

        let runner: FileActionRunner = FileActionRunner::new(self.command_runner());
        runner.create_directory(app, &executable, &device, &path).await
    }

    pub async fn delete_path(&self, app: &AppHandle, path: String) -> Result<(), AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool =
            detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&path, root_available) {
            return Err(AppError::Parse {
                message: "Cannot delete outside accessible storage without root access.".to_string(),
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
        let root_available: bool =
            detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&device_dir, root_available) {
            return Err(AppError::Parse {
                message: "Cannot upload outside accessible storage without root access.".to_string(),
                command_output: String::new(),
            });
        }

        let transfer: FileTransfer = FileTransfer::new(self.command_runner());
        transfer
            .upload_file(app, &executable, &device, &device_dir, &filename, &data_base64)
            .await
    }

    pub async fn download_file(&self, app: &AppHandle, device_path: String) -> Result<FileContent, AppError> {
        let (executable, device) = self.resolve_target(app).await?;
        let root_available: bool =
            detect_root(self.command_runner(), &executable, &device).await;

        if !is_allowed(&device_path, root_available) {
            return Err(AppError::Parse {
                message: "Cannot download outside accessible storage without root access.".to_string(),
                command_output: String::new(),
            });
        }

        let transfer: FileTransfer = FileTransfer::new(self.command_runner());
        transfer.download_file(app, &executable, &device, &device_path).await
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
