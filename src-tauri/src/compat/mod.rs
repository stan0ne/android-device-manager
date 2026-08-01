//! Android version compatibility layer.
//!
//! Centralises detection of the connected device's Android API level and the
//! runtime *capabilities* that other modules use to pick version-appropriate
//! ADB commands. This replaces the scattered ad-hoc fallbacks (label
//! resolution, IMEI, etc.) with a single, cached decision point.
//!
//! See `ANDROID_VERSION_UYUMLULUK_RAPORU.md` for the full analysis and plan.

pub mod api_level;
pub mod capabilities;
pub mod strategy;
