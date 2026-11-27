use crate::models::{RegValueEntry, RegistrySnapshot};
use std::collections::BTreeMap;

#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::{RegKey, RegValue};

#[cfg(windows)]
fn split_hive_and_subkey(full_path: &str) -> Result<(winreg::HKEY, &'static str, String), String> {
    let trimmed = full_path.trim().trim_start_matches('\\');
    let mut parts = trimmed.splitn(2, '\\');
    let hive = parts.next().unwrap_or("");
    let subkey = parts.next().unwrap_or("").to_string();
    match hive.to_uppercase().as_str() {
        "HKCU" | "HKEY_CURRENT_USER" => Ok((HKEY_CURRENT_USER, "HKEY_CURRENT_USER", subkey)),
        "HKLM" | "HKEY_LOCAL_MACHINE" => Ok((HKEY_LOCAL_MACHINE, "HKEY_LOCAL_MACHINE", subkey)),
        "HKCR" | "HKEY_CLASSES_ROOT" => Ok((HKEY_CLASSES_ROOT, "HKEY_CLASSES_ROOT", subkey)),
        "HKU" | "HKEY_USERS" => Ok((HKEY_USERS, "HKEY_USERS", subkey)),
        _ => Err(format!("不支持的注册表根键: {}", hive)),
    }
}

#[cfg(windows)]
pub fn registry_key_exists(full_path: &str) -> bool {
    let Ok((hkey, _, subkey)) = split_hive_and_subkey(full_path) else {
        return false;
    };
    let root = RegKey::predef(hkey);
    root.open_subkey_with_flags(&subkey, KEY_READ).is_ok()
}

#[cfg(not(windows))]
pub fn registry_key_exists(_full_path: &str) -> bool {
    false
}

#[cfg(windows)]
pub fn export_registry_snapshot(full_path: &str) -> Result<RegistrySnapshot, String> {
    let (hkey, canonical_hive, subkey) = split_hive_and_subkey(full_path)?;
    let root = RegKey::predef(hkey);
    let key = root
        .open_subkey_with_flags(&subkey, KEY_READ)
        .map_err(|e| format!("无法打开注册表键 {}: {}", full_path, e))?;

    let mut keys: BTreeMap<String, BTreeMap<String, RegValueEntry>> = BTreeMap::new();
    walk_reg_key(&key, "", &mut keys, 0)?;

    Ok(RegistrySnapshot {
        root_path: format!("{}\\{}", canonical_hive, subkey),
        keys,
    })
}

