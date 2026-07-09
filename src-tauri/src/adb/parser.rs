use crate::adb::types::{AdbDevice, AdbDeviceState, AdbVersion};
use crate::errors::AppError;

pub struct AdbParser;

impl AdbParser {
    pub fn parse_version(output: &str) -> Result<AdbVersion, AppError> {
        let lines: Vec<String> = output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect();

        let version_line: String = lines.first().cloned().ok_or_else(|| AppError::Parse {
            message: "ADB version output was empty.".to_string(),
            command_output: output.to_string(),
        })?;

        Ok(AdbVersion {
            version_line,
            details: lines.into_iter().skip(1).collect(),
        })
    }

    pub fn parse_devices(output: &str) -> Result<Vec<AdbDevice>, AppError> {
        let mut lines = output.lines();
        let header: Option<&str> = lines.next();

        if !matches!(header, Some(value) if value.trim().starts_with("List of devices attached")) {
            return Err(AppError::Parse {
                message: "ADB devices output did not include the expected header.".to_string(),
                command_output: output.to_string(),
            });
        }

        let devices: Vec<AdbDevice> = lines
            .filter_map(|line| Self::parse_device_line(line))
            .collect();

        Ok(devices)
    }

    fn parse_device_line(line: &str) -> Option<AdbDevice> {
        let trimmed_line: &str = line.trim();

        if trimmed_line.is_empty() {
            return None;
        }

        let parts: Vec<&str> = trimmed_line.split_whitespace().collect();
        let serial_number: &str = parts.first()?;
        let raw_state: &str = parts.get(1).copied().unwrap_or("unknown");
        let description: Option<String> = Self::parse_description(&parts);

        Some(AdbDevice {
            serial_number: serial_number.to_string(),
            state: Self::parse_device_state(raw_state),
            description,
        })
    }

    fn parse_description(parts: &[&str]) -> Option<String> {
        if parts.len() <= 2 {
            return None;
        }

        Some(parts[2..].join(" "))
    }

    fn parse_device_state(value: &str) -> AdbDeviceState {
        match value {
            "device" => AdbDeviceState::Connected,
            "unauthorized" => AdbDeviceState::Unauthorized,
            "offline" => AdbDeviceState::Offline,
            "recovery" => AdbDeviceState::Recovery,
            "sideload" => AdbDeviceState::Sideload,
            "bootloader" => AdbDeviceState::Bootloader,
            _ => AdbDeviceState::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::adb::parser::AdbParser;
    use crate::adb::types::AdbDeviceState;

    #[test]
    fn parse_version_reads_version_line_and_details() {
        let output: &str = "Android Debug Bridge version 1.0.41\nVersion 36.0.0\n";
        let version = AdbParser::parse_version(output).expect("version output should parse");

        assert_eq!(version.version_line, "Android Debug Bridge version 1.0.41");
        assert_eq!(version.details, vec!["Version 36.0.0"]);
    }

    #[test]
    fn parse_devices_reads_connected_unauthorized_and_offline_devices() {
        let output: &str = "\
List of devices attached
abc123 device product:test model:Pixel device:panther
def456 unauthorized
ghi789 offline
";
        let devices = AdbParser::parse_devices(output).expect("devices output should parse");

        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].serial_number, "abc123");
        assert_eq!(devices[0].state, AdbDeviceState::Connected);
        assert_eq!(
            devices[0].description,
            Some("product:test model:Pixel device:panther".to_string())
        );
        assert_eq!(devices[1].state, AdbDeviceState::Unauthorized);
        assert_eq!(devices[2].state, AdbDeviceState::Offline);
    }

    #[test]
    fn parse_devices_rejects_unexpected_header() {
        let output: &str = "unexpected output";
        let result = AdbParser::parse_devices(output);

        assert!(result.is_err());
    }
}
