use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tauri::Emitter;

use crate::adb::shell::{device_prefix, shell_command};
use crate::adb::types::{AdbDevice, AdbExecutable};
use crate::apps::parser::{
    parse_dumpsys_packages, parse_package_entries, parse_package_names, parse_pm_path,
    PackageMeta,
};
use crate::apps::types::{AppFilter, AppLabelUpdate, AppProgress, AppSort, AppType, InstalledApp};
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

pub struct AppListReader<'a> {
    runner: &'a CommandRunner,
}

impl<'a> AppListReader<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    async fn shell(&self, executable: &AdbExecutable, device: &AdbDevice, command: &str) -> Result<String, AppError> {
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
        let listed: String = self.shell(executable, device, "pm list packages -f").await?;

        emit_progress(app, "Identifying system packages", 1, 5);
        let system_output: String = self.shell(executable, device, "pm list packages -s").await?;

        emit_progress(app, "Identifying disabled packages", 2, 5);
        let disabled_output: String = self.shell(executable, device, "pm list packages -d").await?;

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
        spawn_label_resolution(app.clone(), executable.clone(), device.clone(), sorted.clone());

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
        let path_output: String = self.shell(executable, device, &format!("pm path {package}")).await?;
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
    let comparator: Box<dyn Fn(&InstalledApp, &InstalledApp) -> std::cmp::Ordering> = match sort.field {
        crate::apps::types::AppSortField::Name => {
            Box::new(|a, b| a.app_name.to_lowercase().cmp(&b.app_name.to_lowercase()))
        }
        crate::apps::types::AppSortField::Package => Box::new(|a, b| a.package_name.cmp(&b.package_name)),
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
    l.is_empty() || l == package_name || l.starts_with("0x") || l.chars().all(|c| c.is_ascii_digit())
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

    // Step 1: --show-label (API 30+, fails silently on older devices)
    let show_label_output: String = {
        let args: Vec<String> = shell_command(&device.serial_number, "pm list packages --show-label");
        match runner.run_allow_failure(&exec_path, &args).await {
            Ok(o) if o.status_code == Some(0) => o.stdout,
            Ok(o) => {
                eprintln!("[label-resolver] --show-label command failed (exit={:?}): stderr={}", o.status_code, o.stderr.trim());
                String::new()
            }
            Err(e) => {
                eprintln!("[label-resolver] --show-label command error: {e:?}");
                String::new()
            }
        }
    };

    if show_label_output.is_empty() {
        eprintln!("[label-resolver] --show-label returned EMPTY or failed — the device may not support it (expected on API <30, unusual on API 30+)");
    } else {
        let preview: String = show_label_output.chars().take(300).collect();
        eprintln!("[label-resolver] --show-label raw output (first 300 chars): {preview:?}");
    }

    let show_label_results: std::collections::HashMap<String, String> =
        crate::apps::parser::parse_show_label(&show_label_output);

    let mut resolved: std::collections::HashSet<String> = std::collections::HashSet::new();

    let mut show_label_matched: usize = 0;
    let mut show_label_placeholder: usize = 0;

    for app_info in apps {
        if let Some(label) = show_label_results.get(&app_info.package_name) {
            if !is_placeholder_label(label, &app_info.package_name) {
                resolved.insert(app_info.package_name.clone());
                show_label_matched += 1;
                let _ = app.emit("apps-labels", AppLabelUpdate {
                    package_name: app_info.package_name.clone(),
                    label: label.clone(),
                });
            } else {
                show_label_placeholder += 1;
            }
        }
    }

    eprintln!(
        "[label-resolver] --show-label: {show_label_matched} matched, {show_label_placeholder} placeholder, {} total entries in output",
        show_label_results.len(),
    );

    // Step 2: Mark apps where dumpsys provided a real label (different from
    // the package name). Apps whose label equals the package name still need
    // APK pull — prettyPackageName is only a fallback for the display layer.
    for app_info in apps {
        if !resolved.contains(&app_info.package_name)
            && app_info.app_name != app_info.package_name
        {
            let l: &str = app_info.app_name.trim();
            if !l.is_empty() && !l.starts_with("0x") {
                resolved.insert(app_info.package_name.clone());
            }
        }
    }

    // Step 3: APK pull + parse fallback for apps still showing placeholder labels
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let needs_label: Vec<(String, String)> = apps
        .iter()
        .filter(|a| !resolved.contains(&a.package_name))
        .map(|a| (a.package_name.clone(), a.apk_path.clone()))
        .collect();

    if needs_label.is_empty() {
        eprintln!("[label-resolver] all {} apps have real labels from dumpsys — no APK pull needed", apps.len());
        return Ok(());
    }

    let total: usize = needs_label.len();

    // Limit APK pulls — only process up to 30 apps to avoid a multi-minute wait
    const MAX_APK_PULLS: usize = 30;

    if total > MAX_APK_PULLS {
        eprintln!(
            "[label-resolver] {total} apps need APK pull — limiting to first {MAX_APK_PULLS}",
        );
    }

    let subset: Vec<(String, String)> = needs_label.into_iter().take(MAX_APK_PULLS).collect();
    let subset_total: usize = subset.len();

    // Limit concurrent ADB pulls to 3 to avoid overwhelming the device's ADB daemon.
    // On Android 12+, too many concurrent pulls can cause the phone to freeze/reboot.
    let mut emitted: usize = 0;
    {
        use futures::stream::{self, StreamExt as _};

            let mut stream = stream::iter(
                subset.into_iter().map(move |(pkg_name, apk_path)| {
                let serial: String = device.serial_number.clone();
                let exec_path_clone: String = exec_path.clone();
                let tag: u64 = COUNTER.fetch_add(1, Ordering::Relaxed);

                async move {
                    let tmp: std::path::PathBuf = std::env::temp_dir().join(format!(
                        "aal_{}_{}",
                        pkg_name.replace('.', "_"),
                        tag,
                    ));
                    let pull_runner: CommandRunner = CommandRunner::new(Duration::from_secs(120));
                    let pull_args: Vec<String> = device_prefix(&serial)
                        .into_iter()
                        .chain(["pull".into(), apk_path.clone(), tmp.to_string_lossy().into()])
                        .collect();

                    match pull_runner.run_allow_failure(&exec_path_clone, &pull_args).await {
                        Ok(o) if o.status_code == Some(0) => {
                            // pull succeeded
                        }
                        Ok(o) => {
                            eprintln!("[label-resolver] adb pull failed for {pkg_name}: exit={:?} stderr={}", o.status_code, o.stderr.trim());
                            if tmp.exists() { let _ = std::fs::remove_file(&tmp); }
                            return (pkg_name, None);
                        }
                        Err(e) => {
                            eprintln!("[label-resolver] adb pull error for {pkg_name}: {e:?}");
                            return (pkg_name, None);
                        }
                    }

                    let lbl: Option<String> = if tmp.exists() {
                        let l = crate::apps::label::extract_label(&tmp);
                        let _ = std::fs::remove_file(&tmp);
                        if l.is_none() {
                            eprintln!("[label-resolver] extract_label returned None for {pkg_name} (pulled to {})", tmp.display());
                        }
                        l
                    } else {
                        eprintln!("[label-resolver] temp file missing after pull for {pkg_name}");
                        None
                    };
                    (pkg_name, lbl)
                }
            }),
        ).buffer_unordered(3);

        while let Some((package, extracted)) = stream.next().await {
            if let Some(name) = extracted {
                if !is_placeholder_label(&name, &package) {
                    emitted += 1;
                    let _ = app.emit("apps-labels", AppLabelUpdate {
                        package_name: package,
                        label: name,
                    });
                }
            }
        }
    }

    eprintln!("[label-resolver] resolved {emitted}/{subset_total} labels via APK pull ({total} still queued)");
    Ok(())
}