#[cfg(windows)]
fn walk_reg_key(
    key: &RegKey,
    rel_path: &str,
    out: &mut BTreeMap<String, BTreeMap<String, RegValueEntry>>,
    depth: usize,
) -> Result<(), String> {
    if depth > 24 {
        return Ok(());
    }
    let mut vals = BTreeMap::new();
    for item in key.enum_values() {
        if let Ok((name, val)) = item {
            vals.insert(name, encode_reg_value(&val));
        }
    }
    out.insert(rel_path.to_string(), vals);

    for sub in key.enum_keys() {
        if let Ok(sub_name) = sub {
            if let Ok(child) = key.open_subkey_with_flags(&sub_name, KEY_READ) {
                let child_rel = if rel_path.is_empty() {
                    sub_name
                } else {
                    format!("{}\\{}", rel_path, sub_name)
                };
                let _ = walk_reg_key(&child, &child_rel, out, depth + 1);
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn encode_reg_value(val: &RegValue) -> RegValueEntry {
    match val.vtype {
        REG_SZ => RegValueEntry {
            value_type: "REG_SZ".to_string(),
            data: bytes_to_utf16_string(&val.bytes),
        },
        REG_EXPAND_SZ => RegValueEntry {
            value_type: "REG_EXPAND_SZ".to_string(),
            data: bytes_to_utf16_string(&val.bytes),
        },
        REG_DWORD => {
            let n = if val.bytes.len() >= 4 {
                u32::from_le_bytes([val.bytes[0], val.bytes[1], val.bytes[2], val.bytes[3]])
            } else {
                0
            };
            RegValueEntry {
                value_type: "REG_DWORD".to_string(),
                data: format!("0x{:08x}", n),
            }
        }
        REG_QWORD => {
            let n = if val.bytes.len() >= 8 {
                u64::from_le_bytes([
                    val.bytes[0], val.bytes[1], val.bytes[2], val.bytes[3],
                    val.bytes[4], val.bytes[5], val.bytes[6], val.bytes[7],
                ])
            } else {
                0
            };
            RegValueEntry {
                value_type: "REG_QWORD".to_string(),
                data: format!("0x{:016x}", n),
            }
        }
        REG_MULTI_SZ => {
            let s = bytes_to_utf16_multi(&val.bytes).join("\n");
            RegValueEntry {
                value_type: "REG_MULTI_SZ".to_string(),
                data: s,
            }
        }
        _ => RegValueEntry {
            value_type: "REG_BINARY".to_string(),
            data: hex::encode(&val.bytes),
        },
    }
}

#[cfg(windows)]
fn bytes_to_utf16_string(bytes: &[u8]) -> String {
    let mut u16s = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        u16s.push(u16::from_le_bytes([chunk[0], chunk[1]]));
    }
    while u16s.last() == Some(&0) {
        u16s.pop();
    }
    String::from_utf16_lossy(&u16s)
}

#[cfg(windows)]
fn bytes_to_utf16_multi(bytes: &[u8]) -> Vec<String> {
    let mut u16s = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        u16s.push(u16::from_le_bytes([chunk[0], chunk[1]]));
    }
    let mut result = Vec::new();
    let mut current = Vec::new();
    for ch in u16s {
        if ch == 0 {
            if !current.is_empty() {
                result.push(String::from_utf16_lossy(&current));
                current.clear();
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        result.push(String::from_utf16_lossy(&current));
    }
    result
}

#[cfg(not(windows))]
pub fn export_registry_snapshot(full_path: &str) -> Result<RegistrySnapshot, String> {
    Ok(RegistrySnapshot {
        root_path: full_path.to_string(),
        keys: BTreeMap::new(),
    })
}

/// Renders a standard Windows Registry Editor 5.00 (.reg) UTF-16LE BOM byte payload.
pub fn render_reg_file_utf16le(snapshot: &RegistrySnapshot) -> Vec<u8> {
    let mut text = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    for (rel_path, values) in &snapshot.keys {
        let full = if rel_path.is_empty() {
            snapshot.root_path.clone()
        } else {
            format!("{}\\{}", snapshot.root_path, rel_path)
        };
        text.push_str(&format!("[{}]\r\n", full));
        for (name, entry) in values {
            let key_label = if name.is_empty() {
                "@".to_string()
            } else {
                format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
            };
            match entry.value_type.as_str() {
                "REG_SZ" => {
                    let escaped = entry.data.replace('\\', "\\\\").replace('"', "\\\"");
                    text.push_str(&format!("{}=\"{}\"\r\n", key_label, escaped));
                }
                "REG_DWORD" => {
                    let hex_val = entry.data.trim_start_matches("0x");
                    text.push_str(&format!("{}=dword:{}\r\n", key_label, hex_val));
                }
                "REG_BINARY" => {
                    let bytes: Vec<&str> = entry
                        .data
                        .as_bytes()
                        .chunks(2)
                        .filter_map(|c| std::str::from_utf8(c).ok())
                        .collect();
                    text.push_str(&format!("{}=hex:{}\r\n", key_label, bytes.join(",")));
                }
                _ => {
                    let escaped = entry.data.replace('\\', "\\\\").replace('"', "\\\"");
                    text.push_str(&format!("{}=\"{}\"\r\n", key_label, escaped));
                }
            }
        }
        text.push_str("\r\n");
    }

    let mut out = vec![0xFF, 0xFE]; // UTF-16LE BOM
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

#[cfg(windows)]
pub fn import_registry_snapshot(snapshot: &RegistrySnapshot) -> Result<usize, String> {
    let (hkey, _, root_subkey) = split_hive_and_subkey(&snapshot.root_path)?;
    let root = RegKey::predef(hkey);
    let mut written_keys = 0usize;

    for (rel_path, values) in &snapshot.keys {
        let full_sub = if rel_path.is_empty() {
            root_subkey.clone()
        } else {
            format!("{}\\{}", root_subkey, rel_path)
        };
        let (key, _) = root
            .create_subkey(&full_sub)
            .map_err(|e| format!("写入注册表 {} 失败（如需写入 HKLM 请以管理员身份运行）: {}", full_sub, e))?;
        written_keys += 1;

        for (name, entry) in values {
            match entry.value_type.as_str() {
                "REG_SZ" => {
                    let _ = key.set_value(name, &entry.data);
                }
                "REG_EXPAND_SZ" => {
                    let mut u16s: Vec<u16> = entry.data.encode_utf16().collect();
                    u16s.push(0);
                    let bytes: Vec<u8> = u16s.iter().flat_map(|u| u.to_le_bytes()).collect();
                    let _ = key.set_raw_value(
                        name,
                        &RegValue {
                            bytes,
                            vtype: REG_EXPAND_SZ,
                        },
                    );
                }
                "REG_DWORD" => {
                    let cleaned = entry.data.trim_start_matches("0x");
                    if let Ok(n) = u32::from_str_radix(cleaned, 16) {
                        let _ = key.set_value(name, &n);
                    }
                }
                "REG_QWORD" => {
                    let cleaned = entry.data.trim_start_matches("0x");
                    if let Ok(n) = u64::from_str_radix(cleaned, 16) {
                        let _ = key.set_value(name, &n);
                    }
                }
                "REG_MULTI_SZ" => {
                    let lines: Vec<String> = entry.data.lines().map(|s| s.to_string()).collect();
                    let _ = key.set_value(name, &lines);
                }
                "REG_BINARY" => {
                    if let Ok(bytes) = hex::decode(&entry.data) {
                        let _ = key.set_raw_value(
                            name,
                            &RegValue {
                                bytes,
                                vtype: REG_BINARY,
                            },
                        );
                    }
                }
                _ => {
                    let _ = key.set_value(name, &entry.data);
                }
            }
        }
    }

    Ok(written_keys)
}

#[cfg(not(windows))]
pub fn import_registry_snapshot(_snapshot: &RegistrySnapshot) -> Result<usize, String> {
    Ok(0)
}
