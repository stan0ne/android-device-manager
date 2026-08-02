use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::adb::client::AdbClient;
use crate::adb::types::{AdbConnectionStatus, AdbDevice, AdbExecutable, AdbState};
use crate::device::dashboard::{BootloaderStatus, RootStatus};
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralInfo {
    pub manufacturer: String,
    pub brand: String,
    pub market_name: String,
    pub model: String,
    pub device: String,
    pub codename: String,
    pub board: String,
    pub hardware: String,
    pub imeis: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidInfo {
    pub android_version: String,
    pub api_level: String,
    pub build_number: String,
    pub build_fingerprint: String,
    pub security_patch: String,
    pub kernel_version: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
    pub architecture: String,
    pub supported_abis: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceUsage {
    pub cpu_usage_percent: Option<f64>,
    pub ram: Option<RamInfo>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub status: Option<String>,
    pub level_percent: Option<u8>,
    pub temperature_celsius: Option<f32>,
    pub voltage_millivolts: Option<u32>,
    pub health: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityInfo {
    pub selinux_status: String,
    pub root_status: RootStatus,
    pub bootloader_status: BootloaderStatus,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub general: GeneralInfo,
    pub android: AndroidInfo,
    pub cpu: CpuInfo,
    pub ram: Option<RamInfo>,
    pub storage: Option<StorageInfo>,
    pub battery: BatteryInfo,
    pub security: SecurityInfo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfoState {
    pub adb_state: AdbState,
    pub info: Option<DeviceInfo>,
}

pub struct DeviceInfoReader<'a> {
    runner: &'a CommandRunner,
}

impl<'a> DeviceInfoReader<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    pub async fn read(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
    ) -> Result<DeviceInfo, AppError> {
        let props_output: String = self
            .shell(executable, &device.serial_number, "getprop")
            .await?;
        let props: HashMap<String, String> = parse_getprop(&props_output);
        let kernel_version: String = self
            .shell(executable, &device.serial_number, "uname -r")
            .await
            .map(|output| output.trim().to_string())
            .unwrap_or_else(|_| "Unknown".to_string());
        let ram: Option<RamInfo> = self
            .shell(executable, &device.serial_number, "cat /proc/meminfo")
            .await
            .ok()
            .and_then(|output| parse_ram_info(&output));
        let storage: Option<StorageInfo> = self
            .shell(executable, &device.serial_number, "df -k /data")
            .await
            .ok()
            .and_then(|output| parse_storage_info(&output));
        let battery_output: String = self
            .shell(executable, &device.serial_number, "dumpsys battery")
            .await?;
        let selinux_status: String = self
            .shell(executable, &device.serial_number, "getenforce")
            .await
            .map(|output| output.trim().to_string())
            .unwrap_or_else(|_| "Unknown".to_string());
        let root_status: RootStatus = self.detect_root(executable, &device.serial_number).await?;
        let root_available: bool = matches!(root_status, RootStatus::Available);
        let imeis: Vec<String> = self
            .read_imeis(executable, &device.serial_number, root_available)
            .await;

        Ok(DeviceInfo {
            general: GeneralInfo {
                manufacturer: crate::device::real_product_value(
                    &props,
                    "ro.product.manufacturer",
                    &[
                        "ro.product.vendor.manufacturer",
                        "ro.product.odm.manufacturer",
                    ],
                ),
                brand: crate::device::real_product_value(
                    &props,
                    "ro.product.brand",
                    &["ro.product.vendor.brand", "ro.product.odm.brand"],
                ),
                market_name: props
                    .get("ro.product.marketname")
                    .filter(|value| !value.trim().is_empty())
                    .cloned()
                    .unwrap_or_default(),
                model: crate::device::real_product_value(
                    &props,
                    "ro.product.model",
                    &["ro.product.vendor.model", "ro.product.odm.model"],
                ),
                device: crate::device::real_product_value(
                    &props,
                    "ro.product.device",
                    &["ro.product.vendor.device", "ro.product.odm.device"],
                ),
                codename: crate::device::real_codename(&props),
                board: prop_or_unknown(&props, "ro.product.board"),
                hardware: prop_or_unknown(&props, "ro.hardware"),
                imeis,
            },
            android: AndroidInfo {
                android_version: prop_or_unknown(&props, "ro.build.version.release"),
                api_level: prop_or_unknown(&props, "ro.build.version.sdk"),
                build_number: prop_or_unknown(&props, "ro.build.display.id"),
                build_fingerprint: prop_or_unknown(&props, "ro.build.fingerprint"),
                security_patch: prop_or_unknown(&props, "ro.build.version.security_patch"),
                kernel_version,
            },
            cpu: CpuInfo {
                architecture: prop_or_unknown(&props, "ro.product.cpu.abi"),
                supported_abis: parse_supported_abis(&props),
            },
            ram,
            storage,
            battery: parse_battery_info(&battery_output),
            security: SecurityInfo {
                selinux_status,
                root_status,
                bootloader_status: parse_bootloader_status(&props),
            },
        })
    }

    pub async fn read_usage(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
    ) -> Result<DeviceUsage, AppError> {
        let ram: Option<RamInfo> = self
            .shell(executable, &device.serial_number, "cat /proc/meminfo")
            .await
            .ok()
            .and_then(|output| parse_ram_info(&output));

        // Sample /proc/stat twice with a small gap in a single shell call; the
        // per-core lines are ignored (we only use the aggregate `cpu ` line).
        let cpu_usage_percent: Option<f64> = self
            .shell(
                executable,
                &device.serial_number,
                "cat /proc/stat; sleep 0.2; cat /proc/stat",
            )
            .await
            .ok()
            .and_then(|output| parse_cpu_usage(&output));

        Ok(DeviceUsage {
            cpu_usage_percent,
            ram,
        })
    }

    async fn detect_root(
        &self,
        executable: &AdbExecutable,
        serial_number: &str,
    ) -> Result<RootStatus, AppError> {
        let args: Vec<String> = shell_args(serial_number, "su -c id -u");
        let output: CommandOutput = self
            .runner
            .run_allow_failure(&executable.path, &args)
            .await?;

        if output.status_code == Some(0) && output.stdout.trim() == "0" {
            return Ok(RootStatus::Available);
        }

        Ok(RootStatus::Unavailable)
    }

    async fn shell(
        &self,
        executable: &AdbExecutable,
        serial_number: &str,
        command: &str,
    ) -> Result<String, AppError> {
        let args: Vec<String> = shell_args(serial_number, command);
        let output: CommandOutput = self.runner.run(&executable.path, &args).await?;

        Ok(output.stdout)
    }

    async fn shell_allow_failure(
        &self,
        executable: &AdbExecutable,
        serial_number: &str,
        command: &str,
    ) -> Option<String> {
        let args: Vec<String> = shell_args(serial_number, command);
        self.runner
            .run_allow_failure(&executable.path, &args)
            .await
            .ok()
            .map(|output| output.stdout)
    }

    async fn read_imeis(
        &self,
        executable: &AdbExecutable,
        serial_number: &str,
        root_available: bool,
    ) -> Vec<String> {
        // AOSP blocks `service call iphonesubinfo` / `dumpsys iphonesubinfo` for
        // the shell user on API 29+ UNLESS root is available — but not every
        // OEM honours that (e.g. OnePlus/OxygenOS API 31 returns the IMEI to the
        // shell user without root). `run_allow_failure` already swallows the
        // "Permission denied"/`fffffffc` result, so we try the commands on every
        // device instead of pre-skipping by API level (regression vs 0dbe440).
        let mut imeis: Vec<String> = Vec::new();

        if root_available {
            // Rooted: try the privileged binder call first (also works on API 29+).
            // `IPhoneSubInfo.getDeviceIdForSubscriber` requires a calling package
            // (s16) followed by the sub id (i32) — without them (or with the
            // wrong order) the binder returns `fffffffc` (hata) and the IMEI is
            // unreachable. GSI ROMs (e.g. Phh-Treble on Samsung tablets) expose
            // the IMEI this way while `getprop`/`dumpsys iphonesubinfo` are empty.
            for service in [
                "service call iphonesubinfo 1 s16 com.android.phone i32 0",
                "service call iphonesubinfo 1 s16 com.android.shell i32 0",
                "service call iphonesubinfo 1 s16 com.android.phone i32 1",
                "service call iphonesubinfo 1 s16 com.android.shell i32 1",
                "service call iphonesubinfo 1",
                "service call iphonesubinfo 2",
            ] {
                if let Some(output) = self
                    .shell_allow_failure(executable, serial_number, &format!("su -c {service}"))
                    .await
                {
                    if let Some(imei) = parse_service_call_imei(&output) {
                        if !imeis.contains(&imei) {
                            imeis.push(imei);
                        }
                    }
                }
            }
            if !imeis.is_empty() {
                return imeis;
            }
        }

        if let Some(output) = self
            .shell_allow_failure(executable, serial_number, "dumpsys iphonesubinfo")
            .await
        {
            let parsed = parse_dumpsys_imeis(&output);
            if !parsed.is_empty() {
                imeis = parsed;
            }
        }

        if imeis.is_empty() {
            for service in [
                "service call iphonesubinfo 1",
                "service call iphonesubinfo 1 s16 com.android.phone i32 1",
                "service call iphonesubinfo 2",
            ] {
                if let Some(output) = self
                    .shell_allow_failure(executable, serial_number, service)
                    .await
                {
                    if let Some(imei) = parse_service_call_imei(&output) {
                        if !imeis.contains(&imei) {
                            imeis.push(imei);
                        }
                    }
                }
            }
        }

        if imeis.is_empty() {
            for key in &[
                "ro.ril.miui.imei0",
                "ro.ril.miui.imei1",
                "persist.radio.imei1",
                "persist.radio.imei2",
                "ro.vendor.ril.imei",
            ] {
                if let Some(output) = self
                    .shell_allow_failure(executable, serial_number, &format!("getprop {}", key))
                    .await
                {
                    let value = output.trim().to_string();
                    if value.len() >= 14
                        && value.chars().all(|c| c.is_ascii_digit())
                        && value != "0"
                    {
                        if !imeis.contains(&value) {
                            imeis.push(value);
                        }
                    }
                }
            }
        }

        imeis
    }
}

impl AdbClient {
    pub async fn device_info_state(
        &self,
        app: &tauri::AppHandle,
    ) -> Result<DeviceInfoState, AppError> {
        let adb_state: AdbState = self.state(app).await?;

        if adb_state.status != AdbConnectionStatus::Connected {
            return Ok(DeviceInfoState {
                adb_state,
                info: None,
            });
        }

        let executable: AdbExecutable =
            adb_state
                .executable
                .clone()
                .ok_or_else(|| AppError::Parse {
                    message: "ADB executable was missing from the connected state.".to_string(),
                    command_output: String::new(),
                })?;
        let device: AdbDevice =
            adb_state
                .selected_device
                .clone()
                .ok_or_else(|| AppError::Parse {
                    message: "Connected ADB state did not include an active device.".to_string(),
                    command_output: String::new(),
                })?;
        let reader: DeviceInfoReader = DeviceInfoReader::new(self.command_runner());
        let info: DeviceInfo = reader.read(&executable, &device).await?;

        Ok(DeviceInfoState {
            adb_state,
            info: Some(info),
        })
    }

    pub async fn device_usage(&self, app: &tauri::AppHandle) -> Result<DeviceUsage, AppError> {
        let adb_state: AdbState = self.state(app).await?;

        if adb_state.status != AdbConnectionStatus::Connected {
            return Err(AppError::Parse {
                message: "No connected device to measure usage from.".to_string(),
                command_output: String::new(),
            });
        }

        let executable: AdbExecutable =
            adb_state
                .executable
                .clone()
                .ok_or_else(|| AppError::Parse {
                    message: "ADB executable was missing from the connected state.".to_string(),
                    command_output: String::new(),
                })?;
        let device: AdbDevice =
            adb_state
                .selected_device
                .clone()
                .ok_or_else(|| AppError::Parse {
                    message: "Connected ADB state did not include an active device.".to_string(),
                    command_output: String::new(),
                })?;
        let reader: DeviceInfoReader = DeviceInfoReader::new(self.command_runner());
        let usage: DeviceUsage = reader.read_usage(&executable, &device).await?;

        Ok(usage)
    }
}

fn shell_args(serial_number: &str, command: &str) -> Vec<String> {
    vec![
        "-s".to_string(),
        serial_number.to_string(),
        "shell".to_string(),
        command.to_string(),
    ]
}

fn parse_getprop(output: &str) -> HashMap<String, String> {
    output
        .lines()
        .filter_map(parse_getprop_line)
        .collect::<HashMap<String, String>>()
}

fn parse_getprop_line(line: &str) -> Option<(String, String)> {
    let trimmed_line: &str = line.trim();

    if !trimmed_line.starts_with('[') {
        return None;
    }

    let key_end: usize = trimmed_line.find("]: [")?;
    let value_start: usize = key_end + 4;
    let value_end: usize = trimmed_line.rfind(']')?;

    if value_end < value_start {
        return None;
    }

    Some((
        trimmed_line[1..key_end].to_string(),
        trimmed_line[value_start..value_end].to_string(),
    ))
}

fn prop_or_unknown(props: &HashMap<String, String>, key: &str) -> String {
    props
        .get(key)
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "Unknown".to_string())
}

