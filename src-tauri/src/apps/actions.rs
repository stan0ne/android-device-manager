use tauri::Emitter;

use crate::adb::shell::{device_prefix, shell_command};
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::apps::parser::parse_pm_path;
use crate::apps::types::AppProgress;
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

    async fn shell_capture(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        command: &str,
    ) -> Result<String, AppError> {
        let args: Vec<String> = shell_command(&device.serial_number, command);
        let output = self.runner.run(&executable.path, &args).await?;
        Ok(output.stdout)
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

    pub async fn clear_cache(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        // `pm clear` removes the app's user data, which includes its cache.
        self.run_shell(executable, device, &format!("pm clear {package}"))
            .await?;
        notify(app, "success", &format!("Cleared data and cache for {package}"));
        Ok(())
    }

    pub async fn uninstall(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        let args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain(["uninstall".to_string(), package.to_string()])
            .collect();

        self.runner.run(&executable.path, &args).await?;
        notify(app, "success", &format!("Uninstalled {package}"));
        Ok(())
    }

    pub async fn reinstall(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<(), AppError> {
        notify(app, "info", &format!("Reinstalling {package}..."));
        emit_progress(app, "Resolving APK path", 0, 3);

        let path_output: String = self.shell_capture(executable, device, &format!("pm path {package}")).await?;
        let apk_path: String = parse_pm_path(&path_output).ok_or_else(|| AppError::Parse {
            message: format!("Could not resolve the APK path for {package}."),
            command_output: path_output,
        })?;

        emit_progress(app, "Pulling APK from device", 1, 3);
        let tmp_path: std::path::PathBuf =
            std::env::temp_dir().join(format!("android_app_wiz_{}.apk", sanitize(package)));

        let pull_args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain([
                "pull".to_string(),
                apk_path.clone(),
                tmp_path.to_string_lossy().to_string(),
            ])
            .collect();

        self.runner.run(&executable.path, &pull_args).await.map_err(|error| {
            AppError::Parse {
                message: format!("Could not pull the APK for {package}. System apps may require root."),
                command_output: error.to_string(),
            }
        })?;

        emit_progress(app, "Installing package", 2, 3);
        let install_args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain([
                "install".to_string(),
                "-r".to_string(),
                "-t".to_string(),
                tmp_path.to_string_lossy().to_string(),
            ])
            .collect();

        let result = self.runner.run(&executable.path, &install_args).await;
        let _ = std::fs::remove_file(&tmp_path);

        result?;

        emit_progress(app, "Ready", 3, 3);
        finish_progress(app);
        notify(app, "success", &format!("Reinstalled {package}"));
        Ok(())
    }
}

fn sanitize(package: &str) -> String {
    package.replace(['/', '\\', ':', ' '], "_")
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

fn emit_progress(app: &tauri::AppHandle, phase: &str, current: u32, total: u32) {
    let _ = app.emit(
        "apps-progress",
        AppProgress {
            phase: phase.to_string(),
            current,
            total,
            done: false,
        },
    );
}

fn finish_progress(app: &tauri::AppHandle) {
    let _ = app.emit(
        "apps-progress",
        AppProgress {
            phase: "Ready".to_string(),
            current: 1,
            total: 1,
            done: true,
        },
    );
}
