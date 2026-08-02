use crate::adb::shell::{shell_command, shell_quote};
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

    async fn shell(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        command: &str,
    ) -> Result<String, crate::errors::AppError> {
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
        let output: String = self
            .shell(
                executable,
                device,
                &format!("ls -laL {}", shell_quote(path)),
            )
            .await?;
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
///
/// Rootless access covers the primary shared storage (`/sdcard` and
/// `/storage/emulated/0`) plus any `/storage/<id>` or `/mnt/<id>` mount point
/// that `mount` reported (secondary users, adoptable SD, OTG). Mutating `/`
/// and the system partitions always requires root.
pub fn is_allowed(path: &str, root_available: bool) -> bool {
    if root_available {
        return true;
    }

    path == "/sdcard"
        || path == "/storage/emulated/0"
        || path.starts_with("/sdcard/")
        || path.starts_with("/storage/emulated/0/")
        || is_user_mount(path)
}

/// `mount` reports removable/adoptable storage under `/storage/<id>` (e.g.
/// `/storage/1234-5678` for an OTG drive) and `/mnt/media_rw/<id>`. These mount
/// points are user-accessible without root, so treat them and their descendants
/// as allowed. Internal/virtual mounts (`/storage/self/*`, `/mnt/runtime/*`)
/// are excluded.
fn is_user_mount(path: &str) -> bool {
    let trimmed: &str = path.trim_matches('/');
    let mut segments = trimmed.split('/');

    match (segments.next(), segments.next(), segments.next()) {
        // /storage/emulated/<id>/...
        (Some("storage"), Some("emulated"), Some(_)) => true,
        // /storage/<id>/... (id != emulated/self/0)
        (Some("storage"), Some(id), _) => id != "emulated" && id != "self" && id != "0",
        // /mnt/media_rw/<id>/...
        (Some("mnt"), Some("media_rw"), Some(_)) => true,
        _ => false,
    }
}

fn join_path(dir: &str, name: &str) -> String {
    if dir == "/" {
        format!("/{name}")
    } else {
        format!("{}/{}", dir.trim_end_matches('/'), name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rootless_allows_primary_storage_only() {
        assert!(is_allowed("/sdcard", false));
        assert!(is_allowed("/sdcard/DCIM", false));
        assert!(is_allowed("/storage/emulated/0", false));
        assert!(is_allowed("/storage/emulated/0/Pictures", false));
    }

    #[test]
    fn rootless_allows_dynamic_user_mounts() {
        // OTG / adoptable SD mounts discovered via `mount` (Faz 5).
        assert!(is_allowed("/storage/1234-5678", false));
        assert!(is_allowed("/storage/1234-5678/DCIM", false));
        assert!(is_allowed("/mnt/media_rw/1234-5678", false));
        assert!(is_allowed("/storage/emulated/10", false));
        assert!(is_allowed("/storage/emulated/10/Download", false));
    }

    #[test]
    fn rootless_denies_virtual_mounts() {
        // Internal/virtual mounts that `mount` lists but are not user roots.
        assert!(!is_allowed("/storage/self/primary", false));
        assert!(!is_allowed("/storage/self/primary/DCIM", false));
        assert!(!is_allowed("/mnt/runtime/default/emulated/0", false));
        assert!(!is_allowed("/mnt/user/0/primary", false));
    }

    #[test]
    fn rootless_allows_real_subpaths() {
        // Real accessible descendants of allowed roots stay allowed.
        assert!(is_allowed("/storage/emulated/0/Android/data", false));
        assert!(is_allowed("/storage/1234-5678/Movies", false));
        assert!(is_allowed("/mnt/media_rw/1234-5678/DCIM", false));
    }

    #[test]
    fn rootless_denies_system_paths() {
        assert!(!is_allowed("/", false));
        assert!(!is_allowed("/system", false));
        assert!(!is_allowed("/data", false));
        assert!(!is_allowed("/product", false));
        assert!(!is_allowed("/data/app", false));
    }

    #[test]
    fn root_allows_everything() {
        assert!(is_allowed("/", true));
        assert!(is_allowed("/system", true));
        assert!(is_allowed("/data/app", true));
        assert!(is_allowed("/product", true));
    }
}
