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
        let output = self
            .runner
            .run_allow_failure(&executable.path, &args)
            .await?;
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
            let version_context: String =
                android_version_context(self.runner, executable, device).await;
            return Err(AppError::AdbCommandFailed {
                message: format!("Failed to clear data for {package}.{version_context}",),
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
        self.run_shell(
            executable,
            device,
            &format!("pm uninstall --user 0 {package}"),
        )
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

/// Build a short version context suffix ("on Android X (API N)") for command
/// failure messages. Runs one `getprop`; on any failure returns an empty
/// string so error reporting stays graceful.
async fn android_version_context(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
) -> String {
    let args: Vec<String> =
        shell_command(&device.serial_number, "getprop ro.build.version.release");
    let release_output = match runner.run_allow_failure(&executable.path, &args).await {
        Ok(output) => output.stdout.trim().to_string(),
        Err(_) => return String::new(),
    };

    let api_args: Vec<String> =
        shell_command(&device.serial_number, "getprop ro.build.version.sdk");
    let api_output = match runner.run_allow_failure(&executable.path, &api_args).await {
        Ok(output) => output.stdout.trim().to_string(),
        Err(_) => return String::new(),
    };

    if release_output.is_empty() && api_output.is_empty() {
        return String::new();
    }

    format_version_context(&release_output, &api_output).unwrap_or_default()
}

/// Compose the " This may be caused by Android <release> (API <level>)"
/// suffix. Returns `None` when no version info is available.
fn format_version_context(release: &str, api: &str) -> Option<String> {
    if release.is_empty() && api.is_empty() {
        return None;
    }

    let version: String = if api.is_empty() {
        release.to_string()
    } else if release.is_empty() {
        format!("API {api}")
    } else {
        format!("{release} (API {api})")
    };

    Some(format!(
        " This may be caused by Android {version} behavior."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_context_formats_release_and_api() {
        let context: String = format_version_context("13", "33").expect("context");
        assert_eq!(
            context,
            " This may be caused by Android 13 (API 33) behavior."
        );
    }

    #[test]
    fn version_context_falls_back_to_api_only() {
        let context: String = format_version_context("", "24").expect("context");
        assert_eq!(context, " This may be caused by Android API 24 behavior.");
    }

    #[test]
    fn version_context_none_when_no_info() {
        assert!(format_version_context("", "").is_none());
    }
}
