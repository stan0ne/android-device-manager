//! Runtime device capabilities derived from the Android version, root status,
//! and on-device command probes.
//!
//! `DeviceCapabilities` is the single source of truth that other modules query
//! to decide which ADB command variant to run. It is serialised to the frontend
//! so the UI can disable/hint unsupported actions per Android version.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::adb::shell::shell_command;
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::compat::api_level::AndroidApiLevel;
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

/// Capabilities of the currently connected Android device.
///
/// Fields are deliberately broad booleans/values so that strategy selection
/// stays declarative (`if cap.supports_show_label { ... }`).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCapabilities {
    /// `ro.build.version.sdk` (e.g. 24 => Android 7).
    pub api_level: u32,
    /// `ro.build.version.release` (e.g. "12").
    pub android_release: String,
    /// Whether `su -c id -u` returns `0`.
    pub root_available: bool,
    /// `pm list packages --show-label` is available (API 30+).
    pub supports_show_label: bool,
    /// `pm clear --cache-only` flag is supported on this device/OEM.
    ///
    /// Probed at runtime from `pm help` to avoid accidentally clearing all app
    /// data with an unsupported flag on some Android versions/OEMs.
    pub supports_cache_only_clear: bool,
    /// IMEI can be read over ADB shell (API < 29, or root available).
    pub imei_readable: bool,
    /// Accessible storage roots for the current privilege level.
    pub storage_roots: Vec<String>,
}

impl DeviceCapabilities {
    /// Detect capabilities by running the minimal set of ADB shell probes.
    ///
    /// Order: one `getprop` (api level + release), one `su` probe (root), one
    /// `pm help` probe (cache-only flag). That is three ADB round-trips — cheap
    /// enough to run once per connection on the frontend side.
    pub async fn detect(
        runner: &CommandRunner,
        executable: &AdbExecutable,
        device: &AdbDevice,
    ) -> Result<Self, AppError> {
        let props: HashMap<String, String> = read_getprop_map(runner, executable, device).await?;
        let api_level: AndroidApiLevel = AndroidApiLevel::from_props(&props);
        let android_release: String = prop_or_empty(&props, "ro.build.version.release");

        let root_available: bool = detect_root(runner, executable, device).await;
        let supports_cache_only_clear: bool =
            detect_cache_only_support(runner, executable, device).await;
        let storage_roots: Vec<String> =
            detect_storage_roots(runner, executable, device, root_available).await;

        Ok(Self {
            api_level: api_level.value(),
            android_release,
            root_available,
            supports_show_label: api_level.supports_show_label(),
            supports_cache_only_clear,
            imei_readable: !api_level.imei_shell_blocked() || root_available,
            storage_roots,
        })
    }
}

/// Run `getprop` and parse `[key]: [value]` lines into a map.
///
/// A small, self-contained parser is used here (instead of reusing the ones in
/// `device::info` / `device::dashboard`, which are module-private) so the
/// compatibility layer stays isolated and refactor-safe.
async fn read_getprop_map(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
) -> Result<HashMap<String, String>, AppError> {
    let args: Vec<String> = shell_command(&device.serial_number, "getprop");
    let output: CommandOutput = runner.run(&executable.path, &args).await?;

    Ok(parse_getprop(&output.stdout))
}

fn parse_getprop(output: &str) -> HashMap<String, String> {
    output
        .lines()
        .filter_map(|line| {
            let trimmed: &str = line.trim();
            if !trimmed.starts_with('[') {
                return None;
            }
            let key_end: usize = trimmed.find("]: [")?;
            let value_start: usize = key_end + 4;
            let value_end: usize = trimmed.rfind(']')?;
            if value_end < value_start {
                return None;
            }
            Some((
                trimmed[1..key_end].to_string(),
                trimmed[value_start..value_end].to_string(),
            ))
        })
        .collect()
}

