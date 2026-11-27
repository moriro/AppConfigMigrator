use crate::models::{AppRule, DiffEntry, DiffLine, DiffReport, RegistrySnapshot};
use crate::registry::export_registry_snapshot;
use crate::repo::{compute_sha256, read_manifest_from_zip};
use crate::scanner::collect_item_files;
use similar::{ChangeTag, TextDiff};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use zip::ZipArchive;

const MAX_TEXT_DIFF_BYTES: usize = 512 * 1024;

fn is_probably_text(bytes: &[u8]) -> bool {
    if bytes.len() > MAX_TEXT_DIFF_BYTES {
        return false;
    }
    if bytes.contains(&0) {
        return false;
    }
    std::str::from_utf8(bytes).is_ok()
}

fn compute_text_diff_lines(old_text: &str, new_text: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old_text, new_text);
    let mut lines = Vec::new();
    let mut old_ln = 1usize;
    let mut new_ln = 1usize;

    for change in diff.iter_all_changes() {
        let content = change.value().trim_end_matches(&['\r', '\n'][..]).to_string();
        match change.tag() {
            ChangeTag::Equal => {
                lines.push(DiffLine {
                    tag: "equal".to_string(),
                    old_line: Some(old_ln),
                    new_line: Some(new_ln),
                    content,
                });
                old_ln += 1;
                new_ln += 1;
            }
            ChangeTag::Delete => {
                lines.push(DiffLine {
                    tag: "delete".to_string(),
                    old_line: Some(old_ln),
                    new_line: None,
                    content,
                });
                old_ln += 1;
            }
            ChangeTag::Insert => {
                lines.push(DiffLine {
                    tag: "insert".to_string(),
                    old_line: None,
                    new_line: Some(new_ln),
                    content,
                });
                new_ln += 1;
            }
        }
        if lines.len() >= 400 {
            lines.push(DiffLine {
                tag: "equal".to_string(),
                old_line: None,
                new_line: None,
                content: "...（差异超过 400 行，已截断）...".to_string(),
            });
            break;
        }
    }
    lines
}

fn format_registry_lines(snap: &RegistrySnapshot) -> String {
    let mut out = String::new();
    for (subkey, values) in &snap.keys {
        let header = if subkey.is_empty() {
            snap.root_path.clone()
        } else {
            format!("{}\\{}", snap.root_path, subkey)
        };
        out.push_str(&format!("[{}]\n", header));
        for (name, val) in values {
            let label = if name.is_empty() { "(Default)" } else { name };
            out.push_str(&format!("  {} = [{}] {}\n", label, val.value_type, val.data));
        }
    }
    out
}

