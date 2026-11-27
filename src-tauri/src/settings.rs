use crate::models::AppSettings;
use std::fs;
use std::path::{Path, PathBuf};

fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".acm-write-probe");
    if fs::write(&probe, b"ok").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Resolves the directory containing bundled `rules/presets/` (dev, portable, or installed bundle).
pub fn resolve_resource_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("rules").join("presets").exists() {
            return cwd;
        }
        if let Some(parent) = cwd.parent() {
            if parent.join("rules").join("presets").exists() {
                return parent.to_path_buf();
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("rules").join("presets").exists() {
                return dir.to_path_buf();
            }
            let mac_res = dir.join("../Resources");
            if mac_res.join("rules").join("presets").exists() {
                return mac_res;
            }
            let win_res = dir.join("resources");
            if win_res.join("rules").join("presets").exists() {
                return win_res;
            }
            return dir.to_path_buf();
        }
    }
    PathBuf::from(".")
}

/// Resolves the writable ACM root directory for `.acm-settings.json`, `repo/`, and `rules/custom/`.
/// Uses workspace/portable dir when writable; falls back to user data dir when installed under Program Files / /usr.
pub fn resolve_project_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("rules").exists() && is_dir_writable(&cwd) {
            return cwd;
        }
        if let Some(parent) = cwd.parent() {
            if parent.join("rules").exists() && is_dir_writable(parent) {
                return parent.to_path_buf();
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("rules").exists() && is_dir_writable(dir) {
                return dir.to_path_buf();
            }
        }
    }
    // Fallback to per-user writable directory for installed (MSI/NSIS/DMG/DEB) packages
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local_app).join("AppConfigMigrator");
        let _ = fs::create_dir_all(&p);
        return p;
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join(".app-config-migrator");
        let _ = fs::create_dir_all(&p);
        return p;
    }
    PathBuf::from(".")
}

pub fn settings_file_path() -> PathBuf {
    resolve_project_root().join(".acm-settings.json")
}

pub fn resolve_path_from_root(path_str: &str) -> PathBuf {
    let p = Path::new(path_str);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        resolve_project_root().join(p)
    }
}

pub fn load_settings() -> AppSettings {
    let path = settings_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&content) {
            // Keep /repo/ fixed and time format canonical
            parsed.repo_dir = "repo".to_string();
            parsed.time_format = "YYYY/MM/DD hh:mm:ss {timezone}".to_string();
            return parsed;
        }
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let mut normalized = settings.clone();
    normalized.repo_dir = "repo".to_string();
    normalized.time_format = "YYYY/MM/DD hh:mm:ss {timezone}".to_string();

    let path = settings_file_path();
    let content = serde_json::to_string_pretty(&normalized)
        .map_err(|e| format!("序列化设置失败: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("保存设置失败: {}", e))?;
    let _ = fs::create_dir_all(resolve_path_from_root(&normalized.repo_dir));
    let _ = fs::create_dir_all(resolve_path_from_root(&normalized.rules_dir).join("custom"));
    Ok(())
}
