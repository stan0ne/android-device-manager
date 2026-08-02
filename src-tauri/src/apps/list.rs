use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::Emitter;

use crate::adb::shell::{device_prefix, shell_command};
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::apps::label::extract_label;
use crate::apps::parser::{
    parse_dumpsys_packages, parse_package_entries, parse_package_names, parse_pm_path,
    parse_show_label, PackageMeta,
};
use crate::apps::types::{AppFilter, AppLabelUpdate, AppProgress, AppSort, AppType, InstalledApp};
use crate::compat::capabilities::DeviceCapabilities;
use crate::compat::strategy::LabelStrategy;
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

pub struct AppListReader<'a> {
    runner: &'a CommandRunner,
}

impl<'a> AppListReader<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    async fn shell(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
        command: &str,
    ) -> Result<String, AppError> {
        let args: Vec<String> = shell_command(&device.serial_number, command);
        let output: CommandOutput = self.runner.run(&executable.path, &args).await?;

        Ok(output.stdout)
    }

    /// List all installed packages with metadata and apply the requested filter/sort.
    pub async fn read(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        filter: &AppFilter,
        sort: &AppSort,
    ) -> Result<Vec<InstalledApp>, AppError> {
        emit_progress(app, "Reading installed packages", 0, 5);
        let listed: String = self
            .shell(executable, device, "pm list packages -f")
            .await?;

        emit_progress(app, "Identifying system packages", 1, 5);
        let system_output: String = self
            .shell(executable, device, "pm list packages -s")
            .await?;

        emit_progress(app, "Identifying disabled packages", 2, 5);
        let disabled_output: String = self
            .shell(executable, device, "pm list packages -d")
            .await?;

        let entries: Vec<(String, String)> = parse_package_entries(&listed);
        let system_set: std::collections::HashSet<String> = parse_package_names(&system_output);
        let disabled_set: std::collections::HashSet<String> = parse_package_names(&disabled_output);

        emit_progress(app, "Reading install details", 3, 5);
        let dumpsys_output: String = self
            .shell(executable, device, "dumpsys package packages")
            .await
            .unwrap_or_default();
        let dumpsys_meta: std::collections::HashMap<String, PackageMeta> =
            crate::apps::parser::parse_dumpsys_packages(&dumpsys_output);

        emit_progress(app, "Building package list", 4, 5);

        let mut apps: Vec<InstalledApp> = Vec::with_capacity(entries.len());

        for (package, path) in entries {
            let app_type: AppType = if system_set.contains(&package) {
                AppType::System
            } else {
                AppType::User
            };

            let enabled: bool = !disabled_set.contains(&package);
            let meta: PackageMeta = dumpsys_meta.get(&package).cloned().unwrap_or_default();

            let app_name: String = if !meta.label.is_empty() {
                meta.label.clone()
            } else {
                package.clone()
            };

            apps.push(InstalledApp {
                package_name: package.clone(),
                app_name,
                version_name: meta.version_name,
                version_code: meta.version_code,
                apk_path: path,
                apk_size_bytes: 0,
                app_type,
                enabled,
                installed_at: meta.installed_at,
                icon: None,
            });
        }

        let filtered: Vec<InstalledApp> = apply_filter(apps, filter);
        let sorted: Vec<InstalledApp> = apply_sort(filtered, sort);

        emit_progress(app, "Ready", 5, 5);
        finish_progress(app);

        // Spawn background task to resolve and emit proper app labels
        spawn_label_resolution(
            app.clone(),
            executable.clone(),
            device.clone(),
            sorted.clone(),
        );

        Ok(sorted)
    }

    /// Read full details for a single package from dumpsys metadata.
    pub async fn read_detail(
        &self,
        app: &tauri::AppHandle,
        executable: &AdbExecutable,
        device: &AdbDevice,
        package: &str,
    ) -> Result<InstalledApp, AppError> {
        emit_progress(app, "Resolving package path", 0, 3);
        let path_output: String = self
            .shell(executable, device, &format!("pm path {package}"))
            .await?;
        let apk_path: String = parse_pm_path(&path_output).ok_or_else(|| AppError::Parse {
            message: format!("Could not resolve the APK path for {package}."),
            command_output: path_output,
        })?;

        emit_progress(app, "Reading package details", 1, 3);
        let dumpsys: String = self
            .shell(executable, device, &format!("dumpsys package {package}"))
            .await?;
        let meta: PackageMeta = parse_dumpsys_packages(&dumpsys)
            .get(package)
            .cloned()
            .unwrap_or_default();
        let enabled: bool = crate::apps::parser::parse_enabled(&dumpsys);

        emit_progress(app, "Ready", 3, 3);
        finish_progress(app);

        let app_type: AppType = if is_system_path(&apk_path) {
            AppType::System
        } else {
            AppType::User
        };

        let app_name: String = if !meta.label.is_empty() {
            meta.label
        } else {
            package.to_string()
        };

        Ok(InstalledApp {
            package_name: package.to_string(),
            app_name,
            version_name: meta.version_name,
            version_code: meta.version_code,
            apk_path,
            apk_size_bytes: 0,
            app_type,
            enabled,
            installed_at: meta.installed_at,
            icon: None,
        })
    }
}

