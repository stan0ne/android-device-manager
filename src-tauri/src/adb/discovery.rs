use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::adb::types::{AdbExecutable, AdbExecutableSource, AdbSettings};
use crate::errors::AppError;

pub struct AdbDiscovery;

impl AdbDiscovery {
    pub fn load_settings(app: &AppHandle) -> Result<AdbSettings, AppError> {
        let settings_path: PathBuf = Self::settings_path(app)?;

        if !settings_path.exists() {
            return Ok(AdbSettings {
                custom_adb_path: None,
                selected_device_serial: None,
            });
        }

        let content: String = fs::read_to_string(&settings_path).map_err(|error| {
            AppError::io(
                "read_adb_settings",
                Some(settings_path.to_string_lossy().to_string()),
                error,
            )
        })?;

        serde_json::from_str::<AdbSettings>(&content).map_err(|error| AppError::Parse {
            message: "The saved ADB settings file is not valid JSON.".to_string(),
            command_output: error.to_string(),
        })
    }

    pub fn save_settings(app: &AppHandle, settings: &AdbSettings) -> Result<(), AppError> {
        let settings_path: PathBuf = Self::settings_path(app)?;
        let settings_dir: &Path = settings_path.parent().ok_or_else(|| AppError::Io {
            message: "The application could not resolve the ADB settings directory.".to_string(),
            operation: "resolve_adb_settings_directory".to_string(),
            path: Some(settings_path.to_string_lossy().to_string()),
            source_message: "settings file has no parent directory".to_string(),
        })?;

        fs::create_dir_all(settings_dir).map_err(|error| {
            AppError::io(
                "create_adb_settings_directory",
                Some(settings_dir.to_string_lossy().to_string()),
                error,
            )
        })?;

        let content: String =
            serde_json::to_string_pretty(settings).map_err(|error| AppError::Parse {
                message: "The ADB settings could not be serialized.".to_string(),
                command_output: error.to_string(),
            })?;

        fs::write(&settings_path, content).map_err(|error| {
            AppError::io(
                "write_adb_settings",
                Some(settings_path.to_string_lossy().to_string()),
                error,
            )
        })
    }

    pub fn resolve(app: &AppHandle) -> Result<AdbExecutable, AppError> {
        let settings: AdbSettings = Self::load_settings(app)?;

        if let Some(custom_path) = settings.custom_adb_path {
            return Self::validate_candidate(&custom_path, AdbExecutableSource::Custom);
        }

        let candidates: Vec<(String, AdbExecutableSource)> = Self::automatic_candidates();
        let searched_paths: Vec<String> = candidates
            .iter()
            .map(|(path, _source)| path.clone())
            .collect();

        candidates
            .iter()
            .find_map(|(path, source)| Self::validate_candidate(path, source.clone()).ok())
            .ok_or_else(|| AppError::AdbNotFound {
                message: "ADB could not be found automatically. Set a custom ADB executable path."
                    .to_string(),
                searched_paths,
            })
    }

    pub fn set_custom_path(app: &AppHandle, path: &str) -> Result<AdbSettings, AppError> {
        let executable: AdbExecutable =
            Self::validate_candidate(path, AdbExecutableSource::Custom)?;
        let mut settings: AdbSettings = Self::load_settings(app)?;
        settings.custom_adb_path = Some(executable.path);

        Self::save_settings(app, &settings)?;
        Ok(settings)
    }

    pub fn clear_custom_path(app: &AppHandle) -> Result<AdbSettings, AppError> {
        let mut settings: AdbSettings = Self::load_settings(app)?;
        settings.custom_adb_path = None;

        Self::save_settings(app, &settings)?;
        Ok(settings)
    }

    fn settings_path(app: &AppHandle) -> Result<PathBuf, AppError> {
        let config_dir: PathBuf = app.path().app_config_dir().map_err(|error| AppError::Io {
            message: "The application could not resolve its configuration directory.".to_string(),
            operation: "resolve_app_config_directory".to_string(),
            path: None,
            source_message: error.to_string(),
        })?;

        Ok(config_dir.join("adb_settings.json"))
    }

    fn automatic_candidates() -> Vec<(String, AdbExecutableSource)> {
        let mut candidates: Vec<(String, AdbExecutableSource)> = Vec::new();

        if let Ok(adb_path) = env::var("ADB_PATH") {
            candidates.push((adb_path, AdbExecutableSource::Environment));
        }

        candidates.extend(Self::path_candidates());
        candidates.extend(Self::common_candidates());
        candidates
    }

    fn path_candidates() -> Vec<(String, AdbExecutableSource)> {
        let path_value = match env::var_os("PATH") {
            Some(value) => value,
            None => return Vec::new(),
        };
        let executable_name: &str = Self::executable_name();

        env::split_paths(&path_value)
            .map(|path| {
                (
                    path.join(executable_name).to_string_lossy().to_string(),
                    AdbExecutableSource::Path,
                )
            })
            .collect()
    }

    fn common_candidates() -> Vec<(String, AdbExecutableSource)> {
        let executable_name: &str = Self::executable_name();
        let home_dir: Option<PathBuf> = env::var_os("HOME").map(PathBuf::from);
        let mut candidates: Vec<PathBuf> = Vec::new();

        if let Some(home) = home_dir {
            candidates.push(
                home.join("Library/Android/sdk/platform-tools")
                    .join(executable_name),
            );
            candidates.push(
                home.join("Android/Sdk/platform-tools")
                    .join(executable_name),
            );
        }

        candidates.push(PathBuf::from("/opt/homebrew/bin").join(executable_name));
        candidates.push(PathBuf::from("/usr/local/bin").join(executable_name));

        #[cfg(target_os = "windows")]
        {
            if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
                candidates.push(
                    PathBuf::from(local_app_data)
                        .join("Android/Sdk/platform-tools")
                        .join(executable_name),
                );
            }
        }

        candidates
            .into_iter()
            .map(|path| {
                (
                    path.to_string_lossy().to_string(),
                    AdbExecutableSource::CommonLocation,
                )
            })
            .collect()
    }

    fn validate_candidate(
        path: &str,
        source: AdbExecutableSource,
    ) -> Result<AdbExecutable, AppError> {
        let path_buffer: PathBuf = PathBuf::from(path);

        if !path_buffer.exists() {
            return Err(AppError::InvalidAdbPath {
                message: "The selected ADB executable does not exist.".to_string(),
                path: path.to_string(),
                reason: "path_not_found".to_string(),
            });
        }

        if !path_buffer.is_file() {
            return Err(AppError::InvalidAdbPath {
                message: "The selected ADB path is not a file.".to_string(),
                path: path.to_string(),
                reason: "not_a_file".to_string(),
            });
        }

        if !Self::is_executable(&path_buffer) {
            return Err(AppError::InvalidAdbPath {
                message: "The selected ADB file is not executable.".to_string(),
                path: path.to_string(),
                reason: "not_executable".to_string(),
            });
        }

        Ok(AdbExecutable {
            path: path_buffer.to_string_lossy().to_string(),
            source,
        })
    }

    #[cfg(unix)]
    fn is_executable(path: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt;

        fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }

    #[cfg(not(unix))]
    fn is_executable(path: &Path) -> bool {
        path.exists()
    }

    #[cfg(target_os = "windows")]
    fn executable_name() -> &'static str {
        "adb.exe"
    }

    #[cfg(not(target_os = "windows"))]
    fn executable_name() -> &'static str {
        "adb"
    }
}
