use std::collections::{HashMap, HashSet};

/// Lightweight metadata extracted from `dumpsys package` output for a single package.
#[derive(Debug, Clone, Default)]
pub struct PackageMeta {
    pub version_name: String,
    pub version_code: String,
    pub installed_at: Option<u64>,
    pub label: String,
}

/// Parse `pm list packages -f` lines of the form `package:<apk_path>=<package>`.
pub fn parse_package_entries(output: &str) -> Vec<(String, String)> {
    let mut entries: Vec<(String, String)> = Vec::new();

    for line in output.lines() {
        let trimmed: &str = line.trim();

        if !trimmed.starts_with("package:") {
            continue;
        }

        let rest: &str = &trimmed["package:".len()..];

        if let Some(eq) = rest.rfind('=') {
            let path: String = rest[..eq].to_string();
            let package: String = rest[eq + 1..].to_string();

            if !package.is_empty() {
                entries.push((package, path));
            }
        }
    }

    entries
}

/// Parse `pm list packages --show-label` output.
///
/// Each line is `package:<name> label:<label>` (or tab-separated on some Android
/// versions). The separator between the package token and the `label:` token can
/// be one or more whitespace characters (space, tab, etc.), so we scan for the
/// last occurrence of `label:` that is preceded by whitespace rather than doing a
/// simple `find(" label:")`.
pub fn parse_show_label(output: &str) -> std::collections::HashMap<String, String> {
    let mut map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for line in output.lines() {
        let trimmed: &str = line.trim();
        if let Some(rest) = trimmed.strip_prefix("package:") {
            if let Some((pkg, label)) = split_show_label(rest) {
                if !pkg.is_empty() && !label.is_empty() {
                    map.insert(pkg.to_string(), label.to_string());
                }
            }
        }
    }
    map
}

/// Split the `<package_name><whitespace>label:<label>` portion of a
/// `pm list packages --show-label` line into `(package_name, label)`.
///
/// This is tolerant of any combination of spaces and tabs between the package
/// name and the `label:` token, which varies across Android versions.
fn split_show_label(rest: &str) -> Option<(&str, &str)> {
    // Find every occurrence of "label:" and accept the first one that is
    // immediately preceded by a whitespace character (or is at the start).
    let needle = "label:";
    let mut search_from = 0usize;
    while let Some(pos) = rest[search_from..].find(needle) {
        let abs_pos = search_from + pos;
        let preceded_by_ws = abs_pos == 0
            || rest
                .as_bytes()
                .get(abs_pos - 1)
                .map_or(false, |b| b.is_ascii_whitespace());
        if preceded_by_ws {
            let pkg = rest[..abs_pos].trim();
            let label = rest[abs_pos + needle.len()..].trim();
            return Some((pkg, label));
        }
        search_from = abs_pos + needle.len();
    }
    None
}

/// Parse a plain `pm list packages` variant where each line is `package:<name>`.
pub fn parse_package_names(output: &str) -> HashSet<String> {
    let mut names: HashSet<String> = HashSet::new();

    for line in output.lines() {
        let trimmed: &str = line.trim();

        if let Some(name) = trimmed.strip_prefix("package:") {
            let name: &str = name.trim();
            if !name.is_empty() {
                names.insert(name.to_string());
            }
        }
    }

    names
}

/// Parse `pm path <pkg>` output of the form `package:<apk_path>`.
pub fn parse_pm_path(output: &str) -> Option<String> {
    for line in output.lines() {
        let trimmed: &str = line.trim();

        if let Some(rest) = trimmed.strip_prefix("package:") {
            let path: &str = rest.trim();
            if !path.is_empty() {
                return Some(path.to_string());
            }
        }
    }

    None
}

