use std::time::Duration;

use tauri::AppHandle;

use crate::adb::discovery::AdbDiscovery;
use crate::adb::parser::AdbParser;
use crate::adb::types::{
    AdbConnectionStatus, AdbDevice, AdbDeviceState, AdbExecutable, AdbSettings, AdbState,
    AdbVersion,
};
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};
use crate::utils::retry::RetryPolicy;

pub struct AdbClient {
    runner: CommandRunner,
    retry_policy: RetryPolicy,
}

impl AdbClient {
    pub fn new() -> Self {
        Self {
            runner: CommandRunner::new(Duration::from_secs(10)),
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
}

impl Default for AdbClient {
    fn default() -> Self {
        Self::new()
    }
}