fn apply_filter(apps: Vec<InstalledApp>, filter: &AppFilter) -> Vec<InstalledApp> {
    let query: String = filter.query.trim().to_lowercase();

    apps.into_iter()
        .filter(|app| {
            if let Some(app_type) = &filter.app_type {
                if &app.app_type != app_type {
                    return false;
                }
            }

            if let Some(enabled) = filter.enabled {
                if app.enabled != enabled {
                    return false;
                }
            }

            if !query.is_empty() {
                let haystack: String = format!(
                    "{} {}",
                    app.package_name.to_lowercase(),
                    app.app_name.to_lowercase()
                );
                if !haystack.contains(&query) {
                    return false;
                }
            }

            true
        })
        .collect()
}

fn apply_sort(mut apps: Vec<InstalledApp>, sort: &AppSort) -> Vec<InstalledApp> {
    let comparator: Box<dyn Fn(&InstalledApp, &InstalledApp) -> std::cmp::Ordering> =
        match sort.field {
            crate::apps::types::AppSortField::Name => {
                Box::new(|a, b| a.app_name.to_lowercase().cmp(&b.app_name.to_lowercase()))
            }
            crate::apps::types::AppSortField::Package => {
                Box::new(|a, b| a.package_name.cmp(&b.package_name))
            }
            crate::apps::types::AppSortField::InstallTime => {
                Box::new(|a, b| a.installed_at.cmp(&b.installed_at))
            }
        };

    apps.sort_by(comparator);

    if !sort.ascending {
        apps.reverse();
    }

    apps
}