/// Parse a full `dumpsys package` dump into per-package metadata.
///
/// Each package block begins with `Package [<pkg>] (...):`. Version, version code
/// and first install time are captured for the most recent occurrence of each key.
pub fn parse_dumpsys_packages(output: &str) -> HashMap<String, PackageMeta> {
    let mut map: HashMap<String, PackageMeta> = HashMap::new();
    let mut current: Option<String> = None;

    for line in output.lines() {
        let trimmed: &str = line.trim();

        if let Some(package) = extract_package_header(trimmed) {
            current = Some(package);
            continue;
        }

        let Some(package) = current.clone() else {
            continue;
        };

        if let Some(value) = trimmed.strip_prefix("versionName=") {
            entry(&mut map, &package).version_name = value.trim().to_string();
        } else if let Some(value) = trimmed.strip_prefix("versionName:") {
            entry(&mut map, &package).version_name = value.trim().to_string();
        } else if let Some(value) = trimmed.strip_prefix("versionCode=") {
            let digits: String = value.chars().take_while(|c| c.is_ascii_digit()).collect();
            entry(&mut map, &package).version_code = digits;
        } else if let Some(value) = trimmed.strip_prefix("versionCode:") {
            let digits: String = value.chars().take_while(|c| c.is_ascii_digit()).collect();
            entry(&mut map, &package).version_code = digits;
        } else if let Some(value) = trimmed.strip_prefix("firstInstallTime=") {
            entry(&mut map, &package).installed_at = parse_timestamp(value);
        } else if let Some(value) = trimmed.strip_prefix("firstInstallTime:") {
            entry(&mut map, &package).installed_at = parse_timestamp(value.trim());
        } else if trimmed.starts_with("applicationInfo") {
            // `applicationInfo=ApplicationInfo{...}` on most versions; some OEMs
            // use a colon form `applicationInfo: ApplicationInfo{...}`. Either
            // way the label sits inside the braces on the same line.
            if let Some(label) = extract_label_from_line(trimmed) {
                entry(&mut map, &package).label = label;
            }
        } else {
            // Some Android/OEM versions put label on a separate line
            if let Some(label) = extract_label_from_line(trimmed) {
                let meta: &mut PackageMeta = entry(&mut map, &package);
                if meta.label.is_empty() {
                    meta.label = label;
                }
            }
        }
    }

    map
}

