use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::adb::client::AdbClient;
use crate::adb::types::{AdbConnectionStatus, AdbDevice, AdbExecutable, AdbState};
use crate::errors::AppError;
use crate::utils::command_runner::{CommandOutput, CommandRunner};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RootStatus {
    Available,
    Unavailable,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BootloaderStatus {
    Locked,
    Unlocked,
    Unknown,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSummary {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamSummary {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatterySummary {
    pub level_percent: Option<u8>,
    pub status: Option<String>,
    pub temperature_celsius: Option<f32>,
    pub voltage_millivolts: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub device_name: String,
    pub manufacturer: String,
    pub model: String,
    pub android_version: String,
    pub api_level: String,
    pub serial_number: String,
    pub root_status: RootStatus,
    pub bootloader_status: BootloaderStatus,
    pub storage: Option<StorageSummary>,
    pub ram: Option<RamSummary>,
    pub battery: BatterySummary,
    pub device_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub adb_state: AdbState,
    pub summary: Option<DashboardSummary>,
}

pub struct DashboardReader<'a> {
    runner: &'a CommandRunner,
}

impl<'a> DashboardReader<'a> {
    pub fn new(runner: &'a CommandRunner) -> Self {
        Self { runner }
    }

    pub async fn read(
        &self,
        executable: &AdbExecutable,
        device: &AdbDevice,
    ) -> Result<DashboardSummary, AppError> {
        let props_output: String = self
            .shell(executable, &device.serial_number, "getprop")
            .await?;
        let props: HashMap<String, String> = parse_getprop(&props_output);
        let root_status: RootStatus = self.detect_root(executable, &device.serial_number).await?;
        let bootloader_status: BootloaderStatus = parse_bootloader_status(&props);
        let storage: Option<StorageSummary> = self
            .shell(executable, &device.serial_number, "df -k /data")
            .await
            .ok()
            .and_then(|output| parse_storage_summary(&output));
        let ram: Option<RamSummary> = self
            .shell(executable, &device.serial_number, "cat /proc/meminfo")
            .await
            .ok()
            .and_then(|output| parse_ram_summary(&output));
        let battery_output: String = self
            .shell(executable, &device.serial_number, "dumpsys battery")
            .await?;
        let battery: BatterySummary = parse_battery_summary(&battery_output);
        let manufacturer: String = crate::device::real_product_value(
            &props,
            "ro.product.manufacturer",
            &[
                "ro.product.vendor.manufacturer",
                "ro.product.odm.manufacturer",
            ],
        );
        let model: String = crate::device::real_product_value(
            &props,
            "ro.product.model",
            &["ro.product.vendor.model", "ro.product.odm.model"],
        );
        let device_type: String = detect_device_type(&props);

        Ok(DashboardSummary {
            device_name: format_device_name(&manufacturer, &model),
            manufacturer,
            model,
            android_version: prop_or_unknown(&props, "ro.build.version.release"),
            api_level: prop_or_unknown(&props, "ro.build.version.sdk"),
            serial_number: device.serial_number.clone(),
            root_status,
            bootloader_status,
            storage,
            ram,
            battery,
            device_type,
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
}

impl AdbClient {
    pub async fn dashboard_state(
        &self,
        app: &tauri::AppHandle,
    ) -> Result<DashboardState, AppError> {
        let adb_state: AdbState = self.state(app).await?;

        if adb_state.status != AdbConnectionStatus::Connected {
            return Ok(DashboardState {
                adb_state,
                summary: None,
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
        let reader: DashboardReader = DashboardReader::new(self.command_runner());
        let summary: DashboardSummary = reader.read(&executable, &device).await?;

        Ok(DashboardState {
            adb_state,
            summary: Some(summary),
        })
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

fn detect_device_type(props: &HashMap<String, String>) -> String {
    let characteristics: &str = props
        .get("ro.build.characteristics")
        .map(String::as_str)
        .unwrap_or("");
    if characteristics.contains("tablet") {
        return "tablet".to_string();
    }
    let density: &str = props
        .get("ro.sf.lcd_density")
        .map(String::as_str)
        .unwrap_or("");
    if let Ok(dpi) = density.parse::<u16>() {
        if dpi < 280 {
            return "tablet".to_string();
        }
    }
    "phone".to_string()
}

fn format_device_name(manufacturer: &str, model: &str) -> String {
    if manufacturer.eq_ignore_ascii_case(model) {
        return model.to_string();
    }

    format!("{manufacturer} {model}")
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

fn parse_storage_summary(output: &str) -> Option<StorageSummary> {
    // No `skip(1)`: some busybox/old `df` variants omit the header line. The
    // header (when present) fails the numeric parse and is skipped naturally.
    output.lines().find_map(parse_df_line)
}

fn parse_df_line(line: &str) -> Option<StorageSummary> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    if parts.len() < 4 {
        return None;
    }

    let total_kb: u64 = parts.get(1)?.parse::<u64>().ok()?;
    let available_kb: u64 = parts.get(3)?.parse::<u64>().ok()?;

    Some(StorageSummary {
        total_bytes: total_kb.saturating_mul(1024),
        available_bytes: available_kb.saturating_mul(1024),
    })
}

fn parse_ram_summary(output: &str) -> Option<RamSummary> {
    let values: HashMap<String, u64> = output
        .lines()
        .filter_map(parse_meminfo_line)
        .collect::<HashMap<String, u64>>();
    let total_kb: u64 = *values.get("MemTotal")?;
    let available_kb: u64 = *values
        .get("MemAvailable")
        .or_else(|| values.get("MemFree"))?;

    Some(RamSummary {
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

fn parse_battery_summary(output: &str) -> BatterySummary {
    let values: HashMap<String, String> = output
        .lines()
        .filter_map(parse_battery_line)
        .collect::<HashMap<String, String>>();

    BatterySummary {
        level_percent: values
            .get("level")
            .and_then(|value| value.parse::<u8>().ok()),
        status: values
            .get("status")
            .and_then(|value| parse_battery_status(value)),
        temperature_celsius: values
            .get("temperature")
            .and_then(|value| value.parse::<f32>().ok())
            .map(|value| value / 10.0),
        voltage_millivolts: values
            .get("voltage")
            .and_then(|value| value.parse::<u32>().ok()),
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::device::dashboard::{
        parse_battery_summary, parse_bootloader_status, parse_getprop, parse_ram_summary,
        parse_storage_summary, BootloaderStatus,
    };

    #[test]
    fn parse_getprop_reads_key_value_pairs() {
        let props: HashMap<String, String> =
            parse_getprop("[ro.product.manufacturer]: [Google]\n[ro.product.model]: [Pixel]\n");

        assert_eq!(
            props.get("ro.product.manufacturer"),
            Some(&"Google".to_string())
        );
        assert_eq!(props.get("ro.product.model"), Some(&"Pixel".to_string()));
    }

    #[test]
    fn parse_storage_summary_reads_df_values() {
        let summary = parse_storage_summary(
            "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/dm-8 1000 250 750 25% /data\n",
        )
        .expect("storage should parse");

        assert_eq!(summary.total_bytes, 1_024_000);
        assert_eq!(summary.available_bytes, 768_000);
    }

    #[test]
    fn parse_storage_summary_handles_headerless_busybox_df() {
        // Old/busybox `df` may not print a header row (Faz 5).
        let summary = parse_storage_summary("/dev/block/dm-8 4096 512 3584 12% /data\n")
            .expect("storage should parse");

        assert_eq!(summary.total_bytes, 4_194_304);
        assert_eq!(summary.available_bytes, 3_670_016);
    }

    #[test]
    fn parse_ram_summary_reads_meminfo_values() {
        let summary = parse_ram_summary("MemTotal: 2048 kB\nMemAvailable: 1024 kB\n")
            .expect("ram should parse");

        assert_eq!(summary.total_bytes, 2_097_152);
        assert_eq!(summary.available_bytes, 1_048_576);
    }

    #[test]
    fn parse_battery_summary_reads_core_fields() {
        let summary =
            parse_battery_summary("level: 88\nstatus: 2\ntemperature: 321\nvoltage: 4100\n");

        assert_eq!(summary.level_percent, Some(88));
        assert_eq!(summary.status, Some("Charging".to_string()));
        assert_eq!(summary.temperature_celsius, Some(32.1));
        assert_eq!(summary.voltage_millivolts, Some(4100));
    }

    #[test]
    fn parse_bootloader_status_prefers_flash_locked() {
        let props: HashMap<String, String> =
            HashMap::from([("ro.boot.flash.locked".to_string(), "0".to_string())]);

        assert!(matches!(
            parse_bootloader_status(&props),
            BootloaderStatus::Unlocked
        ));
    }

    #[test]
    fn parse_bootloader_status_reads_samsung_gsi_verifiedbootstate() {
        let props: HashMap<String, String> = HashMap::from([
            (
                "ro.boot.verifiedbootstate".to_string(),
                "orange".to_string(),
            ),
            ("ro.boot.warranty_bit".to_string(), "1".to_string()),
        ]);

        assert!(matches!(
            parse_bootloader_status(&props),
            BootloaderStatus::Unlocked
        ));
    }

    #[test]
    fn parse_bootloader_status_reads_samsung_gsi_locked() {
        let props: HashMap<String, String> = HashMap::from([
            ("ro.boot.verifiedbootstate".to_string(), "green".to_string()),
            ("ro.boot.warranty_bit".to_string(), "0".to_string()),
        ]);

        assert!(matches!(
            parse_bootloader_status(&props),
            BootloaderStatus::Locked
        ));
    }
}
