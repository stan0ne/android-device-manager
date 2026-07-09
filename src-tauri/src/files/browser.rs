use crate::adb::shell::shell_command;
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::files::parser::parse_ls_output;
use crate::files::types::FileEntry;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

pub struct FileBrowser<'a> {
    runner: &'a CommandRunner,
}

impl<'a> FileBrowser<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    async fn shell(&self, executable: &AdbExecutable, device: &AdbDevice, command: &str) -> Result<String, crate::errors::AppError> {
        let args: Vec<String> = shell_command(&device.serial_number, command);
        let output: CommandOutput = self.runner.run(&executable.path, &args).await?;
        Ok(output.stdout)
    }

    /// List the contents of a directory on the device.
    pub async fn list_directory(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        path: &str,
    ) -> Result<Vec<FileEntry>, crate::errors::AppError> {
        let output: String = self.shell(executable, device, &format!("ls -laL {path}")).await?;
        let mut entries: Vec<FileEntry> = parse_ls_output(&output);

        for entry in &mut entries {
            entry.path = join_path(path, &entry.name);
        }

        entries.sort_by(|a, b| {
            (b.is_dir, a.name.to_lowercase()).cmp(&(a.is_dir, b.name.to_lowercase()))
        });

        Ok(entries)
    }
}

/// Accessible storage roots for the current privilege level.
pub fn roots(root_available: bool) -> Vec<String> {
    let mut result: Vec<String> = vec!["/sdcard".to_string(), "/storage/emulated/0".to_string()];

    if root_available {
        result.push("/".to_string());
        result.push("/system".to_string());
        result.push("/data".to_string());
        result.push("/vendor".to_string());
    }

    result
}

/// Whether a path may be browsed/mutated without root access.
pub fn is_allowed(path: &str, root_available: bool) -> bool {
    if root_available {
        return true;
    }

    path == "/sdcard"
        || path == "/storage/emulated/0"
        || path.starts_with("/sdcard/")
        || path.starts_with("/storage/emulated/0/")
}

fn join_path(dir: &str, name: &str) -> String {
    if dir == "/" {
        format!("/{name}")
    } else {
        format!("{}/{}", dir.trim_end_matches('/'), name)
    }
}