/// Extract label value from a line containing `label=` or `label:`.
/// Handles comma-separated fields, quotes, and various spacing.
fn extract_label_from_line(line: &str) -> Option<String> {
    let trimmed: &str = line.trim();
    for needle in &["label=", "label:"] {
        if let Some(pos) = trimmed.find(needle) {
            let after: &str = &trimmed[pos + needle.len()..];
            // Take up to comma, closing brace, or end
            let value: &str = after
                .split(|c| c == ',' || c == '}' || c == ')')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"')
                .trim();
            if !value.is_empty()
                && !value.starts_with("0x")
                && !value.chars().all(|c| c.is_ascii_digit())
            {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// Parse `enabled=` from a single package `dumpsys` dump.
///
/// The first occurrence reflects the package's own state. Android reports this as
/// `enabled=1` (enabled), `enabled=2`/`enabled=0` (disabled) or as a boolean string.
pub fn parse_enabled(output: &str) -> bool {
    for line in output.lines() {
        if let Some(pos) = line.find("enabled=") {
            let after: &str = &line[pos + "enabled=".len()..];
            let token: &str = after
                .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                .next()
                .unwrap_or("")
                .trim();

            return matches!(token, "1" | "true" | "3");
        }
    }

    true
}

fn entry<'a>(map: &'a mut HashMap<String, PackageMeta>, package: &str) -> &'a mut PackageMeta {
    map.entry(package.to_string()).or_default()
}

fn extract_package_header(line: &str) -> Option<String> {
    let start: usize = line.find("Package [")?;
    let after: &str = &line[start + "Package [".len()..];
    let end: usize = after.find(']')?;
    let package: &str = after[..end].trim();

    if package.is_empty() {
        None
    } else {
        Some(package.to_string())
    }
}

/// Parse a `firstInstallTime` value from `dumpsys package`.
///
/// Android versions differ in their output format:
/// - API 29 (and some others): date string like `2024-01-15 10:30:00`
/// - API 30+: epoch milliseconds like `1705318200000`
///
/// This function handles both.
fn parse_timestamp(value: &str) -> Option<u64> {
    let trimmed: &str = value.trim();

    // Try epoch millis first: all-ascii-digit string
    if trimmed.chars().all(|c| c.is_ascii_digit()) {
        return trimmed.parse::<u64>().ok();
    }

    // Try date format: YYYY-MM-DD HH:MM:SS (or YYYY-MM-DD)
    let parts: Vec<&str> = trimmed
        .split(|c: char| c == '-' || c == ' ' || c == ':')
        .collect();
    if parts.len() >= 3 {
        let y: i64 = parts[0].parse().ok()?;
        let m: i64 = parts[1].parse().ok()?;
        let d: i64 = parts[2].parse().ok()?;
        let hh: i64 = parts.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
        let mm: i64 = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let ss: i64 = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0);

        let days: i64 = days_from_civil(y, m, d);
        let secs: i64 = days * 86400 + hh * 3600 + mm * 60 + ss;
        Some((secs as u64) * 1000)
    } else {
        None
    }
}

/// Convert a civil date (proleptic Gregorian) to days since epoch (1970-01-01 = 0).
///
/// Based on Howard Hinnant's algorithm.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_timestamp_handles_epoch_millis() {
        assert_eq!(parse_timestamp("1690000000000"), Some(1_690_000_000_000));
    }

    #[test]
    fn parse_timestamp_handles_date_format() {
        // 2024-01-15 10:30:00 UTC = 1705314600000 ms
        assert_eq!(
            parse_timestamp("2024-01-15 10:30:00"),
            Some(1_705_314_600_000)
        );
    }

    #[test]
    fn parse_timestamp_handles_date_only() {
        // 2024-06-15 00:00:00 UTC
        let ts = parse_timestamp("2024-06-15").unwrap();
        assert!(ts > 1_700_000_000_000);
    }

    #[test]
    fn parse_timestamp_returns_none_for_garbage() {
        assert_eq!(parse_timestamp("not-a-date"), None);
    }

    #[test]
    fn parse_package_entries_splits_path_and_name() {
        let output: &str = "package:/data/app/com.example-1/base.apk=com.example\npackage:/system/priv-app/com.android/foo.apk=com.android.foo\n";

        let entries: Vec<(String, String)> = parse_package_entries(output);

        assert_eq!(
            entries,
            vec![
                (
                    "com.example".to_string(),
                    "/data/app/com.example-1/base.apk".to_string()
                ),
                (
                    "com.android.foo".to_string(),
                    "/system/priv-app/com.android/foo.apk".to_string()
                ),
            ]
        );
    }

    #[test]
    fn parse_dumpsys_packages_reads_versions_and_install_time() {
        let output: &str = "  Package [com.example] (abc):\n    versionName=1.2.3\n    versionCode=42\n    firstInstallTime=1690000000000\n    applicationInfo=ApplicationInfo{abc123 com.example, label=My App, icon=0x7f}\n";

        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(output);
        let meta: &PackageMeta = map.get("com.example").expect("package should be present");

        assert_eq!(meta.version_name, "1.2.3");
        assert_eq!(meta.version_code, "42");
        assert_eq!(meta.installed_at, Some(1_690_000_000_000));
        assert_eq!(meta.label, "My App");
    }

    #[test]
    fn parse_enabled_reads_package_level_state() {
        let output: &str = "  Package [com.example] (abc):\n    enabled=false\n";

        assert!(!parse_enabled(output));
    }

    #[test]
    fn parse_enabled_reads_integer_state() {
        assert!(parse_enabled(
            "    User 0: installed=true enabled=1 instant=false"
        ));
        assert!(!parse_enabled(
            "    User 0: installed=true enabled=2 instant=false"
        ));
        assert!(parse_enabled("    enabled=true\n"));
        assert!(!parse_enabled("    enabled=0\n"));
    }

    #[test]
    fn parse_show_label_handles_space_separator() {
        let output = "package:com.amazon.mShop.android.shopping label:Amazon Shopping\npackage:com.example.app label:Example App\n";
        let map = parse_show_label(output);
        assert_eq!(
            map.get("com.amazon.mShop.android.shopping")
                .map(|s| s.as_str()),
            Some("Amazon Shopping")
        );
        assert_eq!(
            map.get("com.example.app").map(|s| s.as_str()),
            Some("Example App")
        );
    }

    #[test]
    fn parse_show_label_handles_tab_separator() {
        // Some Android versions use a tab between package name and label:
        let output = "package:com.amazon.mShop.android.shopping\tlabel:Amazon Shopping\n";
        let map = parse_show_label(output);
        assert_eq!(
            map.get("com.amazon.mShop.android.shopping")
                .map(|s| s.as_str()),
            Some("Amazon Shopping")
        );
    }

    #[test]
    fn parse_show_label_skips_lines_without_label() {
        // Android 10 output has no label: token at all
        let output = "package:com.example.app\npackage:com.other.app\n";
        let map = parse_show_label(output);
        assert!(map.is_empty());
    }

    #[test]
    fn parse_show_label_ignores_label_in_package_name() {
        // A hypothetical package name containing "label:" should not be misidentified
        // because it is NOT preceded by whitespace.
        let output = "package:com.some.label:weird label:Real Label\n";
        let map = parse_show_label(output);
        assert_eq!(
            map.get("com.some.label:weird").map(|s| s.as_str()),
            Some("Real Label")
        );
    }

    const FIXTURE_DUMPSYS_API24: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api24.txt");
    const FIXTURE_DUMPSYS_API26: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api26.txt");
    const FIXTURE_DUMPSYS_API28: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api28.txt");
    const FIXTURE_DUMPSYS_API30: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api30.txt");
    const FIXTURE_DUMPSYS_API31: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api31.txt");
    const FIXTURE_SHOW_LABEL_API31: &str =
        include_str!("../../tests/fixtures/pm_list_show_label_api31.txt");

    #[test]
    fn fixture_api24_parses_labels_from_separate_lines() {
        // Android 7 (API 24): label on its own line, date-formatted timestamps.
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API24);

        assert_eq!(map.get("com.android.dialer").unwrap().label, "Phone");
        assert_eq!(map.get("com.android.mms").unwrap().label, "Messages");
        assert_eq!(
            map.get("com.android.calculator2").unwrap().label,
            "Calculator"
        );
        assert_eq!(map.get("com.example.terminal").unwrap().label, "");
    }

    #[test]
    fn fixture_api26_parses_labels_from_application_info() {
        // Android 8 (API 26): label inline in applicationInfo= line, epoch timestamps.
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API26);

        assert_eq!(map.get("com.android.systemui").unwrap().label, "System UI");
        assert_eq!(map.get("com.android.settings").unwrap().label, "Settings");
        assert_eq!(
            map.get("com.example.messenger").unwrap().label,
            "Example Messenger"
        );
        assert_eq!(
            map.get("org.mozilla.firefox").unwrap().label,
            "Firefox Browser"
        );
        assert_eq!(map.get("com.example.unlabeled").unwrap().label, "");
    }

    #[test]
    fn fixture_api28_handles_quoted_labels() {
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API28);

        assert_eq!(map.get("com.spotify.music").unwrap().label, "Spotify");
        assert_eq!(map.get("com.trello").unwrap().label, "Trello");
        assert_eq!(map.get("com.example.quoted").unwrap().label, "Quoted Label");
    }

    #[test]
    fn fixture_api30_skips_hex_label_resources() {
        // Android 11 (API 30): 0x-prefixed values are resource ids, not labels.
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API30);

        assert_eq!(map.get("com.android.chrome").unwrap().label, "Chrome");
        assert_eq!(
            map.get("com.google.android.apps.docs").unwrap().label,
            "Docs"
        );
        assert_eq!(map.get("com.example.hexlabel").unwrap().label, "");
    }

    #[test]
    fn fixture_api31_parses_labels_from_application_info() {
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API31);

        assert_eq!(
            map.get("com.google.android.youtube").unwrap().label,
            "YouTube"
        );
        assert_eq!(map.get("com.whatsapp").unwrap().label, "WhatsApp");
        assert_eq!(map.get("com.facebook.katana").unwrap().label, "Facebook");
    }

    #[test]
    fn fixture_show_label_api31_maps_package_to_label() {
        let map: HashMap<String, String> = parse_show_label(FIXTURE_SHOW_LABEL_API31);

        assert_eq!(
            map.get("com.google.android.youtube").map(|s| s.as_str()),
            Some("YouTube")
        );
        assert_eq!(
            map.get("com.whatsapp").map(|s| s.as_str()),
            Some("WhatsApp")
        );
        assert_eq!(
            map.get("com.instagram.android").map(|s| s.as_str()),
            Some("Instagram")
        );
        assert_eq!(
            map.get("com.google.android.apps.maps").map(|s| s.as_str()),
            Some("Maps")
        );
        // Placeholder labels (package == label, or numeric) are still parsed;
        // filtering happens later in the label resolver.
        assert_eq!(
            map.get("com.example.unlabeled").map(|s| s.as_str()),
            Some("com.example.unlabeled")
        );
        assert_eq!(
            map.get("com.example.numeric").map(|s| s.as_str()),
            Some("12345")
        );
    }

    const FIXTURE_DUMPSYS_API31_COLON: &str =
        include_str!("../../tests/fixtures/dumpsys_package_api31_colon.txt");

    #[test]
    fn fixture_api31_colon_forms_are_parsed() {
        // Some OEMs emit `applicationInfo:` / `firstInstallTime:` with a colon
        // and `versionCode=` with trailing minSdk/targetSdk noise.
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(FIXTURE_DUMPSYS_API31_COLON);

        let colon: &PackageMeta = map.get("com.example.colonform").unwrap();
        assert_eq!(colon.label, "Colon Form");
        assert_eq!(colon.version_name, "3.1.4");
        assert_eq!(colon.version_code, "314");
        assert!(colon.installed_at.is_some());

        let extras: &PackageMeta = map.get("com.example.versionextras").unwrap();
        assert_eq!(extras.label, "Version Extras");
        assert_eq!(extras.version_name, "2.0 (release)");
        assert_eq!(extras.version_code, "200");
        assert!(extras.installed_at.is_some());
    }

    #[test]
    fn parse_dumpsys_packages_resists_malformed_output() {
        // Garbage, partial headers, and truncated dumps must not panic and must
        // not bleed fields across unrelated lines.
        let output: String = String::from("DUMP OF SERVICE package:\n")
            + "  Package [com.first] (a):\n"
            + "    versionName=1.0\n"
            + "    some unrelated line without equals\n"
            + "    versionCode=10 extra\n"
            + "  Package [com.second] (b):\n"
            + "    versionName=\n"
            + "    versionCode=not-a-number\n"
            + "  broken line without header\n"
            + "  Package [] (c):\n"
            + "  [weird] line\n";

        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(&output);

        let first: &PackageMeta = map.get("com.first").unwrap();
        assert_eq!(first.version_name, "1.0");
        assert_eq!(first.version_code, "10");
        assert_eq!(first.label, "");

        let second: &PackageMeta = map.get("com.second").unwrap();
        assert_eq!(second.version_name, "");
        assert_eq!(second.version_code, "");

        assert!(!map.contains_key(""));
        assert!(!map.contains_key("weird"));
    }

    #[test]
    fn parse_dumpsys_packages_ignores_version_before_first_header() {
        // versionName appearing before any `Package [` header must be dropped.
        let output: String =
            String::from("versionName=1.0\n") + "Package [com.real] (x):\n" + "  versionName=2.0\n";
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(&output);
        assert_eq!(map.get("com.real").unwrap().version_name, "2.0");
    }

    #[test]
    fn parse_dumpsys_packages_keeps_last_version_fields() {
        // Duplicated keys within one block resolve to the most recent value.
        let output: String = String::from("Package [com.last] (z):\n")
            + "  versionName=1.0\n"
            + "  versionName=2.5\n"
            + "  versionCode=10\n"
            + "  versionCode=25\n";
        let map: HashMap<String, PackageMeta> = parse_dumpsys_packages(&output);
        let meta: &PackageMeta = map.get("com.last").unwrap();
        assert_eq!(meta.version_name, "2.5");
        assert_eq!(meta.version_code, "25");
    }
}
