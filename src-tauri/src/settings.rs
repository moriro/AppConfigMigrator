use crate::models::AppSettings;
use std::fs;
use std::path::{Path, PathBuf};

/// Resolves the ACM workspace/portable root directory.
/// In dev mode (`src-tauri` cwd), walks up to parent containing `rules/`.
pub fn resolve_project_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("rules").exists() {
            return cwd;
        }
        if let Some(parent) = cwd.parent() {
            if parent.join("rules").exists() {
                return parent.to_path_buf();
            }
        }
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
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
        if let Ok(parsed) = serde_json::from_str::<AppSettings>(&content) {
            return parsed;
        }
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path();
    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("序列化设置失败: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("保存设置失败: {}", e))?;
    // Ensure repo and rules directories exist
    let _ = fs::create_dir_all(resolve_path_from_root(&settings.repo_dir));
    let _ = fs::create_dir_all(resolve_path_from_root(&settings.rules_dir).join("custom"));
    Ok(())
}