fn parse_supported_abis(props: &HashMap<String, String>) -> Vec<String> {
    props
        .get("ro.product.cpu.abilist")
        .filter(|value| !value.trim().is_empty())
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(ToString::to_string)
                .collect::<Vec<String>>()
        })
        .filter(|items| !items.is_empty())
        .unwrap_or_else(|| vec![prop_or_unknown(props, "ro.product.cpu.abi")])
}

fn parse_bootloader_status(props: &HashMap<String, String>) -> BootloaderStatus {
    if matches!(
        props.get("ro.boot.flash.locked").map(String::as_str),
        Some("1")
    ) {
        return BootloaderStatus::Locked;
    }

    if matches!(
        props.get("ro.boot.flash.locked").map(String::as_str),
        Some("0")
    ) {
        return BootloaderStatus::Unlocked;
    }

    match props.get("ro.boot.vbmeta.device_state").map(String::as_str) {
        Some("locked") => return BootloaderStatus::Locked,
        Some("unlocked") => return BootloaderStatus::Unlocked,
        _ => {}
    }

    // GSI ROMs (e.g. Phh-Treble on Samsung) don't set the AOSP props above;
    // they keep the vendor's own bootloader signals instead:
    //   - `ro.boot.verifiedbootstate` = green (locked) / orange (unlocked)
    //   - `ro.boot.warranty_bit`      = 0 (locked) / 1 (unlocked, warranty void)
    //   - `ro.boot.realme.lockstate`  = 1 (locked) / 0 (unlocked)
    if matches!(
        props.get("ro.boot.verifiedbootstate").map(String::as_str),
        Some("orange")
    ) || matches!(
        props.get("ro.boot.warranty_bit").map(String::as_str),
        Some("1")
    ) || matches!(
        props.get("ro.boot.realme.lockstate").map(String::as_str),
        Some("0")
    ) {
        return BootloaderStatus::Unlocked;
    }

    if matches!(
        props.get("ro.boot.verifiedbootstate").map(String::as_str),
        Some("green")
    ) || matches!(
        props.get("ro.boot.warranty_bit").map(String::as_str),
        Some("0")
    ) {
        return BootloaderStatus::Locked;
    }

    BootloaderStatus::Unknown
}

