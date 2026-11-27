use crate::models::{AppEntry, AppRule, AppSettings, InspectedItem, RuleItem};
use crate::registry::{export_registry_snapshot, registry_key_exists};
use crate::rule_parser::{generate_rule_markdown, parse_rule_markdown};
use crate::settings::{resolve_path_from_root, resolve_resource_root};
use crate::time_fmt::sanitize_filename_segment;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

pub fn system_time_to_ms(st: SystemTime) -> Option<i64> {
    st.duration_since(UNIX_EPOCH).ok().map(|d| d.as_millis() as i64)
}

/// Expands `%VAR%` environment placeholders in Windows paths.
pub fn expand_env_vars(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '%') {
                let var_name: String = chars[i + 1..i + 1 + end].iter().collect();
                if let Some(val) = resolve_env_var(&var_name) {
                    result.push_str(&val);
                    i = i + 1 + end + 1;
                    continue;
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

fn resolve_env_var(name: &str) -> Option<String> {
    if name.eq_ignore_ascii_case("DOCUMENTS") {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            return Some(format!("{}\\Documents", profile));
        }
    }
    if let Ok(val) = std::env::var(name) {
        if !val.trim().is_empty() {
            return Some(val);
        }
    }
    // Case-insensitive fallback scan on Windows env
    for (k, v) in std::env::vars() {
        if k.eq_ignore_ascii_case(name) && !v.trim().is_empty() {
            return Some(v);
        }
    }
    None
}

/// Replaces machine-specific user directory prefixes with portable `%ENV%` placeholders.
pub fn templatize_path(path: &Path) -> String {
    let raw = path.to_string_lossy().to_string();
    let candidates = [
        ("APPDATA", resolve_env_var("APPDATA")),
        ("LOCALAPPDATA", resolve_env_var("LOCALAPPDATA")),
        ("DOCUMENTS", resolve_env_var("DOCUMENTS")),
        ("USERPROFILE", resolve_env_var("USERPROFILE")),
        ("PROGRAMDATA", resolve_env_var("PROGRAMDATA")),
        ("PROGRAMFILES", resolve_env_var("PROGRAMFILES")),
        ("PROGRAMFILES(X86)", resolve_env_var("PROGRAMFILES(X86)")),
    ];
    let raw_lower = raw.to_lowercase();
    for (var, maybe_val) in candidates {
        if let Some(val) = maybe_val {
            let norm_val = val.trim_end_matches('\\').to_lowercase();
            if !norm_val.is_empty() && raw_lower.starts_with(&norm_val) {
                let suffix = &raw[val.trim_end_matches('\\').len()..];
                return format!("%{}%{}", var, suffix);
            }
        }
    }
    raw
}

pub fn expand_existing_paths(template: &str) -> Vec<PathBuf> {
    let expanded = expand_env_vars(template);
    if expanded.contains('%') {
        return Vec::new();
    }
    if expanded.contains('*') || expanded.contains('?') {
        let mut out = Vec::new();
        if let Ok(entries) = glob::glob(&expanded) {
            for entry in entries.flatten() {
                if entry.exists() {
                    out.push(entry);
                }
            }
        }
        out
    } else {
        let p = PathBuf::from(&expanded);
        if p.exists() {
            vec![p]
        } else {
            Vec::new()
        }
    }
}

pub fn build_globset(patterns: &[String]) -> Option<GlobSet> {
    if patterns.is_empty() {
        return None;
    }
    let mut builder = GlobSetBuilder::new();
    for pat in patterns {
        let normalized = pat.replace('\\', "/");
        if let Ok(g) = GlobBuilder::new(&normalized).case_insensitive(true).build() {
            builder.add(g);
        }
    }
    builder.build().ok()
}

pub struct CollectedFile {
    pub abs_path: PathBuf,
    pub rel_path: String,
    pub target_base: String,
    pub size_bytes: u64,
    pub modified_at: Option<i64>,
}

/// Collects matching files for a file/directory RuleItem.
pub fn collect_item_files(item: &RuleItem) -> Vec<CollectedFile> {
    if item.item_type == "registry" {
        return Vec::new();
    }
    let include_set = build_globset(&item.include);
    let exclude_set = build_globset(&item.exclude);
    let bases = expand_existing_paths(&item.path);
    let multi_base = bases.len() > 1;
    let mut collected = Vec::new();

    for (idx, base) in bases.iter().enumerate() {
        if item.item_type == "file" || base.is_file() {
            if let Ok(meta) = fs::metadata(base) {
                let fname = base
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "file".to_string());
                let parent = base.parent().unwrap_or_else(|| Path::new(""));
                collected.push(CollectedFile {
                    abs_path: base.clone(),
                    rel_path: fname,
                    target_base: templatize_path(parent),
                    size_bytes: meta.len(),
                    modified_at: meta.modified().ok().and_then(system_time_to_ms),
                });
            }
            continue;
        }

        let target_base_tpl = templatize_path(base);
        let prefix = if multi_base {
            format!("v{}/", idx)
        } else {
            String::new()
        };

        for entry in WalkDir::new(base).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let abs = entry.path().to_path_buf();
            let Ok(rel) = abs.strip_prefix(base) else {
                continue;
            };
            let rel_slash = rel.to_string_lossy().replace('\\', "/");
            if let Some(ref exc) = exclude_set {
                if exc.is_match(&rel_slash) {
                    continue;
                }
            }
            if let Some(ref inc) = include_set {
                if !inc.is_match(&rel_slash) {
                    continue;
                }
            }
            if let Ok(meta) = entry.metadata() {
                collected.push(CollectedFile {
                    abs_path: abs,
                    rel_path: format!("{}{}", prefix, rel_slash),
                    target_base: target_base_tpl.clone(),
                    size_bytes: meta.len(),
                    modified_at: meta.modified().ok().and_then(system_time_to_ms),
                });
            }
        }
    }

    collected
}

