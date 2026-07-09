/// Build the ADB argument prefix that targets a specific device.
///
/// Result: `["-s", <serial>]`.
pub fn device_prefix(serial_number: &str) -> Vec<String> {
    vec!["-s".to_string(), serial_number.to_string()]
}

/// Build the ADB argument vector for a shell command on a specific device.
///
/// Result: `["-s", <serial>, "shell", <command>]`.
pub fn shell_command(serial_number: &str, command: &str) -> Vec<String> {
    let mut args: Vec<String> = device_prefix(serial_number);
    args.push("shell".to_string());
    args.push(command.to_string());
    args
}