fn parse_dumpsys_imeis(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();

            if !trimmed.to_ascii_lowercase().contains("imei") {
                return None;
            }

            let value = trimmed.split(':').nth(1)?;
            let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();

            if digits.len() < 14 {
                return None;
            }

            Some(digits)
        })
        .collect()
}

fn parse_service_call_imei(output: &str) -> Option<String> {
    let hex_words: Vec<&str> = output
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with("0x") {
                return None;
            }
            let colon_pos = trimmed.find(':')?;
            let before_quote = trimmed[colon_pos + 2..].split('\'').next()?;
            Some(before_quote)
        })
        .flat_map(|part| part.split_whitespace())
        .collect();

    let mut imei = String::new();

    for word in &hex_words {
        if word.len() != 8 {
            continue;
        }
        let value = match u32::from_str_radix(word, 16) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let bytes = value.to_le_bytes();
        let code1 = u16::from_le_bytes([bytes[0], bytes[1]]);
        let code2 = u16::from_le_bytes([bytes[2], bytes[3]]);

        // The binder reply may embed the parcel status word (0x00000000), the
        // string length (0x0000000f) and a trailing terminator (0x00000000).
        // Skip zero code units instead of bailing out on them, otherwise those
        // header words would end the scan before the IMEI digits are reached.
        for code in [code1, code2] {
            if code == 0 {
                continue;
            }
            if let Some(ch) = char::from_u32(code as u32) {
                if ch.is_ascii_digit() {
                    imei.push(ch);
                }
            }
        }
    }

    if imei.len() >= 14 {
        Some(imei)
    } else {
        None
    }
}