/// Loads all `.rule.md` rules across presets, community, and custom tiers.
/// Priority: custom > community > preset (same `id` overrides lower tier).
pub fn load_all_rules(settings: &AppSettings) -> Vec<AppRule> {
    let rules_root = resolve_path_from_root(&settings.rules_dir);
    let bundled_presets = resolve_resource_root().join("rules").join("presets");
    let tiers = [
        ("preset", bundled_presets),
        ("preset", rules_root.join("presets")),
        ("community", rules_root.join("community")),
        ("custom", rules_root.join("custom")),
    ];

    let mut by_id: BTreeMap<String, AppRule> = BTreeMap::new();
    for (tier, dir) in tiers {
        if !dir.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let fname = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if !fname.ends_with(".rule.md") {
                    continue;
                }
                if let Ok(content) = fs::read_to_string(&p) {
                    if let Ok(rule) = parse_rule_markdown(&content, &p, tier) {
                        by_id.insert(rule.frontmatter.id.clone(), rule);
                    }
                }
            }
        }
    }

    let mut list: Vec<AppRule> = by_id.into_values().collect();
    list.sort_by(|a, b| {
        let a_preset = a.tier == "preset";
        let b_preset = b.tier == "preset";
        b_preset
            .cmp(&a_preset)
            .then_with(|| a.frontmatter.name.to_lowercase().cmp(&b.frontmatter.name.to_lowercase()))
    });
    list
}

pub fn inspect_single_item(item: &RuleItem) -> InspectedItem {
    if item.item_type == "registry" {
        if let Ok(snap) = export_registry_snapshot(&item.path) {
            let key_count = snap.keys.len();
            let value_count: usize = snap.keys.values().map(|v| v.len()).sum();
            return InspectedItem {
                item: item.clone(),
                resolved_paths: vec![snap.root_path],
                exists: true,
                size_bytes: (value_count as u64) * 64,
                file_count: 0,
                modified_at: None,
                registry_key_count: key_count,
                registry_value_count: value_count,
            };
        }
        return InspectedItem {
            item: item.clone(),
            resolved_paths: vec![item.path.clone()],
            exists: false,
            size_bytes: 0,
            file_count: 0,
            modified_at: None,
            registry_key_count: 0,
            registry_value_count: 0,
        };
    }

    let bases = expand_existing_paths(&item.path);
    let files = collect_item_files(item);
    let total_size: u64 = files.iter().map(|f| f.size_bytes).sum();
    let latest_mod = files.iter().filter_map(|f| f.modified_at).max();
    let resolved_paths: Vec<String> = bases
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    InspectedItem {
        item: item.clone(),
        exists: !bases.is_empty(),
        resolved_paths,
        size_bytes: total_size,
        file_count: files.len(),
        modified_at: latest_mod,
        registry_key_count: 0,
        registry_value_count: 0,
    }
}