fn is_system_path(path: &str) -> bool {
    path.starts_with("/system")
        || path.starts_with("/vendor")
        || path.starts_with("/product")
        || path.starts_with("/odm")
        || path.starts_with("/oem")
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

fn is_placeholder_label(label: &str, package_name: &str) -> bool {
    let l: &str = label.trim();
    l.is_empty()
        || l == package_name
        || l.starts_with("0x")
        || l.chars().all(|c| c.is_ascii_digit())
}

static LABEL_RESOLUTION_DONE: AtomicBool = AtomicBool::new(false);

fn spawn_label_resolution(
    app: tauri::AppHandle,
    executable: AdbExecutable,
    device: AdbDevice,
    apps: Vec<InstalledApp>,
) {
    if LABEL_RESOLUTION_DONE.swap(true, Ordering::Relaxed) {
        return; // Already resolved once this session
    }

    tauri::async_runtime::spawn(async move {
        let result = label_resolution_task(&app, &executable, &device, &apps).await;
        if let Err(msg) = result {
            eprintln!("[label-resolver] error: {msg}");
        }
    });
}

async fn label_resolution_task(
    app: &tauri::AppHandle,
    executable: &AdbExecutable,
    device: &AdbDevice,
    apps: &[InstalledApp],
) -> Result<(), String> {
    let runner: CommandRunner = CommandRunner::new(Duration::from_secs(30));
    let exec_path: String = executable.path.clone();

    // Detect device capabilities once so we can walk version-appropriate
    // label strategies instead of always trying --show-label first.
    let capabilities: DeviceCapabilities =
        match DeviceCapabilities::detect(&runner, executable, device).await {
            Ok(cap) => cap,
            Err(e) => {
                eprintln!("[label-resolver] capability detect failed: {e:?}");
                return Ok(()); // best-effort names are already present from read()
            }
        };

    let strategies: Vec<LabelStrategy> = LabelStrategy::ordered_for(&capabilities);
    let mut resolved: std::collections::HashSet<String> = std::collections::HashSet::new();

    // Launcher packages (the visible homescreen apps) are the subset we pull
    // APKs for when no cheaper label source works. Discovered once.
    let launcher_packages: std::collections::HashSet<String> =
        discover_launcher_packages(&runner, &exec_path, device).await;

    for strategy in strategies {
        match strategy {
            LabelStrategy::ShowLabel => {
                resolve_from_show_label(app, &runner, &exec_path, device, apps, &mut resolved)
                    .await;
            }
            LabelStrategy::DumpsysApplicationInfo => {
                // dumpsys labels were already resolved into `app_name` by
                // `read()`. A real label, when present, is already displayed,
                // so there is nothing extra to emit here.
                eprintln!("[label-resolver] dumpsys labels already applied in read()");
            }
            LabelStrategy::ApkPull => {
                resolve_from_apk(
                    app,
                    &runner,
                    &exec_path,
                    device,
                    apps,
                    &launcher_packages,
                    &mut resolved,
                )
                .await;
            }
            LabelStrategy::PrettyPackageName => {
                // Handled client-side in the table (formatting::prettyPackageName).
                eprintln!("[label-resolver] remaining apps fall back to prettyPackageName");
            }
        }

        if resolved.len() == apps.len() {
            break; // everything resolved; no need for further strategies
        }
    }

    if resolved.is_empty() {
        eprintln!("[label-resolver] no real labels resolved; UI uses prettyPackageName fallback");
    }

    Ok(())
}

/// Try `pm list packages --show-label` and emit real labels.
///
/// This strategy is skipped cleanly (with a single log line) when the device
/// does not actually support the flag despite a high API level — e.g. the
/// `Unknown option: --show-label` seen on this Redmi/GApps treble device.
async fn resolve_from_show_label(
    app: &tauri::AppHandle,
    runner: &CommandRunner,
    exec_path: &str,
    device: &AdbDevice,
    apps: &[InstalledApp],
    resolved: &mut std::collections::HashSet<String>,
) {
    let args: Vec<String> = shell_command(&device.serial_number, "pm list packages --show-label");
    let output: CommandOutput = match runner.run_allow_failure(exec_path, &args).await {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[label-resolver] --show-label command error: {e:?}");
            return;
        }
    };

    if output.status_code != Some(0) || output.stdout.trim().is_empty() {
        // e.g. "Unknown option: --show-label" on some devices/OEMs despite API >= 30.
        eprintln!(
            "[label-resolver] --show-label unavailable (exit={:?}, stderr={})",
            output.status_code,
            output.stderr.trim()
        );
        return;
    }

    let results: std::collections::HashMap<String, String> = parse_show_label(&output.stdout);
    let mut matched: usize = 0;
    let mut placeholders: usize = 0;

    for app_info in apps {
        if let Some(label) = results.get(&app_info.package_name) {
            if !is_placeholder_label(label, &app_info.package_name) {
                resolved.insert(app_info.package_name.clone());
                matched += 1;
                let _ = app.emit(
                    "apps-labels",
                    AppLabelUpdate {
                        package_name: app_info.package_name.clone(),
                        label: label.clone(),
                    },
                );
            } else {
                placeholders += 1;
            }
        }
    }

    eprintln!(
        "[label-resolver] --show-label: {matched} matched, {placeholders} placeholder, {} entries",
        results.len()
    );
}