fn parse_storage_info(output: &str) -> Option<StorageInfo> {
    // No `skip(1)`: some busybox/old `df` variants omit the header line. The
    // header (when present) fails the numeric parse and is skipped naturally.
    output.lines().find_map(parse_df_line)
}

fn parse_df_line(line: &str) -> Option<StorageInfo> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    if parts.len() < 4 {
        return None;
    }

    let total_kb: u64 = parts.get(1)?.parse::<u64>().ok()?;
    let available_kb: u64 = parts.get(3)?.parse::<u64>().ok()?;

    Some(StorageInfo {
        total_bytes: total_kb.saturating_mul(1024),
        available_bytes: available_kb.saturating_mul(1024),
    })
}

fn parse_ram_info(output: &str) -> Option<RamInfo> {
    let values: HashMap<String, u64> = output
        .lines()
        .filter_map(parse_meminfo_line)
        .collect::<HashMap<String, u64>>();
    let total_kb: u64 = *values.get("MemTotal")?;
    let available_kb: u64 = *values
        .get("MemAvailable")
        .or_else(|| values.get("MemFree"))?;

    Some(RamInfo {
        total_bytes: total_kb.saturating_mul(1024),
        available_bytes: available_kb.saturating_mul(1024),
    })
}

fn parse_meminfo_line(line: &str) -> Option<(String, u64)> {
    let mut parts = line.split_whitespace();
    let key: String = parts.next()?.trim_end_matches(':').to_string();
    let value: u64 = parts.next()?.parse::<u64>().ok()?;

    Some((key, value))
}