/// Scans all known rules + detects local installation status, sizes, timestamps, and repo counts.
pub fn scan_all_apps(settings: &AppSettings, archive_counts: &BTreeMap<String, usize>) -> Vec<AppEntry> {
    let rules = load_all_rules(settings);
    rules
        .into_iter()
        .map(|rule| {
            let mut installed = false;
            let mut install_path: Option<String> = None;
            let mut installed_at: Option<i64> = None;
            let mut modified_at: Option<i64> = None;
            let mut total_size: u64 = 0;
            let mut file_count: usize = 0;

            for dp in &rule.frontmatter.detect.paths {
                for found in expand_existing_paths(dp) {
                    installed = true;
                    if install_path.is_none() {
                        install_path = Some(found.to_string_lossy().to_string());
                    }
                    if let Ok(meta) = fs::metadata(&found) {
                        if let Some(created) = meta.created().ok().and_then(system_time_to_ms) {
                            installed_at = Some(match installed_at {
                                Some(prev) => prev.min(created),
                                None => created,
                            });
                        }
                        if let Some(m) = meta.modified().ok().and_then(system_time_to_ms) {
                            modified_at = Some(match modified_at {
                                Some(prev) => prev.max(m),
                                None => m,
                            });
                        }
                    }
                }
            }

            for reg in &rule.frontmatter.detect.registry {
                if registry_key_exists(reg) {
                    installed = true;
                }
            }

            for item in &rule.items {
                let inspected = inspect_single_item(item);
                if inspected.exists {
                    installed = true;
                    if install_path.is_none() && !inspected.resolved_paths.is_empty() {
                        install_path = Some(inspected.resolved_paths[0].clone());
                    }
                    total_size = total_size.saturating_add(inspected.size_bytes);
                    file_count += inspected.file_count;
                    if let Some(m) = inspected.modified_at {
                        modified_at = Some(match modified_at {
                            Some(prev) => prev.max(m),
                            None => m,
                        });
                    }
                }
            }

            let archive_count = archive_counts
                .get(&rule.frontmatter.id)
                .copied()
                .unwrap_or(0);

            AppEntry {
                rule,
                installed,
                install_path,
                total_size_bytes: total_size,
                file_count,
                installed_at,
                modified_at,
                archive_count,
            }
        })
        .collect()
}

