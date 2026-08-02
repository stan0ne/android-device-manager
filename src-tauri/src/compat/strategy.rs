//! Version-appropriate command strategy selection.
//!
//! Each feature that behaves differently across Android versions exposes its
//! available strategies as an enum and a function that orders them by
//! preference given the current [`DeviceCapabilities`]. Callers (e.g. the app
//! label resolver) walk the returned list and pick the first strategy whose
//! runtime probe succeeds.
//!
//! This module currently provides the skeleton for the label strategy used by
//! Faz 1; further strategies (IMEI, cache clear, ...) will be added in their
//! respective phases.

use crate::compat::capabilities::DeviceCapabilities;

/// Strategies for resolving a human-readable application label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelStrategy {
    /// `pm list packages --show-label` (API 30+; may still return empty output).
    ShowLabel,
    /// Parse the `applicationInfo{... label=...}` line from `dumpsys package`
    /// (works on API 24+; primary source for Android 7-10).
    DumpsysApplicationInfo,
    /// Pull the APK with root access and read the label from
    /// `AndroidManifest.xml` + `resources.arsc`. Works without root on many
    /// devices (the shell user can `adb pull` from `/data/app`), though some
    /// OEMs/sections may deny access — the caller must tolerate pull failures.
    /// Applied to launcher apps first (a cheap subset).
    ApkPull,
    /// Last resort: derive a readable name from the package name client-side.
    PrettyPackageName,
}

impl LabelStrategy {
    /// Ordered list of label strategies to try for this device.
    ///
    /// The first strategy whose runtime probe succeeds wins; the rest act as
    /// fallbacks. `PrettyPackageName` is always present as the final fallback.
    pub fn ordered_for(cap: &DeviceCapabilities) -> Vec<LabelStrategy> {
        let mut strategies: Vec<LabelStrategy> = Vec::new();

        if cap.supports_show_label {
            strategies.push(LabelStrategy::ShowLabel);
        }

        // dumpsys package is available on all supported versions (API 24+).
        strategies.push(LabelStrategy::DumpsysApplicationInfo);

        // APK pull works without root on many devices; applied to launcher apps
        // (a cheap subset) rather than every installed package.
        strategies.push(LabelStrategy::ApkPull);

        strategies.push(LabelStrategy::PrettyPackageName);
        strategies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cap(api: u32, root: bool) -> DeviceCapabilities {
        DeviceCapabilities {
            api_level: api,
            android_release: String::new(),
            root_available: root,
            supports_show_label: api >= 30,
            supports_cache_only_clear: false,
            imei_readable: api < 29 || root,
            storage_roots: vec![],
        }
    }

    #[test]
    fn ordered_for_modern_device_starts_with_show_label() {
        let strategies: Vec<LabelStrategy> = LabelStrategy::ordered_for(&cap(31, false));

        assert_eq!(strategies.first(), Some(&LabelStrategy::ShowLabel));
        assert!(strategies.contains(&LabelStrategy::DumpsysApplicationInfo));
        assert!(strategies.contains(&LabelStrategy::ApkPull));
        assert_eq!(strategies.last(), Some(&LabelStrategy::PrettyPackageName));
    }

    #[test]
    fn ordered_for_legacy_device_skips_show_label() {
        // Android 7 (API 24), no root.
        let strategies: Vec<LabelStrategy> = LabelStrategy::ordered_for(&cap(24, false));

        assert!(!strategies.contains(&LabelStrategy::ShowLabel));
        assert_eq!(
            strategies.first(),
            Some(&LabelStrategy::DumpsysApplicationInfo)
        );
        assert!(strategies.contains(&LabelStrategy::ApkPull));
        assert_eq!(strategies.last(), Some(&LabelStrategy::PrettyPackageName));
    }

    #[test]
    fn apk_pull_included_regardless_of_root() {
        // APK pull works without root on many devices, so it is always offered
        // (applied to launcher apps); root is not a gate.
        let rooted: Vec<LabelStrategy> = LabelStrategy::ordered_for(&cap(27, true));
        let unrooted: Vec<LabelStrategy> = LabelStrategy::ordered_for(&cap(27, false));

        assert!(rooted.contains(&LabelStrategy::ApkPull));
        assert!(unrooted.contains(&LabelStrategy::ApkPull));
        assert!(!rooted.contains(&LabelStrategy::ShowLabel));
        assert!(!unrooted.contains(&LabelStrategy::ShowLabel));
    }

    #[test]
    fn pretty_package_name_is_always_last() {
        for (api, root) in [(24, false), (29, false), (31, false), (33, true)] {
            let strategies: Vec<LabelStrategy> = LabelStrategy::ordered_for(&cap(api, root));
            assert_eq!(strategies.last(), Some(&LabelStrategy::PrettyPackageName));
        }
    }
}
