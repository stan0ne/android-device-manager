use crate::adb::shell::{shell_command, shell_quote};
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::errors::AppError;
use crate::files::types::{FileNotify, FileProgress};
use crate::utils::command_runner::CommandRunner;
use tauri::Emitter;

pub struct FileActionRunner<'a> {
    runner: &'a CommandRunner,
}

impl<'a> FileActionRunner<'a> {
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

    pub async fn create_directory(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        path: &str,
    ) -> Result<(), AppError> {
        self.run_shell(
            executable,
            device,
            &format!("mkdir -p {}", shell_quote(path)),
        )
        .await?;
        notify(app, "success", &format!("Created {path}"));
        Ok(())
    }

    pub async fn delete_path(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        path: &str,
    ) -> Result<(), AppError> {
        // `rm -rf` removes both files and directories. The frontend restricts
        // deletes to accessible storage when the device is not rooted.
        self.run_shell(executable, device, &format!("rm -rf {}", shell_quote(path)))
            .await?;
        notify(app, "success", &format!("Deleted {path}"));
        Ok(())
    }
}

/// Detect whether the device has root access.
pub async fn detect_root(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
) -> bool {
    let args: Vec<String> = shell_command(&device.serial_number, "su -c id -u");
    let output = match runner.run_allow_failure(&executable.path, &args).await {
        Ok(value) => value,
        Err(_) => return false,
    };

    output.status_code == Some(0) && output.stdout.trim() == "0"
}

fn notify(app: &tauri::AppHandle, level: &str, message: &str) {
    let _ = app.emit(
        "files://notify",
        FileNotify {
            level: level.to_string(),
            message: message.to_string(),
        },
    );
}

#[allow(dead_code)]
fn emit_progress(app: &tauri::AppHandle, phase: &str, current: u32, total: u32) {
    let _ = app.emit(
        "files://progress",
        FileProgress {
            phase: phase.to_string(),
            current,
            total,
            done: false,
        },
    );
}

#[allow(dead_code)]
fn finish_progress(app: &tauri::AppHandle) {
    let _ = app.emit(
        "files://progress",
        FileProgress {
            phase: "Ready".to_string(),
            current: 1,
            total: 1,
            done: true,
        },
    );
}
