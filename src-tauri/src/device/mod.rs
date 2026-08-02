pub mod battery;
pub mod dashboard;
pub mod info;
pub mod root;
pub mod security;
pub mod storage;
pub mod types;

use std::collections::HashMap;

/// Best-effort device identity: `ro.product.*` may be overwritten by a
/// generic system image (Phh-Treble/GApps GSI, mainline, emulator), hiding the
/// real model/manufacturer/brand. When that happens we fall back to the
/// vendor/ODM partition props, which keep the OEM's values.
///
/// `base_key` is the usual `ro.product.<field>` (e.g. `ro.product.model`);
/// `fallback_keys` are tried in order when the base value is missing or a
/// generic-placeholder (e.g. `ro.product.vendor.model`).
pub fn real_product_value(
    props: &HashMap<String, String>,
    base_key: &str,
    fallback_keys: &[&str],
) -> String {
    let base: &str = props.get(base_key).map(String::as_str).unwrap_or("").trim();

    if !base.is_empty() && !is_generic_product_value(base) {
        return base.to_string();
    }

    for key in fallback_keys {
        let value: &str = props.get(*key).map(String::as_str).unwrap_or("").trim();
        if !value.is_empty() && !is_generic_product_value(value) {
            return value.to_string();
        }
    }

    if base.is_empty() {
        "Unknown".to_string()
    } else {
        base.to_string()
    }
}

/// True when a `ro.product.*` value is a generic-image placeholder rather than
/// a real OEM value (e.g. "Phh-Treble with GApps", "mainline", "unknown").
fn is_generic_product_value(value: &str) -> bool {
    let lower: String = value.to_lowercase();
    const GENERIC_MARKERS: &[&str] = &[
        "phh",
        "treble",
        "gsi",
        "mainline",
        "generic",
        "emulator",
        "sdk_gphone",
        "unknown",
    ];

    GENERIC_MARKERS.iter().any(|marker| lower.contains(marker))
}

/// The device codename (`ro.build.version.codename`) is the Android release
/// codename ("REL" on release builds) and reveals nothing about the device.
/// Prefer the vendor/ODM product name (`ro.product.<part>.name`, e.g.
/// "gta3xltur") when the release codename is the generic "REL".
pub fn real_codename(props: &HashMap<String, String>) -> String {
    let release_codename: &str = props
        .get("ro.build.version.codename")
        .map(String::as_str)
        .unwrap_or("")
        .trim();

    if !release_codename.eq_ignore_ascii_case("REL") && !release_codename.is_empty() {
        return release_codename.to_string();
    }

    for key in [
        "ro.product.vendor.name",
        "ro.product.odm.name",
        "ro.product.name",
    ] {
        let value: &str = props.get(key).map(String::as_str).unwrap_or("").trim();
        if !value.is_empty() && !is_generic_product_value(value) {
            return value.to_string();
        }
    }

    if release_codename.is_empty() {
        "Unknown".to_string()
    } else {
        release_codename.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_product_value_uses_base_on_normal_device() {
        let props: HashMap<String, String> = HashMap::from([
            ("ro.product.model".to_string(), "Pixel 8".to_string()),
            ("ro.product.vendor.model".to_string(), "gcar".to_string()),
        ]);

        assert_eq!(
            real_product_value(&props, "ro.product.model", &["ro.product.vendor.model"]),
            "Pixel 8"
        );
    }

    #[test]
    fn real_product_value_falls_back_on_gsi_placeholder() {
        let props: HashMap<String, String> = HashMap::from([
            (
                "ro.product.model".to_string(),
                "Phh-Treble with GApps".to_string(),
            ),
            ("ro.product.vendor.model".to_string(), "SM-T517".to_string()),
            ("ro.product.odm.model".to_string(), "SM-T517".to_string()),
            ("ro.product.manufacturer".to_string(), "unknown".to_string()),
            (
                "ro.product.vendor.manufacturer".to_string(),
                "samsung".to_string(),
            ),
        ]);

        assert_eq!(
            real_product_value(
                &props,
                "ro.product.model",
                &["ro.product.vendor.model", "ro.product.odm.model"]
            ),
            "SM-T517"
        );
        assert_eq!(
            real_product_value(
                &props,
                "ro.product.manufacturer",
                &["ro.product.vendor.manufacturer"]
            ),
            "samsung"
        );
    }

    #[test]
    fn real_product_value_returns_unknown_when_all_missing() {
        let props: HashMap<String, String> = HashMap::new();
        assert_eq!(
            real_product_value(&props, "ro.product.model", &["ro.product.vendor.model"]),
            "Unknown"
        );
    }

    #[test]
    fn generic_markers_detected() {
        assert!(is_generic_product_value("Phh-Treble with GApps"));
        assert!(is_generic_product_value("mainline"));
        assert!(is_generic_product_value("unknown"));
        assert!(!is_generic_product_value("SM-T517"));
        assert!(!is_generic_product_value("samsung"));
    }

    #[test]
    fn real_codename_prefers_vendor_name_on_rel() {
        let props: HashMap<String, String> = HashMap::from([
            ("ro.build.version.codename".to_string(), "REL".to_string()),
            (
                "ro.product.vendor.name".to_string(),
                "gta3xltur".to_string(),
            ),
            ("ro.product.odm.name".to_string(), "gta3xltur".to_string()),
        ]);

        assert_eq!(real_codename(&props), "gta3xltur");
    }

    #[test]
    fn real_codename_keeps_meaningful_release_codename() {
        let props: HashMap<String, String> = HashMap::from([
            (
                "ro.build.version.codename".to_string(),
                "Tiramisu".to_string(),
            ),
            ("ro.product.name".to_string(), "device_name".to_string()),
        ]);

        assert_eq!(real_codename(&props), "Tiramisu");
    }

    #[test]
    fn real_codename_returns_unknown_when_missing() {
        let props: HashMap<String, String> = HashMap::new();
        assert_eq!(real_codename(&props), "Unknown");
    }
}
