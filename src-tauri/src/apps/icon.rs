use std::io::Read;
use std::path::Path;

use base64::Engine;
use zip::ZipArchive;

/// Extract a launcher icon from a local APK file as a base64-encoded PNG.
///
/// Candidate entries are `ic_launcher` drawables/mipmaps; the highest density
/// variant is preferred. Returns `None` when no suitable icon is found or the
/// APK cannot be read.
pub fn extract_icon_base64(apk_local: &Path) -> Option<String> {
    let file = std::fs::File::open(apk_local).ok()?;
    let mut archive: ZipArchive<std::fs::File> = ZipArchive::new(file).ok()?;

    let candidates: Vec<String> = archive
        .file_names()
        .filter(|name| is_launcher_icon(name))
        .map(|name| name.to_string())
        .collect();

    if candidates.is_empty() {
        return None;
    }

    let chosen: String = candidates
        .iter()
        .max_by_key(|name| density_rank(name))
        .cloned()
        .unwrap_or_else(|| candidates[0].clone());

    let mut entry = archive.by_name(&chosen).ok()?;
    let mut buffer: Vec<u8> = Vec::new();
    entry.read_to_end(&mut buffer).ok()?;

    if buffer.is_empty() {
        return None;
    }

    Some(base64::engine::general_purpose::STANDARD.encode(&buffer))
}

fn is_launcher_icon(name: &str) -> bool {
    let lower: String = name.to_lowercase();

    (lower.contains("mipmap") || lower.contains("drawable"))
        && lower.contains("ic_launcher")
        && lower.ends_with(".png")
}

fn density_rank(name: &str) -> u32 {
    let lower: String = name.to_lowercase();

    if lower.contains("xxxhdpi") {
        4
    } else if lower.contains("xxhdpi") {
        3
    } else if lower.contains("xhdpi") {
        2
    } else if lower.contains("hdpi") {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_rank_orders_icons() {
        assert!(
            density_rank("res/mipmap-xxxhdpi/ic_launcher.png")
                > density_rank("res/mipmap-hdpi/ic_launcher.png")
        );
    }
}
