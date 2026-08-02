use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Extract the human-readable application label from an APK.
///
/// Reads `AndroidManifest.xml` to locate the `<application android:label>` value.
/// A literal label is used directly; a `@string/...` reference is resolved through
/// `resources.arsc`. This avoids any dependency on a host `aapt` binary.
pub fn extract_label(apk: &Path) -> Option<String> {
    let file = match std::fs::File::open(apk) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("[extract_label] File::open failed for {apk:?}: {e}");
            return None;
        }
    };

    let mut archive: ZipArchive<std::fs::File> = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("[extract_label] ZipArchive::new failed for {apk:?}: {e}");
            return None;
        }
    };

    let manifest: Vec<u8> = match read_entry(&mut archive, "AndroidManifest.xml") {
        Some(m) => m,
        None => {
            eprintln!(
                "[extract_label] AndroidManifest.xml not found in {apk:?} (entries={})",
                archive.len(),
            );
            return None;
        }
    };

    match parse_manifest_label(&manifest) {
        Some(LabelValue::Literal(value)) => Some(value),
        Some(LabelValue::Reference(res_id)) => {
            let arsc = match read_entry(&mut archive, "resources.arsc") {
                Some(a) => a,
                None => {
                    eprintln!(
                        "[extract_label] resources.arsc not found for Reference label in {apk:?}"
                    );
                    return None;
                }
            };
            resolve_string_resource(&arsc, res_id)
        }
        None => {
            eprintln!(
                "[extract_label] parse_manifest_label returned None for {apk:?} (manifest size={})",
                manifest.len(),
            );
            None
        }
    }
}

enum LabelValue {
    Literal(String),
    Reference(u32),
}

fn read_entry(archive: &mut ZipArchive<std::fs::File>, name: &str) -> Option<Vec<u8>> {
    let mut file = archive.by_name(name).ok()?;
    let mut buffer: Vec<u8> = Vec::new();
    file.read_to_end(&mut buffer).ok()?;
    Some(buffer)
}

fn parse_manifest_label(xml: &[u8]) -> Option<LabelValue> {
    let strings: Vec<String> = extract_string_pool(xml)?;
    let mut pos: usize = 8;
    let mut resource_ids: Vec<u32> = Vec::new();

    while pos + 8 <= xml.len() {
        let chunk_type: u16 = le_u16(xml, pos)?;
        let chunk_size: usize = le_u32(xml, pos + 4)? as usize;
        if chunk_size == 0 {
            break;
        }

        if chunk_type == 0x0180 {
            let count = (chunk_size - 8) / 4;
            for i in 0..count {
                if let Some(res_id) = le_u32(xml, pos + 8 + i * 4) {
                    resource_ids.push(res_id);
                }
            }
        }

        if chunk_type == 0x0102 {
            let name_index: usize = le_u32(xml, pos + 20)? as usize;
            let element_name: &str = strings.get(name_index)?;
            if element_name == "application" {
                let header_size: usize = le_u16(xml, pos + 2)? as usize;
                let attribute_start: usize = le_u16(xml, pos + 24)? as usize;
                let attribute_size: usize = le_u16(xml, pos + 26)? as usize;
                let attribute_count: usize = le_u16(xml, pos + 28)? as usize;
                let mut attr_pos: usize = pos + header_size + attribute_start;

                for _i in 0..attribute_count {
                    let attr_name_idx: usize = le_u32(xml, attr_pos + 4)? as usize;
                    let data_type: u8 = *xml.get(attr_pos + 15)?;
                    let data: u32 = le_u32(xml, attr_pos + 16)?;

                    let res_id = resource_ids.get(attr_name_idx).copied().unwrap_or(0);
                    let attr_name_str =
                        strings.get(attr_name_idx).map(|s| s.as_str()).unwrap_or("");

                    if res_id == 0x01010001 || attr_name_str == "label" {
                        return match data_type {
                            0x03 => {
                                let val = strings.get(data as usize).cloned();
                                val.map(LabelValue::Literal)
                            }
                            0x01 => Some(LabelValue::Reference(data)),
                            _ => None,
                        };
                    }

                    attr_pos += attribute_size;
                }
            }
        }

        pos += chunk_size;
    }

    None
}

fn extract_string_pool(xml: &[u8]) -> Option<Vec<String>> {
    let mut pos: usize = 8;

    while pos + 8 <= xml.len() {
        let chunk_type: u16 = le_u16(xml, pos)?;
        let chunk_size: usize = le_u32(xml, pos + 4)? as usize;
        if chunk_size == 0 {
            break;
        }

        if chunk_type == 0x0001 {
            return parse_string_pool(xml, pos);
        }

        pos += chunk_size;
    }

    None
}

fn parse_string_pool(data: &[u8], base: usize) -> Option<Vec<String>> {
    let header_size: usize = le_u16(data, base + 2)? as usize;
    let string_count: usize = le_u32(data, base + 8)? as usize;
    let _style_count: usize = le_u32(data, base + 12)? as usize;
    let flags: u32 = le_u32(data, base + 16)?;
    let strings_start: usize = le_u32(data, base + 20)? as usize;
    let is_utf8: bool = (flags & 0x100) != 0;
    let data_start: usize = base + strings_start;
    let offsets_base: usize = base + header_size;

    let mut strings: Vec<String> = Vec::with_capacity(string_count);

    for i in 0..string_count {
        let offset: usize = le_u32(data, offsets_base + i * 4)? as usize;
        let str_pos: usize = data_start + offset;
        let value: String = if is_utf8 {
            read_utf8_string(data, str_pos)?
        } else {
            read_utf16_string(data, str_pos)?
        };
        strings.push(value);
    }

    Some(strings)
}