fn prop_or_empty(props: &HashMap<String, String>, key: &str) -> String {
    props
        .get(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
}

/// Detect root via `su -c id -u` returning `0`.
///
/// Mirrors the logic in `device::info` / `files::actions`. Those duplicated
/// copies are kept untouched for now (refactor-safe); a later pass can route
/// them through this module.
async fn detect_root(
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

/// Probe `pm help` output for the `--cache-only` flag of `pm clear`.
///
/// Reading help text (no state change) is the safe way to verify flag support
/// without risking an accidental full `pm clear` on a version that does not
/// honour `--cache-only`. Returns `false` when the help text is unavailable or
/// does not mention the flag.
async fn detect_cache_only_support(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
) -> bool {
    let args: Vec<String> = shell_command(&device.serial_number, "pm help");
    let output = match runner.run_allow_failure(&executable.path, &args).await {
        Ok(value) => value,
        Err(_) => return false,
    };

    let combined: String = format!("{}\n{}", output.stdout, output.stderr);
    combined.contains("--cache-only")
}

/// Storage roots accessible without root, plus root-only roots when available.
///
/// Dynamically discovers additional mount points (adoptable SD, OTG, secondary
/// users) from `mount` output, falling back to the static defaults when the
/// probe fails or yields nothing useful (Faz 5).
async fn detect_storage_roots(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
    root_available: bool,
) -> Vec<String> {
    let mut roots: Vec<String> = default_storage_roots(root_available);

    let args: Vec<String> = shell_command(&device.serial_number, "mount");
    let output = match runner.run_allow_failure(&executable.path, &args).await {
        Ok(value) => value,
        Err(_) => return roots,
    };

    for line in output.stdout.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 {
            continue;
        }
        let mount_point: &str = fields[2];
        if is_real_storage_root(mount_point) && !roots.iter().any(|root| root == mount_point) {
            roots.push(mount_point.to_string());
        }
    }

    roots
}

/// Whether a `mount` entry is a genuine user-accessible storage root.
///
/// `mount` on Android lists dozens of internal/virtual mounts under
/// `/storage` and `/mnt` (`/storage/self/*`, `/mnt/runtime/*`,
/// `/storage/emulated/0/Android/*` bind mounts, etc.). Only real roots are
/// shown in the UI, otherwise the root toolbar floods with buttons:
///   - `/storage/emulated/<N>`  — primary storage per user id (N = 0, 10, ...)
///   - `/storage/<uuid>`        — OTG / removable SD (e.g. `/storage/1234-5678`)
///   - `/mnt/media_rw/<uuid>`   — raw removable SD mount
fn is_real_storage_root(mount_point: &str) -> bool {
    let segments: Vec<&str> = mount_point.trim_matches('/').split('/').collect();
    match segments.as_slice() {
        ["storage", "emulated", id] => id.chars().all(|c| c.is_ascii_digit()),
        ["storage", id] => *id != "emulated" && *id != "self" && *id != "0",
        ["mnt", "media_rw", _] => true,
        _ => false,
    }
}

/// Static fallback used when dynamic probing is unavailable.
fn default_storage_roots(root_available: bool) -> Vec<String> {
    let mut roots: Vec<String> = vec!["/sdcard".to_string(), "/storage/emulated/0".to_string()];

    if root_available {
        roots.push("/".to_string());
        roots.push("/system".to_string());
        roots.push("/data".to_string());
        roots.push("/vendor".to_string());
    }

    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_getprop_reads_key_value_pairs() {
        let props: HashMap<String, String> =
            parse_getprop("[ro.build.version.sdk]: [31]\n[ro.build.version.release]: [12]\n");

        assert_eq!(props.get("ro.build.version.sdk"), Some(&"31".to_string()));
        assert_eq!(
            props.get("ro.build.version.release"),
            Some(&"12".to_string())
        );
    }

    #[test]
    fn parse_getprop_skips_non_property_lines() {
        let props: HashMap<String, String> = parse_getprop("some noise\n[ok]: [1]\n");

        assert_eq!(props.len(), 1);
        assert_eq!(props.get("ok"), Some(&"1".to_string()));
    }

    #[test]
    fn default_storage_roots_without_root() {
        let roots: Vec<String> = default_storage_roots(false);

        assert_eq!(roots, vec!["/sdcard", "/storage/emulated/0"]);
    }

    #[test]
    fn default_storage_roots_with_root_adds_system_dirs() {
        let roots: Vec<String> = default_storage_roots(true);

        assert!(roots.contains(&"/".to_string()));
        assert!(roots.contains(&"/data".to_string()));
        assert!(roots.contains(&"/system".to_string()));
        assert!(roots.contains(&"/vendor".to_string()));
    }

    #[test]
    fn real_storage_root_filters_virtual_mounts() {
        // Real roots
        assert!(is_real_storage_root("/storage/emulated/0"));
        assert!(is_real_storage_root("/storage/emulated/10"));
        assert!(is_real_storage_root("/storage/1234-5678"));
        assert!(is_real_storage_root("/mnt/media_rw/1234-5678"));

        // Virtual / internal mounts that must NOT become toolbar roots
        assert!(!is_real_storage_root("/storage/self/primary"));
        assert!(!is_real_storage_root("/storage/emulated"));
        assert!(!is_real_storage_root("/storage/emulated/0/Android/data"));
        assert!(!is_real_storage_root("/mnt/runtime/default/emulated/0"));
        assert!(!is_real_storage_root("/mnt/user/0/primary"));
        assert!(!is_real_storage_root("/mnt/runtime/full/emulated/0"));
    }

    #[test]
    fn cache_only_support_substring_check() {
        // Verify the substring logic the runtime probe relies on.
        let help: &str = "pm clear [<options>] <package>\n  --cache-only  clear only cache\n";
        assert!(help.contains("--cache-only"));

        let no_flag: &str = "pm clear <package>\n";
        assert!(!no_flag.contains("--cache-only"));
    }
}