/// Computes CPU usage percent from two `/proc/stat` samples captured ~0.2s
/// apart. Only the aggregate `cpu ` line is considered; per-core `cpuN` lines
/// are ignored. Returns `None` when fewer than two valid samples are present.
fn parse_cpu_usage(output: &str) -> Option<f64> {
    let samples: Vec<(u64, u64)> = output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            if parts.next()? != "cpu" {
                return None;
            }
            let values: Vec<u64> = parts
                .filter_map(|value| value.parse::<u64>().ok())
                .collect();

            if values.len() < 4 {
                return None;
            }

            let idle: u64 =
                values.get(3).copied().unwrap_or(0) + values.get(4).copied().unwrap_or(0);
            let total: u64 = values.iter().sum();

            Some((total, idle))
        })
        .take(2)
        .collect();

    let (first_total, first_idle) = *samples.first()?;
    let (second_total, second_idle) = *samples.get(1)?;

    if second_total <= first_total {
        return None;
    }

    let total_delta: u64 = second_total - first_total;
    let idle_delta: u64 = second_idle - first_idle;

    if total_delta == 0 {
        return None;
    }

    let used: f64 = (total_delta - idle_delta) as f64 / total_delta as f64;

    Some((used * 100.0).clamp(0.0, 100.0))
}

fn parse_battery_info(output: &str) -> BatteryInfo {
    let values: HashMap<String, String> = output
        .lines()
        .filter_map(parse_battery_line)
        .collect::<HashMap<String, String>>();

    BatteryInfo {
        status: values
            .get("status")
            .and_then(|value| parse_battery_status(value)),
        level_percent: values
            .get("level")
            .and_then(|value| value.parse::<u8>().ok()),
        temperature_celsius: values
            .get("temperature")
            .and_then(|value| value.parse::<f32>().ok())
            .map(|value| value / 10.0),
        voltage_millivolts: values
            .get("voltage")
            .and_then(|value| value.parse::<u32>().ok()),
        health: values
            .get("health")
            .and_then(|value| parse_battery_health(value)),
    }
}

fn parse_battery_line(line: &str) -> Option<(String, String)> {
    let (key, value) = line.trim().split_once(':')?;

    Some((key.trim().to_string(), value.trim().to_string()))
}

fn parse_battery_status(value: &str) -> Option<String> {
    match value {
        "1" => Some("Unknown".to_string()),
        "2" => Some("Charging".to_string()),
        "3" => Some("Discharging".to_string()),
        "4" => Some("Not charging".to_string()),
        "5" => Some("Full".to_string()),
        _ => None,
    }
}