fn read_utf8_length(data: &[u8], pos: &mut usize) -> Option<usize> {
    let first: u8 = *data.get(*pos)?;
    *pos += 1;
    if first & 0x80 == 0 {
        Some(first as usize)
    } else {
        let second: u8 = *data.get(*pos)?;
        *pos += 1;
        Some(((first & 0x7f) as usize) << 8 | second as usize)
    }
}

fn read_utf8_string(data: &[u8], pos: usize) -> Option<String> {
    let mut p: usize = pos;
    let _char_len: usize = read_utf8_length(data, &mut p)?;
    let byte_len: usize = read_utf8_length(data, &mut p)?;
    let bytes: &[u8] = data.get(p..p + byte_len)?;
    String::from_utf8(bytes.to_vec()).ok()
}

fn read_utf16_length(data: &[u8], pos: &mut usize) -> Option<usize> {
    let first: u16 = le_u16(data, *pos)?;
    *pos += 2;
    if (first & 0x8000) != 0 {
        let second: u16 = le_u16(data, *pos)?;
        *pos += 2;
        Some((((first & 0x7FFF) as usize) << 16) | (second as usize))
    } else {
        Some(first as usize)
    }
}

fn read_utf16_string(data: &[u8], pos: usize) -> Option<String> {
    let mut p: usize = pos;
    let char_len: usize = read_utf16_length(data, &mut p)?;
    let bytes = data.get(p..p + char_len * 2)?;
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    Some(String::from_utf16_lossy(&units))
}

fn resolve_string_resource(arsc: &[u8], res_id: u32) -> Option<String> {
    let global_strings: Vec<String> = {
        let mut pos: usize = 0;
        let mut result: Option<Vec<String>> = None;
        while pos + 8 <= arsc.len() {
            let chunk_type: u16 = le_u16(arsc, pos)?;
            let chunk_size: usize = le_u32(arsc, pos + 4)? as usize;
            if chunk_size == 0 {
                break;
            }
            if chunk_type == 0x0002 {
                let header_size: usize = le_u16(arsc, pos + 2)? as usize;
                pos += header_size;
                continue;
            }
            if chunk_type == 0x0001 {
                result = parse_string_pool(arsc, pos);
                break;
            }
            pos += chunk_size;
        }
        result?
    };

    let type_id: u8 = ((res_id >> 16) & 0x00ff) as u8;
    let entry_id: u32 = res_id & 0x0000ffff;
    let package_id: u8 = ((res_id >> 24) & 0xff) as u8;

    let mut pos: usize = 0;
    while pos + 8 <= arsc.len() {
        let chunk_type: u16 = le_u16(arsc, pos)?;
        let chunk_size: usize = le_u32(arsc, pos + 4)? as usize;
        if chunk_size == 0 {
            break;
        }

        if chunk_type == 0x0002 {
            let header_size: usize = le_u16(arsc, pos + 2)? as usize;
            pos += header_size;
            continue;
        }

        if chunk_type == 0x0200 {
            let pkg_id: u8 = le_u32(arsc, pos + 8)? as u8;
            if pkg_id == package_id {
                let header_size: usize = le_u16(arsc, pos + 2)? as usize;
                let mut p: usize = pos + header_size;
                let pkg_end: usize = pos + chunk_size;

                while p + 8 <= pkg_end && p + 8 <= arsc.len() {
                    let t_type: u16 = le_u16(arsc, p)?;
                    let t_size: usize = le_u32(arsc, p + 4)? as usize;
                    if t_size == 0 {
                        break;
                    }

                    if t_type == 0x0201 {
                        let tid: u8 = *arsc.get(p + 8)?;
                        if tid == type_id {
                            let entry_count: usize = le_u32(arsc, p + 12)? as usize;
                            let entries_start: usize = le_u32(arsc, p + 16)? as usize;
                            let ths: usize = le_u16(arsc, p + 2)? as usize;
                            if (entry_id as usize) < entry_count {
                                let offset_ptr: usize = p + ths + (entry_id as usize) * 4;
                                let entry_offset: u32 = le_u32(arsc, offset_ptr)?;
                                if entry_offset == 0xFFFFFFFF {
                                    return None;
                                }
                                let entry_off: usize = p + entries_start + entry_offset as usize;
                                let entry_size: u16 = le_u16(arsc, entry_off)?;
                                let flags: u16 = le_u16(arsc, entry_off + 2)?;
                                if (flags & 0x1) != 0 {
                                    return None;
                                }
                                let value_off = entry_off + entry_size as usize;
                                let data_type: u8 = *arsc.get(value_off + 3)?;
                                let data: u32 = le_u32(arsc, value_off + 4)?;
                                if data_type == 0x03 {
                                    return global_strings.get(data as usize).cloned();
                                }
                            }
                            return None;
                        }
                    }

                    p += t_size;
                }
                return None;
            }
        }

        pos += chunk_size;
    }

    None
}

fn le_u16(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn le_u32(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_label_reads_real_apk() {
        let path: String = match std::env::var("ANDROID_APP_WIZ_TEST_APK") {
            Ok(value) if !value.is_empty() => value,
            _ => return,
        };

        let label: Option<String> = extract_label(std::path::Path::new(&path));
        assert!(label.is_some(), "expected a label from {path}");
        assert!(
            !label.clone().unwrap().is_empty(),
            "label should not be empty for {path}"
        );
    }
}
