use crate::adb::shell::device_prefix;
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::errors::AppError;
use crate::files::types::{FileContent, FileNotify, FileProgress};
use crate::utils::command_runner::CommandRunner;
use base64::Engine;
use tauri::Emitter;

pub struct FileTransfer<'a> {
    runner: &'a CommandRunner,
}

impl<'a> FileTransfer<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    pub async fn download_file(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        device_path: &str,
    ) -> Result<FileContent, AppError> {
        emit_progress(app, "Pulling file", 0, 2);

        let name: String = device_path.rsplit('/').next().unwrap_or("file").to_string();
        let tmp_path: std::path::PathBuf =
            std::env::temp_dir().join(format!("android_file_wiz_{}", sanitize(&name)));

        let pull_args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain([
                "pull".to_string(),
                device_path.to_string(),
                tmp_path.to_string_lossy().to_string(),
            ])
            .collect();

        let result = self
            .runner
            .run_allow_failure(&executable.path, &pull_args)
            .await;
        if let Err(error) = result {
            return Err(error);
        } else if let Ok(output) = &result {
            if output.status_code != Some(0) {
                let combined: String = format!("{}\n{}", output.stdout, output.stderr);
                return Err(AppError::AdbCommandFailed {
                    message: pull_error_message(device_path, &combined),
                    context: crate::errors::CommandContext {
                        program: executable.path.clone(),
                        args: pull_args.clone(),
                    },
                    status_code: output.status_code,
                    stdout: output.stdout.clone(),
                    stderr: output.stderr.clone(),
                });
            }
        }

        let bytes: Vec<u8> = std::fs::read(&tmp_path).map_err(|error| AppError::Parse {
            message: format!("Could not read the downloaded file {}.", tmp_path.display()),
            command_output: error.to_string(),
        })?;
        let _ = std::fs::remove_file(&tmp_path);

        let data_base64: String = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let mime_type: String = guess_mime(&name);

        emit_progress(app, "Ready", 2, 2);
        finish_progress(app);
        notify(app, "success", &format!("Downloaded {name}"));

        Ok(FileContent {
            name,
            data_base64,
            mime_type,
        })
    }

    pub async fn upload_file(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        device_dir: &str,
        filename: &str,
        data_base64: &str,
    ) -> Result<(), AppError> {
        notify(app, "info", &format!("Uploading {filename}..."));
        emit_progress(app, "Decoding data", 0, 3);

        let bytes: Vec<u8> = base64::engine::general_purpose::STANDARD
            .decode(data_base64.trim())
            .map_err(|error| AppError::Parse {
                message: "The uploaded file data was not valid base64.".to_string(),
                command_output: error.to_string(),
            })?;

        let tmp_path: std::path::PathBuf =
            std::env::temp_dir().join(format!("android_file_wiz_{}", sanitize(filename)));
        std::fs::write(&tmp_path, &bytes).map_err(|error| AppError::Parse {
            message: format!("Could not prepare {filename} for upload."),
            command_output: error.to_string(),
        })?;

        emit_progress(app, "Pushing file", 1, 3);
        let destination: String = format!("{}/{}", device_dir.trim_end_matches('/'), filename);
        let push_args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain([
                "push".to_string(),
                tmp_path.to_string_lossy().to_string(),
                destination.clone(),
            ])
            .collect();

        let result = self
            .runner
            .run_allow_failure(&executable.path, &push_args)
            .await;
        let _ = std::fs::remove_file(&tmp_path);

        match result {
            Ok(output) if output.status_code == Some(0) => {
                emit_progress(app, "Ready", 3, 3);
                finish_progress(app);
                notify(app, "success", &format!("Uploaded {filename}"));
                Ok(())
            }
            Ok(output) => {
                let combined: String = format!("{}\n{}", output.stdout, output.stderr);
                Err(AppError::AdbCommandFailed {
                    message: push_error_message(&destination, &combined),
                    context: crate::errors::CommandContext {
                        program: executable.path.clone(),
                        args: push_args.clone(),
                    },
                    status_code: output.status_code,
                    stdout: output.stdout,
                    stderr: output.stderr,
                })
            }
            Err(error) => Err(error),
        }
    }
}

fn sanitize(name: &str) -> String {
    name.replace(['/', '\\', ':', ' '], "_")
}

/// Build a user-facing pull error message, hinting at permission-restricted
/// partitions (API 31+ `/product`, system dirs) when the ADB output matches.
fn pull_error_message(device_path: &str, combined: &str) -> String {
    if combined.contains("Permission denied") || combined.contains("permission denied") {
        format!(
            "Could not download {device_path}: access is restricted on this Android version. Pulling from system-protected partitions may require root access."
        )
    } else if combined.contains("does not exist") || combined.contains("No such file") {
        format!("Could not download {device_path}: the file does not exist on the device.")
    } else {
        format!("Could not download {device_path}.")
    }
}

/// Build a user-facing push error message, hinting at read-only partitions
/// (`/product`, `/system`) that block writes for the shell user.
fn push_error_message(destination: &str, combined: &str) -> String {
    if combined.contains("Permission denied") || combined.contains("permission denied") {
        format!(
            "Could not upload to {destination}: the destination is not writable on this Android version. Pushing to system-protected partitions may require root access."
        )
    } else if combined.contains("Read-only file system")
        || combined.contains("read-only file system")
    {
        format!("Could not upload to {destination}: the destination is a read-only filesystem.")
    } else if combined.contains("No space left") {
        format!("Could not upload to {destination}: the device storage is full.")
    } else {
        format!("Could not upload to {destination}.")
    }
}

fn guess_mime(name: &str) -> String {
    let lower: String = name.to_lowercase();

    if lower.ends_with(".apk") {
        "application/vnd.android.package-archive"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".txt") {
        "text/plain"
    } else if lower.ends_with(".json") {
        "application/json"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else if lower.ends_with(".mp3") {
        "audio/mpeg"
    } else if lower.ends_with(".mp4") {
        "video/mp4"
    } else {
        "application/octet-stream"
    }
    .to_string()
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