/// Discover the set of user-visible (launcher) package names.
///
/// Uses `cmd package query-activities --brief` for MAIN/LAUNCHER intents and
/// extracts unique package names from the `pkg/.Component` lines. Returns an
/// empty set when the command is unsupported or fails (caller skips APK pull).
async fn discover_launcher_packages(
    runner: &CommandRunner,
    exec_path: &str,
    device: &AdbDevice,
) -> std::collections::HashSet<String> {
    let args: Vec<String> = shell_command(
        &device.serial_number,
        "cmd package query-activities --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER",
    );
    let output = match runner.run_allow_failure(exec_path, &args).await {
        Ok(o) => o,
        Err(_) => return std::collections::HashSet::new(),
    };

    let mut packages: std::collections::HashSet<String> = std::collections::HashSet::new();
    for line in output.stdout.lines() {
        let trimmed: &str = line.trim();
        // component lines look like "com.example.app/.MainActivity"
        if !trimmed.contains('/') {
            continue;
        }
        if let Some(package) = trimmed.split('/').next() {
            let package: &str = package.trim();
            if !package.is_empty() {
                packages.insert(package.to_string());
            }
        }
    }
    packages
}

/// Resolve real application labels for launcher packages by pulling each APK
/// to a temp file and reading its label via `apps::label::extract_label`.
///
/// Only launcher packages are processed (a cheap subset). Failures — pull
/// denied, malformed APK, `extract_label` returning `None` — are tolerated and
/// logged once; the frontend falls back to `prettyPackageName` for those.
async fn resolve_from_apk(
    app: &tauri::AppHandle,
    runner: &CommandRunner,
    exec_path: &str,
    device: &AdbDevice,
    apps: &[InstalledApp],
    launcher_packages: &std::collections::HashSet<String>,
    resolved: &mut std::collections::HashSet<String>,
) {
    if launcher_packages.is_empty() {
        eprintln!("[label-resolver] no launcher packages discovered; skipping APK pull");
        return;
    }

    let mut pulled: usize = 0;
    let mut labelled: usize = 0;

    for app_info in apps {
        if resolved.contains(&app_info.package_name) {
            continue;
        }
        if !launcher_packages.contains(&app_info.package_name) {
            continue;
        }
        if app_info.apk_path.is_empty() {
            continue; // no resolvable APK path
        }

        let tmp: std::path::PathBuf =
            std::env::temp_dir().join(format!("aal_{}.apk", sanitize(&app_info.package_name)));
        let pull_args: Vec<String> = device_prefix(&device.serial_number)
            .into_iter()
            .chain([
                "pull".to_string(),
                app_info.apk_path.clone(),
                tmp.to_string_lossy().to_string(),
            ])
            .collect();

        let label: Option<String> = match runner.run_allow_failure(exec_path, &pull_args).await {
            Ok(o) if o.status_code == Some(0) => {
                pulled += 1;
                let found: Option<String> = extract_label(&tmp);
                let _ = std::fs::remove_file(&tmp);
                found
            }
            Ok(_) | Err(_) => {
                let _ = std::fs::remove_file(&tmp);
                None
            }
        };

        if let Some(label) = label {
            if !is_placeholder_label(&label, &app_info.package_name) {
                resolved.insert(app_info.package_name.clone());
                labelled += 1;
                let _ = app.emit(
                    "apps-labels",
                    AppLabelUpdate {
                        package_name: app_info.package_name.clone(),
                        label,
                    },
                );
            }
        }
    }

    eprintln!(
        "[label-resolver] APK pull: {pulled} pulled, {labelled} real labels (launcher subset)"
    );
}

/// Sanitize a package name into a filesystem-safe segment.
fn sanitize(name: &str) -> String {
    name.replace(['/', '\\', ':', ' '], "_")
}
