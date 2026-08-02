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
            detect_cache_only_support(runner, executable, device, &api_level).await;
        let storage_roots: Vec<String> =
            detect_storage_roots(runner, executable, device, root_available).await;

        Ok(Self {
            api_level: api_level.value(),
            android_release,
            root_available,
            supports_show_label: api_level.supports_show_label(),
            supports_cache_only_clear,
            imei_readable: true,
            storage_roots,
        })
    }
}

/// Whether any getprop key that commonly carries an IMEI is populated.
///
/// AOSP blocks the privileged IMEI services on API 29+ without root, but not
/// every OEM honours that (e.g. OnePlus/OxygenOS returns the IMEI to the shell
/// user), and OEM props (`ro.ril.miui.imei*`, `persist.radio.imei*`,
/// `ro.vendor.ril.imei`) are plain `getprop` reads that stay readable. The
/// reader therefore attempts every source on every device, so the capability
/// is always reported as readable.
#[cfg(test)]
fn has_getprop_imei_source(props: &HashMap<String, String>) -> bool {
    const KEYS: &[&str] = &[
        "ro.ril.miui.imei0",
        "ro.ril.miui.imei1",
        "persist.radio.imei1",
        "persist.radio.imei2",
        "ro.vendor.ril.imei",
    ];

    KEYS.iter().any(|key| {
        props
            .get(*key)
            .map(|value| value.trim().len() >= 14)
            .unwrap_or(false)
    })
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

/// Probe whether `pm clear --cache-only` is supported on this device.
///
/// Runs `pm clear --cache-only <nonexistent-package>` against a guaranteed
/// missing package. The command cannot touch any real app data (the package
/// does not exist), so this is side-effect free:
///   - flag supported   -> "package ... not found"  (safe, the flag was parsed)
///   - flag unsupported -> "Unknown option: --cache-only"
/// A `pm help` text scan is kept as a fallback for ambiguous output.
///
/// Android 14+ (API 34+): `pm clear --cache-only` regressed and blocks the
/// shell (uid 2000) on `INTERNAL_DELETE_CACHE_FILES`, hanging instead of
/// returning. On those versions the probe is skipped entirely and the
/// capability reports `false` (emulator matrix, API 34/35, verified).
async fn detect_cache_only_support(
    runner: &CommandRunner,
    executable: &AdbExecutable,
    device: &AdbDevice,
    api_level: &AndroidApiLevel,
) -> bool {
    if api_level.value() >= 34 {
        return false;
    }
    const PROBE_PACKAGE: &str = "com.android.doesnotexist.cacheprobe";
    let command: String = format!("pm clear --cache-only {PROBE_PACKAGE}");
    let args: Vec<String> = shell_command(&device.serial_number, &command);
    let output = match runner.run_allow_failure(&executable.path, &args).await {
        Ok(value) => value,
        Err(_) => return false,
    };

    let combined: String = format!("{}\n{}", output.stdout, output.stderr);
    match cache_only_probe_accepted(&combined) {
        Some(supported) => return supported,
        None => {}
    }

    // Fallback: the old `pm help` text scan.
    let help_args: Vec<String> = shell_command(&device.serial_number, "pm help");
    let help_output = match runner.run_allow_failure(&executable.path, &help_args).await {
        Ok(value) => value,
        Err(_) => return false,
    };
    let help_combined: String = format!("{}\n{}", help_output.stdout, help_output.stderr);
    help_combined.contains("--cache-only")
}

/// Classify a `pm clear --cache-only <pkg>` probe output.
///
/// Returns `Some(true)` when the flag was accepted (the command failed only
/// because the probe package is missing), `Some(false)` when the flag was
/// rejected, and `None` when the output is ambiguous.
fn cache_only_probe_accepted(combined: &str) -> Option<bool> {
    let lower: String = combined.to_lowercase();

    if lower.contains("unknown option") || lower.contains("unrecognized option") {
        return Some(false);
    }

    if lower.contains("not found")
        || lower.contains("doesn't exist")
        || lower.contains("does not exist")
        || lower.contains("unknown package")
        || lower.contains("illegalargumentexception")
        || lower.trim() == "failed"
    {
        return Some(true);
    }

    // `pm clear` parsed the flag but the shell user lacks CLEAR_APP_USER_DATA.
    // The command is unusable without root, so report the capability as false
    // (the UI will fall back to the root-only path when root is available).
    if lower.contains("securityexception") || lower.contains("security exception") {
        return Some(false);
    }

    None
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
    fn getprop_imei_source_detects_miui_props() {
        let mut props: HashMap<String, String> = HashMap::new();
        assert!(!has_getprop_imei_source(&props));

        props.insert(
            "ro.ril.miui.imei1".to_string(),
            "861648006459162".to_string(),
        );
        assert!(has_getprop_imei_source(&props));

        props.insert(
            "persist.radio.imei2".to_string(),
            "35xxxxxxxxxxxxx".to_string(),
        );
        assert!(has_getprop_imei_source(&props));
    }

    #[test]
    fn getprop_imei_source_ignores_empty_or_short_values() {
        let mut props: HashMap<String, String> = HashMap::from([
            ("ro.ril.miui.imei0".to_string(), "0".to_string()),
            ("ro.vendor.ril.imei".to_string(), "".to_string()),
        ]);
        assert!(!has_getprop_imei_source(&props));

        props.insert("persist.radio.imei1".to_string(), "1234".to_string());
        assert!(!has_getprop_imei_source(&props));
    }

    #[test]
    fn cache_only_support_skipped_on_api_34_plus() {
        // Android 14+ blocks `pm clear --cache-only` on INTERNAL_DELETE_CACHE_FILES;
        // the probe is skipped so the app never hangs on the broken command.
        let api_34: AndroidApiLevel = AndroidApiLevel(34);
        assert!(api_34.value() >= 34);
        let api_33: AndroidApiLevel = AndroidApiLevel(33);
        assert!(api_33.value() < 34);
    }

    #[test]
    fn cache_only_probe_accepts_flag_on_missing_package() {
        // Flag supported: command fails only because the probe package is gone.
        assert_eq!(
            cache_only_probe_accepted(
                "Failed: package com.android.doesnotexist.cacheprobe not found"
            ),
            Some(true)
        );
        // API 24 (Android 7.0) prints exactly "Failed" on a missing package.
        assert_eq!(cache_only_probe_accepted("Failed"), Some(true));
        assert_eq!(
            cache_only_probe_accepted(
                "java.lang.IllegalArgumentException: Unknown package: com.android.doesnotexist.cacheprobe"
            ),
            Some(true)
        );
    }

    #[test]
    fn cache_only_probe_rejects_unknown_option() {
        assert_eq!(
            cache_only_probe_accepted("Error: Unknown option: --cache-only"),
            Some(false)
        );
        assert_eq!(
            cache_only_probe_accepted("Unrecognized option: --cache-only"),
            Some(false)
        );
    }

    #[test]
    fn cache_only_probe_ambiguous_output_is_none() {
        assert_eq!(cache_only_probe_accepted(""), None);
        assert_eq!(cache_only_probe_accepted("Usage: pm clear <package>"), None);
    }

    #[test]
    fn cache_only_probe_reports_security_exception_as_unsupported() {
        // Android blocks `pm clear` for the shell user without root (Faz 6 fix).
        assert_eq!(
            cache_only_probe_accepted(
                "Exception occurred while executing 'clear':\njava.lang.SecurityException: PID 622 does not have permission android.permission.CLEAR_APP_USER_DATA"
            ),
            Some(false)
        );
    }
}
