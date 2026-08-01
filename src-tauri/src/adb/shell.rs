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

/// Quote a path so it survives a shell round-trip when embedded in a command
/// string (spaces, quotes, globs, `$`…). POSIX single quotes handle everything
/// except a literal `'`, which is closed, escaped, and reopened.
pub fn shell_quote(path: &str) -> String {
    format!("'{}'", path.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::shell_quote;

    #[test]
    fn quotes_plain_path() {
        assert_eq!(shell_quote("/sdcard/Download"), "'/sdcard/Download'");
    }

    #[test]
    fn quotes_path_with_spaces() {
        assert_eq!(
            shell_quote("/sdcard/Download/install Memz.exe.exe"),
            "'/sdcard/Download/install Memz.exe.exe'"
        );
    }

    #[test]
    fn escapes_single_quotes() {
        assert_eq!(shell_quote("/sdcard/it's"), "'/sdcard/it'\\''s'");
    }
}
