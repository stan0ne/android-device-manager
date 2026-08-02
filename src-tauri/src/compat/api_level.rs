//! Android API level (`ro.build.version.sdk`) detection and version-gated
//! predicates.
//!
//! `AndroidApiLevel` is constructed from a parsed `getprop` map so the caller
//! can batch a single `getprop` call and feed multiple consumers from it.

use std::collections::HashMap;

/// Wraps a numeric Android API level (e.g. `24` => Android 7.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AndroidApiLevel(pub u32);

impl AndroidApiLevel {
    /// Build an `AndroidApiLevel` from a `getprop` key/value map.
    pub fn from_props(props: &HashMap<String, String>) -> Self {
        let level: u32 = props
            .get("ro.build.version.sdk")
            .and_then(|value| value.trim().parse::<u32>().ok())
            .unwrap_or(0);

        Self(level)
    }

    /// The raw API level number.
    pub fn value(self) -> u32 {
        self.0
    }

    /// `pm list packages --show-label` is available on API 30+ (Android 11+).
    pub fn supports_show_label(self) -> bool {
        self.0 >= 30
    }

    /// `dumpsys iphonesubinfo` / `service call iphonesubinfo` are blocked for
    /// the shell user on API 29+ (Android 10+) without root.
    pub fn imei_shell_blocked(self) -> bool {
        self.0 >= 29
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn from_props_reads_sdk_int() {
        let props: HashMap<String, String> =
            HashMap::from([("ro.build.version.sdk".to_string(), "31".to_string())]);

        assert_eq!(AndroidApiLevel::from_props(&props).value(), 31);
    }

    #[test]
    fn from_props_defaults_to_zero_on_garbage() {
        let props: HashMap<String, String> = HashMap::from([(
            "ro.build.version.sdk".to_string(),
            "not-a-number".to_string(),
        )]);

        assert_eq!(AndroidApiLevel::from_props(&props).value(), 0);
    }

    #[test]
    fn supports_show_label_only_on_api_30_plus() {
        assert!(!AndroidApiLevel(29).supports_show_label());
        assert!(AndroidApiLevel(30).supports_show_label());
        assert!(AndroidApiLevel(33).supports_show_label());
    }

    #[test]
    fn imei_shell_blocked_on_api_29_plus() {
        assert!(!AndroidApiLevel(28).imei_shell_blocked());
        assert!(AndroidApiLevel(29).imei_shell_blocked());
        assert!(AndroidApiLevel(31).imei_shell_blocked());
    }
}