fn parse_battery_health(value: &str) -> Option<String> {
    match value {
        "1" => Some("Unknown".to_string()),
        "2" => Some("Good".to_string()),
        "3" => Some("Overheat".to_string()),
        "4" => Some("Dead".to_string()),
        "5" => Some("Over voltage".to_string()),
        "6" => Some("Unspecified failure".to_string()),
        "7" => Some("Cold".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::device::dashboard::BootloaderStatus;
    use crate::device::info::{
        parse_battery_info, parse_bootloader_status, parse_cpu_usage, parse_getprop,
        parse_ram_info, parse_service_call_imei, parse_storage_info, parse_supported_abis,
    };

    #[test]
    fn parse_service_call_imei_reads_gsi_parcel_output() {
        let output = "Result: Parcel(\n  0x00000000: 00000000 0000000f 00350033 00320036 '........3.5.6.2.'\n  0x00000010: 00320035 00300031 00310030 00340031 '5.2.1.0.0.1.1.4.'\n  0x00000020: 00340039 00000038                   '9.4.8...        ')\n";

        assert_eq!(
            parse_service_call_imei(output).as_deref(),
            Some("356252100114948")
        );
    }

    #[test]
    fn parse_service_call_imei_reads_rootless_oxygenos_output() {
        let output = "Result: Parcel(\n  0x00000000: 00000000 0000000f 00360038 00370035 '........8.6.5.7.'\n  0x00000010: 00300037 00320030 00320037 00340033 '7.0.0.2.7.2.3.4.'\n  0x00000020: 00330031 00000039                   '1.3.9...        ')\n";

        assert_eq!(
            parse_service_call_imei(output).as_deref(),
            Some("865770027234139")
        );
    }

    #[test]
    fn parse_cpu_usage_computes_delta_between_two_samples() {
        let output = "cpu  50000 100 20000 80000 5000 0 0 0 0 0\n\
cpu0 10000 20 4000 16000 1000 0 0 0 0 0\n\
cpu1 10000 20 4000 16000 1000 0 0 0 0 0\n\
cpu  60000 120 25000 85000 6000 0 0 0 0 0\n\
cpu0 12000 24 5000 17000 1200 0 0 0 0 0\n";

        let usage = parse_cpu_usage(output).expect("cpu usage should parse");

        // idle0 = 80000 + 5000 = 85000, total0 = 155100
        // idle1 = 85000 + 6000 = 91000, total1 = 176120
        // deltas: total = 21020, idle = 6000
        // used = (21020 - 6000) / 21020 = ~71.5%
        assert!((usage - 71.46).abs() < 0.1);
    }

    #[test]
    fn parse_cpu_usage_requires_two_samples() {
        assert_eq!(parse_cpu_usage("cpu 1 2 3 4 5 0 0 0 0 0\n"), None);
        assert_eq!(parse_cpu_usage(""), None);
    }

    #[test]
    fn parse_supported_abis_reads_abilist() {
        let props: HashMap<String, String> = HashMap::from([(
            "ro.product.cpu.abilist".to_string(),
            "arm64-v8a,armeabi-v7a".to_string(),
        )]);

        assert_eq!(
            parse_supported_abis(&props),
            vec!["arm64-v8a".to_string(), "armeabi-v7a".to_string()]
        );
    }

    #[test]
    fn parse_getprop_reads_general_fields() {
        let props: HashMap<String, String> =
            parse_getprop("[ro.product.brand]: [google]\n[ro.product.board]: [oriole]\n");

        assert_eq!(props.get("ro.product.brand"), Some(&"google".to_string()));
        assert_eq!(props.get("ro.product.board"), Some(&"oriole".to_string()));
    }

    #[test]
    fn parse_battery_info_reads_health_and_status() {
        let battery = parse_battery_info(
            "level: 75\nstatus: 3\ntemperature: 305\nvoltage: 3990\nhealth: 2\n",
        );

        assert_eq!(battery.level_percent, Some(75));
        assert_eq!(battery.status, Some("Discharging".to_string()));
        assert_eq!(battery.temperature_celsius, Some(30.5));
        assert_eq!(battery.voltage_millivolts, Some(3990));
        assert_eq!(battery.health, Some("Good".to_string()));
    }

    #[test]
    fn parse_ram_info_uses_memavailable() {
        let ram =
            parse_ram_info("MemTotal: 4096 kB\nMemAvailable: 2048 kB\n").expect("ram should parse");

        assert_eq!(ram.total_bytes, 4_194_304);
        assert_eq!(ram.available_bytes, 2_097_152);
    }

    #[test]
    fn parse_storage_info_reads_data_partition() {
        let storage = parse_storage_info(
            "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/dm-8 2000 1200 800 60% /data\n",
        )
        .expect("storage should parse");

        assert_eq!(storage.total_bytes, 2_048_000);
        assert_eq!(storage.available_bytes, 819_200);
    }

    #[test]
    fn parse_bootloader_status_reads_vbmeta_state() {
        let props: HashMap<String, String> = HashMap::from([(
            "ro.boot.vbmeta.device_state".to_string(),
            "locked".to_string(),
        )]);

        assert!(matches!(
            parse_bootloader_status(&props),
            BootloaderStatus::Locked
        ));
    }
}