/// Computes diff between an archive (baseline/old) and current local config (new):
/// - `added` (green): present locally, absent in archive
/// - `removed` (red): present in archive, absent locally
/// - `modified` (orange): differs between archive and local
/// - `unchanged`: identical SHA-256 / content
pub fn diff_app_with_archive(
    rule: &AppRule,
    archive_path_str: &str,
    selected_item_ids: &[String],
) -> Result<DiffReport, String> {
    let archive_path = PathBuf::from(archive_path_str);
    let manifest = read_manifest_from_zip(&archive_path)?;
    let archive_name = archive_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| archive_path_str.to_string());

    let file = File::open(&archive_path).map_err(|e| format!("无法打开归档: {}", e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("无法解析 ZIP: {}", e))?;

    let selected_set: HashSet<&str> = selected_item_ids.iter().map(|s| s.as_str()).collect();
    let item_names: BTreeMap<String, String> = rule
        .items
        .iter()
        .map(|it| (it.id.clone(), it.name.clone()))
        .collect();

    let mut entries = Vec::new();
    let mut added_count = 0usize;
    let mut removed_count = 0usize;
    let mut modified_count = 0usize;
    let mut unchanged_count = 0usize;

    for item in &rule.items {
        if !selected_set.is_empty() && !selected_set.contains(item.id.as_str()) {
            continue;
        }
        let item_name = item_names
            .get(&item.id)
            .cloned()
            .unwrap_or_else(|| item.id.clone());

        if item.item_type == "registry" {
            let local_snap = export_registry_snapshot(&item.path).ok();
            let archive_snap: Option<RegistrySnapshot> = manifest
                .registries
                .iter()
                .find(|r| r.item_id == item.id)
                .and_then(|r| {
                    let mut zf = zip.by_name(&r.json_zip_path).ok()?;
                    let mut s = String::new();
                    zf.read_to_string(&mut s).ok()?;
                    serde_json::from_str(&s).ok()
                });

            match (archive_snap, local_snap) {
                (None, None) => {}
                (None, Some(loc)) => {
                    added_count += 1;
                    let text = format_registry_lines(&loc);
                    entries.push(DiffEntry {
                        status: "added".to_string(),
                        item_id: item.id.clone(),
                        item_name,
                        kind: "registry".to_string(),
                        path: item.path.clone(),
                        local_size: Some(text.len() as u64),
                        archive_size: None,
                        local_modified_at: None,
                        archive_modified_at: None,
                        is_binary: false,
                        lines: compute_text_diff_lines("", &text),
                    });
                }
                (Some(arc), None) => {
                    removed_count += 1;
                    let text = format_registry_lines(&arc);
                    entries.push(DiffEntry {
                        status: "removed".to_string(),
                        item_id: item.id.clone(),
                        item_name,
                        kind: "registry".to_string(),
                        path: item.path.clone(),
                        local_size: None,
                        archive_size: Some(text.len() as u64),
                        local_modified_at: None,
                        archive_modified_at: Some(manifest.created_at),
                        is_binary: false,
                        lines: compute_text_diff_lines(&text, ""),
                    });
                }
                (Some(arc), Some(loc)) => {
                    let old_text = format_registry_lines(&arc);
                    let new_text = format_registry_lines(&loc);
                    if old_text == new_text {
                        unchanged_count += 1;
                        entries.push(DiffEntry {
                            status: "unchanged".to_string(),
                            item_id: item.id.clone(),
                            item_name,
                            kind: "registry".to_string(),
                            path: item.path.clone(),
                            local_size: Some(new_text.len() as u64),
                            archive_size: Some(old_text.len() as u64),
                            local_modified_at: None,
                            archive_modified_at: Some(manifest.created_at),
                            is_binary: false,
                            lines: vec![],
                        });
                    } else {
                        modified_count += 1;
                        entries.push(DiffEntry {
                            status: "modified".to_string(),
                            item_id: item.id.clone(),
                            item_name,
                            kind: "registry".to_string(),
                            path: item.path.clone(),
                            local_size: Some(new_text.len() as u64),
                            archive_size: Some(old_text.len() as u64),
                            local_modified_at: None,
                            archive_modified_at: Some(manifest.created_at),
                            is_binary: false,
                            lines: compute_text_diff_lines(&old_text, &new_text),
                        });
                    }
                }
            }
            continue;
        }

        // File / Directory comparison
        let local_files = collect_item_files(item);
        let mut local_map = BTreeMap::new();
        for lf in local_files {
            local_map.insert(lf.rel_path.clone(), lf);
        }

        let mut archive_map = BTreeMap::new();
        for af in manifest.files.iter().filter(|f| f.item_id == item.id) {
            archive_map.insert(af.rel_path.clone(), af);
        }

        let all_keys: BTreeSet<String> = local_map
            .keys()
            .chain(archive_map.keys())
            .cloned()
            .collect();

        for rel in all_keys {
            match (archive_map.get(&rel), local_map.get(&rel)) {
                (None, Some(loc)) => {
                    added_count += 1;
                    let bytes = fs::read(&loc.abs_path).unwrap_or_default();
                    let is_bin = !is_probably_text(&bytes);
                    let lines = if !is_bin {
                        compute_text_diff_lines("", &String::from_utf8_lossy(&bytes))
                    } else {
                        vec![]
                    };
                    entries.push(DiffEntry {
                        status: "added".to_string(),
                        item_id: item.id.clone(),
                        item_name: item_name.clone(),
                        kind: "file".to_string(),
                        path: rel,
                        local_size: Some(loc.size_bytes),
                        archive_size: None,
                        local_modified_at: loc.modified_at,
                        archive_modified_at: None,
                        is_binary: is_bin,
                        lines,
                    });
                }
                (Some(arc), None) => {
                    removed_count += 1;
                    let mut arc_bytes = Vec::new();
                    if let Ok(mut zf) = zip.by_name(&arc.zip_path) {
                        let _ = zf.read_to_end(&mut arc_bytes);
                    }
                    let is_bin = !is_probably_text(&arc_bytes);
                    let lines = if !is_bin {
                        compute_text_diff_lines(&String::from_utf8_lossy(&arc_bytes), "")
                    } else {
                        vec![]
                    };
                    entries.push(DiffEntry {
                        status: "removed".to_string(),
                        item_id: item.id.clone(),
                        item_name: item_name.clone(),
                        kind: "file".to_string(),
                        path: rel,
                        local_size: None,
                        archive_size: Some(arc.size_bytes),
                        local_modified_at: None,
                        archive_modified_at: arc.modified_at,
                        is_binary: is_bin,
                        lines,
                    });
                }
                (Some(arc), Some(loc)) => {
                    let loc_bytes = fs::read(&loc.abs_path).unwrap_or_default();
                    let loc_sha = compute_sha256(&loc_bytes);
                    if loc_sha == arc.sha256 {
                        unchanged_count += 1;
                        entries.push(DiffEntry {
                            status: "unchanged".to_string(),
                            item_id: item.id.clone(),
                            item_name: item_name.clone(),
                            kind: "file".to_string(),
                            path: rel,
                            local_size: Some(loc.size_bytes),
                            archive_size: Some(arc.size_bytes),
                            local_modified_at: loc.modified_at,
                            archive_modified_at: arc.modified_at,
                            is_binary: false,
                            lines: vec![],
                        });
                    } else {
                        modified_count += 1;
                        let mut arc_bytes = Vec::new();
                        if let Ok(mut zf) = zip.by_name(&arc.zip_path) {
                            let _ = zf.read_to_end(&mut arc_bytes);
                        }
                        let is_bin = !(is_probably_text(&arc_bytes) && is_probably_text(&loc_bytes));
                        let lines = if !is_bin {
                            compute_text_diff_lines(
                                &String::from_utf8_lossy(&arc_bytes),
                                &String::from_utf8_lossy(&loc_bytes),
                            )
                        } else {
                            vec![]
                        };
                        entries.push(DiffEntry {
                            status: "modified".to_string(),
                            item_id: item.id.clone(),
                            item_name: item_name.clone(),
                            kind: "file".to_string(),
                            path: rel,
                            local_size: Some(loc.size_bytes),
                            archive_size: Some(arc.size_bytes),
                            local_modified_at: loc.modified_at,
                            archive_modified_at: arc.modified_at,
                            is_binary: is_bin,
                            lines,
                        });
                    }
                }
                (None, None) => {}
            }
        }
    }

    // Sort changed entries first: modified, added, removed, unchanged
    entries.sort_by_key(|e| match e.status.as_str() {
        "modified" => 0,
        "added" => 1,
        "removed" => 2,
        _ => 3,
    });

    Ok(DiffReport {
        app_id: rule.frontmatter.id.clone(),
        archive_name,
        archive_path: archive_path_str.to_string(),
        added_count,
        removed_count,
        modified_count,
        unchanged_count,
        entries,
    })
}
