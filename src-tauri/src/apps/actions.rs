use tauri::Emitter;

use crate::adb::shell::shell_command;
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::compat::capabilities::DeviceCapabilities;
use crate::errors::AppError;
use crate::utils::command_runner::CommandRunner;

pub struct AppActionRunner<'a> {
    runner: &'a CommandRunner,
}

impl<'a> AppActionRunner<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    async fn run_shell(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        command: &str,
    ) -> Result<(), AppError> {
        let args: Vec<String> = shell_command(&device.serial_number, command);
        self.runner.run(&executable.path, &args).await?;
        Ok(())
    }

    async fn run_pm_clear(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
        flag: &str,
    ) -> Result<(), AppError> {
        let command: String = if flag.is_empty() {
            format!("pm clear {package}")
        } else {
            format!("pm clear {flag} {package}")
        };
        let args: Vec<String> = shell_command(&device.serial_number, &command);
        let output = self.runner.run_allow_failure(&executable.path, &args).await?;
        let combined = format!("{}\n{}", output.stdout, output.stderr);

        if combined.contains("SecurityException") || combined.contains("Security exception") {
            return Err(AppError::AdbCommandFailed {
                message: format!("MIUI blocks this action: shell user lacks CLEAR_APP_USER_DATA permission for {package}"),
                context: crate::errors::CommandContext {
                    program: executable.path.clone(),
                    args: args.clone(),
                },
                status_code: output.status_code,
                stdout: output.stdout,
                stderr: output.stderr,
            });
        }

        if output.status_code != Some(0) {
            return Err(AppError::AdbCommandFailed {
                message: format!("Failed to clear data for {package}"),
                context: crate::errors::CommandContext {
                    program: executable.path.clone(),
                    args: args.clone(),
                },
                status_code: output.status_code,
                stdout: output.stdout,
                stderr: output.stderr,
            });
        }

        Ok(())
    }

    pub async fn set_enabled(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
        enabled: bool,
    ) -> Result<(), AppError> {
        let command: String = if enabled {
            format!("pm enable --user 0 {package}")
        } else {
            format!("pm disable-user --user 0 {package}")
        };

        self.run_shell(executable, device, &command).await?;
        notify(
            app,
            "success",
            &format!(
                "{} {}",
                if enabled { "Enabled" } else { "Disabled" },
                package
            ),
        );
        Ok(())
    }

    pub async fn force_stop(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        self.run_shell(executable, device, &format!("am force-stop {package}"))
            .await?;
        notify(app, "success", &format!("Force stopped {package}"));
        Ok(())
    }

    pub async fn clear_data(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        self.run_pm_clear(executable, device, package, "").await?;
        notify(app, "success", &format!("Cleared all data for {package}"));
        Ok(())
    }

    pub async fn clear_cache(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        let capabilities: DeviceCapabilities =
            DeviceCapabilities::detect(self.runner, executable, device).await?;

        if capabilities.supports_cache_only_clear {
            self.run_pm_clear(executable, device, package, "--cache-only")
                .await?;
            notify(app, "success", &format!("Cleared cache for {package}"));
            return Ok(());
        }

        if capabilities.root_available {
            // Safe alternative when `pm clear --cache-only` is unavailable:
            // remove only the cache directory (never the whole data dir).
            let command: String = format!("su -c rm -rf /data/data/{package}/cache");
            self.run_shell(executable, device, &command).await?;
            notify(app, "success", &format!("Cleared cache for {package}"));
            return Ok(());
        }

        Err(AppError::AdbCommandFailed {
            message: format!(
                "Cache clearing is not supported on this device (pm clear --cache-only unavailable and no root access)."
            ),
            context: crate::errors::CommandContext {
                program: executable.path.clone(),
                args: shell_command(
                    &device.serial_number,
                    &format!("pm clear --cache-only {package}"),
                ),
            },
            status_code: None,
            stdout: String::new(),
            stderr: String::new(),
        })
    }

    pub async fn uninstall(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        self.run_shell(executable, device, &format!("pm uninstall --user 0 {package}"))
            .await?;
        notify(app, "success", &format!("Uninstalled {package}"));
        Ok(())
    }
}

fn notify(app: &tauri::AppHandle, level: &str, message: &str) {
    let _ = app.emit(
        "apps-notify",
        crate::apps::types::AppNotify {
            level: level.to_string(),
            message: message.to_string(),
        },
    );
}