/// Adds an application by dragging/selecting a `.rule.md`, `.exe`, or config directory.
pub fn add_app_from_path(path_str: &str, settings: &AppSettings) -> Result<AppRule, String> {
    let p = PathBuf::from(path_str.trim().trim_matches('"'));
    if !p.exists() {
        return Err(format!("路径不存在: {}", path_str));
    }

    let custom_dir = resolve_path_from_root(&settings.rules_dir).join("custom");
    fs::create_dir_all(&custom_dir).map_err(|e| format!("无法创建规则目录: {}", e))?;

    let lower = p
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    // Case 1: User dragged/selected a .rule.md file directly
    if p.is_file() && lower.ends_with(".rule.md") {
        let content = fs::read_to_string(&p).map_err(|e| format!("读取规则文件失败: {}", e))?;
        let parsed = parse_rule_markdown(&content, &p, "custom")?;
        let dest = custom_dir.join(format!(
            "{}.rule.md",
            sanitize_filename_segment(&parsed.frontmatter.name)
        ));
        fs::write(&dest, &content).map_err(|e| format!("导入规则失败: {}", e))?;
        return parse_rule_markdown(&content, &dest, "custom");
    }

    // Case 2: Executable or directory -> auto-discover likely config directories & registry
    let app_name = if p.is_file() {
        p.file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "CustomApp".to_string())
    } else {
        p.file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "CustomApp".to_string())
    };

    let clean_name = app_name.trim().to_string();
    let slug: String = clean_name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let id = if slug.is_empty() {
        format!("custom-{}", chrono::Local::now().timestamp())
    } else {
        slug
    };

    let mut items = Vec::new();
    let mut detect_paths = Vec::new();
    let mut detect_registry = Vec::new();
    let mut detect_exes = Vec::new();

    if p.is_file() {
        if let Some(fname) = p.file_name() {
            detect_exes.push(fname.to_string_lossy().to_string());
        }
        if let Some(parent) = p.parent() {
            detect_paths.push(templatize_path(parent));
        }
        // Probe common %APPDATA% and %LOCALAPPDATA% folders matching app_name
        for (env_var, item_id, label) in [
            ("APPDATA", "roaming-config", "漫游配置目录 (AppData\\Roaming)"),
            ("LOCALAPPDATA", "local-config", "本地配置目录 (AppData\\Local)"),
        ] {
            if let Some(base) = resolve_env_var(env_var) {
                let probe = PathBuf::from(&base).join(&clean_name);
                if probe.exists() {
                    let tpl = format!("%{}%\\{}", env_var, clean_name);
                    detect_paths.push(tpl.clone());
                    items.push(RuleItem {
                        id: item_id.to_string(),
                        name: label.to_string(),
                        item_type: "directory".to_string(),
                        path: tpl,
                        include: vec![],
                        exclude: vec!["**/Cache/**".to_string(), "**/*.log".to_string()],
                        default_selected: true,
                        note: "自动探测到的配置目录".to_string(),
                    });
                }
            }
        }
        // Probe HKCU\Software\<AppName>
        let reg_probe = format!("HKCU\\Software\\{}", clean_name);
        if registry_key_exists(&reg_probe) {
            detect_registry.push(reg_probe.clone());
            items.push(RuleItem {
                id: "hkcu-registry".to_string(),
                name: "用户注册表设置".to_string(),
                item_type: "registry".to_string(),
                path: reg_probe,
                include: vec![],
                exclude: vec![],
                default_selected: true,
                note: "自动探测到的 HKCU 注册表键".to_string(),
            });
        }
        // Fallback: if nothing found under AppData/Registry, add parent dir or exe file's config sibling
        if items.is_empty() {
            if let Some(parent) = p.parent() {
                items.push(RuleItem {
                    id: "app-dir-configs".to_string(),
                    name: "程序目录配置文件".to_string(),
                    item_type: "directory".to_string(),
                    path: templatize_path(parent),
                    include: vec![
                        "*.ini".to_string(),
                        "*.json".to_string(),
                        "*.yaml".to_string(),
                        "*.yml".to_string(),
                        "*.toml".to_string(),
                        "*.cfg".to_string(),
                        "*.xml".to_string(),
                    ],
                    exclude: vec!["**/*.log".to_string()],
                    default_selected: true,
                    note: "绿色/便携软件目录配置（可使用右侧 AI 助手细化规则）".to_string(),
                });
            }
        }
    } else {
        // Directory dropped directly -> treat as config directory
        let tpl = templatize_path(&p);
        detect_paths.push(tpl.clone());
        items.push(RuleItem {
            id: "config-dir".to_string(),
            name: format!("{} 配置目录", clean_name),
            item_type: "directory".to_string(),
            path: tpl,
            include: vec![],
            exclude: vec!["**/Cache/**".to_string(), "**/*.log".to_string(), "**/*.tmp".to_string()],
            default_selected: true,
            note: "拖入添加的配置目录".to_string(),
        });
    }

    let md = generate_rule_markdown(
        &id,
        &clean_name,
        "自定义",
        "桌面应用",
        "manual",
        &["手动添加".to_string()],
        &detect_paths,
        &detect_registry,
        &detect_exes,
        &format!("通过路径 `{}` 添加的 {} 配置迁移规则。可在规则编辑器或右侧 AI 助手中进一步补充路径与注册表项。", templatize_path(&p), clean_name),
        &format!("协助用户完善 {} 的配置文件路径与 Windows 注册表规则，注意排除缓存与临时日志。", clean_name),
        &items,
    );

    let dest = custom_dir.join(format!("{}.rule.md", sanitize_filename_segment(&clean_name)));
    fs::write(&dest, &md).map_err(|e| format!("保存新规则文件失败: {}", e))?;
    parse_rule_markdown(&md, &dest, "custom")
}

pub fn save_rule_markdown(raw_markdown: &str, settings: &AppSettings) -> Result<AppRule, String> {
    let parsed = parse_rule_markdown(raw_markdown, Path::new("pending.rule.md"), "custom")?;
    let custom_dir = resolve_path_from_root(&settings.rules_dir).join("custom");
    fs::create_dir_all(&custom_dir).map_err(|e| format!("无法创建自定义规则目录: {}", e))?;
    let dest = custom_dir.join(format!(
        "{}.rule.md",
        sanitize_filename_segment(&parsed.frontmatter.name)
    ));
    fs::write(&dest, raw_markdown).map_err(|e| format!("写入规则文件失败: {}", e))?;
    parse_rule_markdown(raw_markdown, &dest, "custom")
}

pub fn delete_custom_rule(app_id: &str, settings: &AppSettings) -> Result<(), String> {
    let custom_dir = resolve_path_from_root(&settings.rules_dir).join("custom");
    if !custom_dir.exists() {
        return Ok(());
    }
    if let Ok(entries) = fs::read_dir(&custom_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Ok(content) = fs::read_to_string(&p) {
                    if let Ok(rule) = parse_rule_markdown(&content, &p, "custom") {
                        if rule.frontmatter.id == app_id {
                            fs::remove_file(&p)
                                .map_err(|e| format!("删除规则文件失败: {}", e))?;
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
    Err(format!("未找到可删除的自定义规则: {}", app_id))
}
