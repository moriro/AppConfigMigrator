use crate::models::{
    AppRule, AppSettings, ArchiveManifest, ArchivePreview, ArchivePreviewEntry, ArchiveSummary,
    ManifestFileRecord, ManifestRegistryRecord, OperationResult, RegistrySnapshot,
};
use crate::registry::{
    export_registry_snapshot, import_registry_snapshot, render_reg_file_utf16le,
};
use crate::scanner::{collect_item_files, expand_env_vars};
use crate::settings::resolve_path_from_root;
use crate::time_fmt::{build_archive_filename, local_timezone_code};
use chrono::Local;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub fn compute_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Exports selected items of an application into `/repo/{AppName} YYYYMMDD hhmmss {tz}「备注」.zip` (UTF-8 ZIP).
pub fn export_app_config(
    rule: &AppRule,
    selected_item_ids: &[String],
    note: &str,
    settings: &AppSettings,
) -> Result<OperationResult, String> {
    let repo_dir = resolve_path_from_root(&settings.repo_dir);
    fs::create_dir_all(&repo_dir).map_err(|e| format!("无法创建 /repo/ 目录: {}", e))?;

    let now_ms = Local::now().timestamp_millis();
    let tz = local_timezone_code();
    let filename = build_archive_filename(&rule.frontmatter.name, note, now_ms);
    let archive_path = repo_dir.join(&filename);

    let selected_set: HashSet<&str> = selected_item_ids.iter().map(|s| s.as_str()).collect();
    let file = File::create(&archive_path)
        .map_err(|e| format!("无法创建归档文件 {}: {}", archive_path.display(), e))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let mut manifest_files: Vec<ManifestFileRecord> = Vec::new();
    let mut manifest_regs: Vec<ManifestRegistryRecord> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut processed_files = 0usize;
    let mut processed_reg_keys = 0usize;

    for item in &rule.items {
        if !selected_set.contains(item.id.as_str()) {
            continue;
        }
        if item.item_type == "registry" {
            match export_registry_snapshot(&item.path) {
                Ok(snapshot) => {
                    let key_count = snapshot.keys.len();
                    let value_count: usize = snapshot.keys.values().map(|v| v.len()).sum();
                    let json_zip_path = format!("registry/{}.json", item.id);
                    let reg_zip_path = format!("registry/{}.reg", item.id);

                    let json_bytes = serde_json::to_vec_pretty(&snapshot)
                        .map_err(|e| format!("序列化注册表快照失败: {}", e))?;
                    zip.start_file(&json_zip_path, options)
                        .map_err(|e| format!("写入 ZIP 失败: {}", e))?;
                    zip.write_all(&json_bytes)
                        .map_err(|e| format!("写入 ZIP 数据失败: {}", e))?;

                    let reg_bytes = render_reg_file_utf16le(&snapshot);
                    zip.start_file(&reg_zip_path, options)
                        .map_err(|e| format!("写入 .reg 失败: {}", e))?;
                    zip.write_all(&reg_bytes)
                        .map_err(|e| format!("写入 .reg 数据失败: {}", e))?;

                    processed_reg_keys += key_count;
                    manifest_regs.push(ManifestRegistryRecord {
                        item_id: item.id.clone(),
                        root_path: snapshot.root_path,
                        json_zip_path,
                        reg_zip_path,
                        key_count,
                        value_count,
                    });
                }
                Err(err) => {
                    warnings.push(format!("注册表项「{}」未导出: {}", item.name, err));
                }
            }
        } else {
            let files = collect_item_files(item);
            if files.is_empty() {
                warnings.push(format!("配置项「{}」当前未找到匹配文件", item.name));
                continue;
            }
            for cf in files {
                match fs::read(&cf.abs_path) {
                    Ok(bytes) => {
                        let zip_path = format!("files/{}/{}", item.id, cf.rel_path);
                        let sha256 = compute_sha256(&bytes);
                        zip.start_file(&zip_path, options)
                            .map_err(|e| format!("写入 ZIP 条目 {} 失败: {}", zip_path, e))?;
                        zip.write_all(&bytes)
                            .map_err(|e| format!("写入文件内容 {} 失败: {}", zip_path, e))?;
                        processed_files += 1;
                        manifest_files.push(ManifestFileRecord {
                            item_id: item.id.clone(),
                            zip_path,
                            rel_path: cf.rel_path,
                            target_base: cf.target_base,
                            original_path: cf.abs_path.to_string_lossy().to_string(),
                            size_bytes: cf.size_bytes,
                            modified_at: cf.modified_at,
                            sha256,
                        });
                    }
                    Err(e) => {
                        warnings.push(format!("跳过不可读文件 {}: {}", cf.abs_path.display(), e));
                    }
                }
            }
        }
    }

    // Write rule.md snapshot
    zip.start_file("rule.md", options)
        .map_err(|e| format!("写入 rule.md 失败: {}", e))?;
    zip.write_all(rule.raw_markdown.as_bytes())
        .map_err(|e| format!("写入 rule.md 内容失败: {}", e))?;

    // Write manifest.json
    let manifest = ArchiveManifest {
        format_version: 1,
        app_id: rule.frontmatter.id.clone(),
        app_name: rule.frontmatter.name.clone(),
        vendor: rule.frontmatter.vendor.clone(),
        created_at: now_ms,
        timezone: tz,
        note: note.trim().to_string(),
        item_ids: selected_item_ids.to_vec(),
        files: manifest_files,
        registries: manifest_regs,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| format!("序列化 manifest.json 失败: {}", e))?;
    zip.start_file("manifest.json", options)
        .map_err(|e| format!("写入 manifest.json 失败: {}", e))?;
    zip.write_all(&manifest_bytes)
        .map_err(|e| format!("写入 manifest.json 数据失败: {}", e))?;

    zip.finish().map_err(|e| format!("封装 UTF-8 ZIP 失败: {}", e))?;

    Ok(OperationResult {
        success: true,
        message: format!(
            "已迁出至 {}（{} 个文件，{} 个注册表键）",
            filename, processed_files, processed_reg_keys
        ),
        archive_path: Some(archive_path.to_string_lossy().to_string()),
        backup_archive_path: None,
        processed_files,
        processed_registry_keys: processed_reg_keys,
        warnings,
    })
}

pub fn read_manifest_from_zip(archive_path: &Path) -> Result<ArchiveManifest, String> {
    let file = File::open(archive_path)
        .map_err(|e| format!("无法打开归档 {}: {}", archive_path.display(), e))?;
    let mut zip = ZipArchive::new(file)
        .map_err(|e| format!("无效的 ZIP 归档 {}: {}", archive_path.display(), e))?;
    let mut mf = zip
        .by_name("manifest.json")
        .map_err(|_| "该 ZIP 缺少 ACM manifest.json 元数据".to_string())?;
    let mut buf = String::new();
    mf.read_to_string(&mut buf)
        .map_err(|e| format!("读取 manifest.json 失败: {}", e))?;
    serde_json::from_str(&buf).map_err(|e| format!("解析 manifest.json 失败: {}", e))
}

pub fn list_repo_archives(
    settings: &AppSettings,
    app_id_filter: Option<&str>,
) -> Vec<ArchiveSummary> {
    let repo_dir = resolve_path_from_root(&settings.repo_dir);
    if !repo_dir.exists() {
        return Vec::new();
    }
    let mut list = Vec::new();
    if let Ok(entries) = fs::read_dir(&repo_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let ext = p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if ext != "zip" {
                continue;
            }
            let zip_size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let archive_name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Ok(manifest) = read_manifest_from_zip(&p) {
                if let Some(filter) = app_id_filter {
                    if manifest.app_id != filter {
                        continue;
                    }
                }
                list.push(ArchiveSummary {
                    archive_name,
                    archive_path: p.to_string_lossy().to_string(),
                    app_id: manifest.app_id,
                    app_name: manifest.app_name,
                    vendor: manifest.vendor,
                    created_at: manifest.created_at,
                    timezone: manifest.timezone,
                    note: manifest.note,
                    zip_size_bytes: zip_size,
                    file_count: manifest.files.len(),
                    registry_count: manifest.registries.len(),
                    item_ids: manifest.item_ids,
                });
            }
        }
    }
    list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    list
}

pub fn count_archives_by_app(settings: &AppSettings) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    for arch in list_repo_archives(settings, None) {
        *map.entry(arch.app_id).or_insert(0) += 1;
    }
    map
}

pub fn read_archive_preview(archive_path_str: &str) -> Result<ArchivePreview, String> {
    let p = PathBuf::from(archive_path_str);
    let manifest = read_manifest_from_zip(&p)?;
    let zip_size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let archive_name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let file = File::open(&p).map_err(|e| format!("打开归档失败: {}", e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("解析 ZIP 失败: {}", e))?;

    let mut entries = Vec::new();
    let mut rule_markdown = None;
    for i in 0..zip.len() {
        if let Ok(mut f) = zip.by_index(i) {
            let name = f.name().to_string();
            let size = f.size();
            let is_dir = f.is_dir();
            if name == "rule.md" {
                let mut s = String::new();
                if f.read_to_string(&mut s).is_ok() {
                    rule_markdown = Some(s);
                }
            }
            entries.push(ArchivePreviewEntry {
                path: name,
                size_bytes: size,
                is_dir,
            });
        }
    }

    Ok(ArchivePreview {
        summary: ArchiveSummary {
            archive_name,
            archive_path: p.to_string_lossy().to_string(),
            app_id: manifest.app_id,
            app_name: manifest.app_name,
            vendor: manifest.vendor,
            created_at: manifest.created_at,
            timezone: manifest.timezone,
            note: manifest.note,
            zip_size_bytes: zip_size,
            file_count: manifest.files.len(),
            registry_count: manifest.registries.len(),
            item_ids: manifest.item_ids,
        },
        entries,
        rule_markdown,
    })
}

pub fn read_archive_entry_text(archive_path_str: &str, entry_path: &str) -> Result<String, String> {
    let file = File::open(archive_path_str).map_err(|e| format!("打开归档失败: {}", e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("解析 ZIP 失败: {}", e))?;
    let mut entry = zip
        .by_name(entry_path)
        .map_err(|_| format!("归档中未找到条目: {}", entry_path))?;
    if entry.size() > 512 * 1024 {
        return Err("文件超过 512 KB，暂不提供纯文本内联预览".to_string());
    }
    let mut bytes = Vec::new();
    entry
        .read_to_end(&mut bytes)
        .map_err(|e| format!("读取条目失败: {}", e))?;
    String::from_utf8(bytes).map_err(|_| "该条目为二进制文件，不支持文本预览".to_string())
}

/// Imports/restores selected items from a UTF-8 ZIP archive.
/// `backup_first`: if true, performs an automatic export to `/repo/` before writing.
pub fn import_app_config(
    rule: &AppRule,
    archive_path_str: &str,
    selected_item_ids: &[String],
    backup_first: bool,
    settings: &AppSettings,
) -> Result<OperationResult, String> {
    let mut backup_archive_path = None;
    let mut warnings = Vec::new();

    if backup_first {
        let backup = export_app_config(rule, selected_item_ids, "迁入前自动备份", settings)?;
        backup_archive_path = backup.archive_path;
        warnings.extend(backup.warnings);
    }

    let archive_path = PathBuf::from(archive_path_str);
    let manifest = read_manifest_from_zip(&archive_path)?;
    let selected_set: HashSet<&str> = selected_item_ids.iter().map(|s| s.as_str()).collect();

    let file = File::open(&archive_path).map_err(|e| format!("无法打开归档: {}", e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("无法解析 ZIP: {}", e))?;

    let mut processed_files = 0usize;
    let mut processed_reg_keys = 0usize;

    for rec in &manifest.files {
        if !selected_set.is_empty() && !selected_set.contains(rec.item_id.as_str()) {
            continue;
        }
        let target_base_expanded = expand_env_vars(&rec.target_base);
        if target_base_expanded.contains('%') {
            warnings.push(format!(
                "跳过未解析环境变量路径: {}",
                rec.target_base
            ));
            continue;
        }
        // Strip optional `v0/` multi-version prefix when writing back to target_base
        let clean_rel = strip_multi_prefix(&rec.rel_path);
        let dest = PathBuf::from(&target_base_expanded).join(clean_rel.replace('/', "\\"));
        if let Some(parent) = dest.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                warnings.push(format!("无法创建目录 {}: {}", parent.display(), e));
                continue;
            }
        }
        match zip.by_name(&rec.zip_path) {
            Ok(mut entry) => {
                let mut bytes = Vec::new();
                if let Err(e) = entry.read_to_end(&mut bytes) {
                    warnings.push(format!("读取归档文件 {} 失败: {}", rec.zip_path, e));
                    continue;
                }
                if let Err(e) = fs::write(&dest, &bytes) {
                    warnings.push(format!("写入目标文件 {} 失败: {}", dest.display(), e));
                    continue;
                }
                processed_files += 1;
            }
            Err(_) => {
                warnings.push(format!("归档中缺失条目: {}", rec.zip_path));
            }
        }
    }

    for reg in &manifest.registries {
        if !selected_set.is_empty() && !selected_set.contains(reg.item_id.as_str()) {
            continue;
        }
        match zip.by_name(&reg.json_zip_path) {
            Ok(mut entry) => {
                let mut s = String::new();
                if entry.read_to_string(&mut s).is_ok() {
                    if let Ok(snapshot) = serde_json::from_str::<RegistrySnapshot>(&s) {
                        match import_registry_snapshot(&snapshot) {
                            Ok(keys) => processed_reg_keys += keys,
                            Err(e) => warnings.push(e),
                        }
                    }
                }
            }
            Err(_) => {
                warnings.push(format!("归档中缺失注册表快照: {}", reg.json_zip_path));
            }
        }
    }

    let action_label = if backup_first {
        "已先自动备份并完成迁入"
    } else {
        "已完成迁入/恢复"
    };

    Ok(OperationResult {
        success: true,
        message: format!(
            "{}（写入 {} 个文件，{} 个注册表键）",
            action_label, processed_files, processed_reg_keys
        ),
        archive_path: Some(archive_path_str.to_string()),
        backup_archive_path,
        processed_files,
        processed_registry_keys: processed_reg_keys,
        warnings,
    })
}

fn strip_multi_prefix(rel: &str) -> &str {
    if rel.starts_with('v') {
        if let Some(slash) = rel.find('/') {
            if rel[1..slash].chars().all(|c| c.is_ascii_digit()) {
                return &rel[slash + 1..];
            }
        }
    }
    rel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{RuleDetect, RuleFrontmatter, RuleItem};

    #[test]
    fn test_utf8_zip_roundtrip_export_and_import() {
        let tmp = std::env::temp_dir().join(format!("acm_test_{}", Local::now().timestamp_millis()));
        let src_dir = tmp.join("src_cfg");
        let repo_dir = tmp.join("repo");
        fs::create_dir_all(&src_dir).unwrap();
        let cfg_file = src_dir.join("中文配置.ini");
        fs::write(&cfg_file, "theme=dark\nzoom=125\n").unwrap();

        let rule = AppRule {
            frontmatter: RuleFrontmatter {
                id: "test-app".into(),
                name: "测试应用".into(),
                vendor: "ACM".into(),
                category: "测试".into(),
                source: "manual".into(),
                tags: vec![],
                platforms: vec!["windows".into()],
                detect: RuleDetect::default(),
            },
            description: "desc".into(),
            ai_prompt: "prompt".into(),
            items: vec![RuleItem {
                id: "cfg".into(),
                name: "配置".into(),
                item_type: "directory".into(),
                path: src_dir.to_string_lossy().to_string(),
                include: vec![],
                exclude: vec![],
                default_selected: true,
                note: String::new(),
            }],
            raw_markdown: "# test".into(),
            file_path: "test.rule.md".into(),
            tier: "custom".into(),
        };

        let mut settings = AppSettings::default();
        settings.repo_dir = repo_dir.to_string_lossy().to_string();

        let exported = export_app_config(&rule, &["cfg".into()], "测试备注", &settings).unwrap();
        assert!(exported.success);
        assert_eq!(exported.processed_files, 1);
        let zip_path = exported.archive_path.unwrap();
        assert!(zip_path.contains("「测试备注」.zip"));

        // Modify local file, then restore from archive
        fs::write(&cfg_file, "theme=light\n").unwrap();
        let restored = import_app_config(&rule, &zip_path, &["cfg".into()], false, &settings).unwrap();
        assert!(restored.success);
        let content = fs::read_to_string(&cfg_file).unwrap();
        assert_eq!(content, "theme=dark\nzoom=125\n");

        let _ = fs::remove_dir_all(&tmp);
    }
}
