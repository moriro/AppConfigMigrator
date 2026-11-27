use crate::models::{AppRule, RuleFrontmatter, RuleItem};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct RuleYamlPayload {
    #[allow(dead_code)]
    #[serde(default)]
    version: Option<u32>,
    #[serde(default)]
    items: Vec<RuleItem>,
}

/// Parses an `AppName.rule.md` document (Option A: YAML frontmatter + Markdown sections + YAML rule fence).
pub fn parse_rule_markdown(content: &str, file_path: &Path, tier: &str) -> Result<AppRule, String> {
    let normalized = content.replace("\r\n", "\n");
    let trimmed = normalized.trim_start_matches('\u{feff}');

    let (fm_str, body) = extract_frontmatter(trimmed)?;
    let frontmatter: RuleFrontmatter =
        serde_yaml::from_str(fm_str).map_err(|e| format!("Frontmatter YAML 解析失败: {}", e))?;

    let description = extract_section(body, &["说明", "Description"]).unwrap_or_default();
    let ai_prompt =
        extract_section(body, &["AI 提示词", "提示词", "AI Prompt", "Prompt"]).unwrap_or_default();
    let rule_section = extract_section(body, &["规则", "Rules", "Rule"]).unwrap_or_else(|| body.to_string());

    let yaml_block = extract_yaml_fence(&rule_section)
        .or_else(|| extract_yaml_fence(body))
        .ok_or_else(|| "未找到 ```yaml 规则代码块".to_string())?;

    let payload: RuleYamlPayload =
        serde_yaml::from_str(&yaml_block).map_err(|e| format!("规则 YAML 解析失败: {}", e))?;

    Ok(AppRule {
        frontmatter,
        description: description.trim().to_string(),
        ai_prompt: ai_prompt.trim().to_string(),
        items: payload.items,
        raw_markdown: content.to_string(),
        file_path: file_path.to_string_lossy().to_string(),
        tier: tier.to_string(),
    })
}

fn extract_frontmatter(input: &str) -> Result<(&str, &str), String> {
    let rest = input
        .strip_prefix("---\n")
        .ok_or_else(|| "规则文件缺少顶部 YAML Frontmatter (---)".to_string())?;
    if let Some(end_idx) = rest.find("\n---\n") {
        let fm = &rest[..end_idx];
        let body = &rest[end_idx + 5..];
        Ok((fm, body))
    } else if let Some(end_idx) = rest.find("\n---") {
        let fm = &rest[..end_idx];
        let body = &rest[end_idx + 4..];
        Ok((fm, body))
    } else {
        Err("Frontmatter 未正确闭合 (缺少结束 ---)".to_string())
    }
}

fn extract_section(body: &str, headings: &[&str]) -> Option<String> {
    let mut capturing = false;
    let mut in_fence = false;
    let mut buf = Vec::new();

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence && trimmed.starts_with("## ") {
            let title = trimmed.trim_start_matches("## ").trim();
            if capturing {
                break;
            }
            if headings.iter().any(|h| h.eq_ignore_ascii_case(title)) {
                capturing = true;
                continue;
            }
        }
        if capturing {
            buf.push(line);
        }
    }

    if capturing {
        Some(buf.join("\n").trim().to_string())
    } else {
        None
    }
}

fn extract_yaml_fence(section: &str) -> Option<String> {
    let mut in_yaml = false;
    let mut buf = Vec::new();
    for line in section.lines() {
        let t = line.trim();
        if !in_yaml {
            if t == "```yaml" || t == "```yml" {
                in_yaml = true;
            }
        } else if t.starts_with("```") {
            return Some(buf.join("\n"));
        } else {
            buf.push(line);
        }
    }
    None
}

/// Generates a clean `AppName.rule.md` template for newly added apps.
pub fn generate_rule_markdown(
    id: &str,
    name: &str,
    vendor: &str,
    category: &str,
    source: &str,
    tags: &[String],
    detect_paths: &[String],
    detect_registry: &[String],
    detect_executables: &[String],
    description: &str,
    ai_prompt: &str,
    items: &[RuleItem],
) -> String {
    let tags_yaml = if tags.is_empty() {
        "[]".to_string()
    } else {
        format!("[{}]", tags.join(", "))
    };

    let format_list = |vals: &[String]| -> String {
        if vals.is_empty() {
            " []".to_string()
        } else {
            let mut s = String::new();
            for v in vals {
                s.push_str(&format!("\n    - \"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"")));
            }
            s
        }
    };

    let mut items_yaml = String::from("version: 1\nitems:\n");
    for item in items {
        items_yaml.push_str(&format!(
            "  - id: {}\n    name: {}\n    type: {}\n    path: \"{}\"\n    defaultSelected: {}\n",
            item.id,
            item.name,
            item.item_type,
            item.path.replace('\\', "\\\\").replace('"', "\\\""),
            item.default_selected
        ));
        if !item.include.is_empty() {
            items_yaml.push_str("    include:\n");
            for inc in &item.include {
                items_yaml.push_str(&format!("      - \"{}\"\n", inc));
            }
        }
        if !item.exclude.is_empty() {
            items_yaml.push_str("    exclude:\n");
            for exc in &item.exclude {
                items_yaml.push_str(&format!("      - \"{}\"\n", exc));
            }
        }
        if !item.note.is_empty() {
            items_yaml.push_str(&format!("    note: {}\n", item.note));
        }
    }

    format!(
        "---\nid: {id}\nname: {name}\nvendor: {vendor}\ncategory: {category}\nsource: {source}\ntags: {tags_yaml}\nplatforms: [windows]\ndetect:\n  paths:{paths}\n  registry:{regs}\n  executables:{exes}\n---\n\n# {name}\n\n## 说明\n{description}\n\n## AI 提示词\n{ai_prompt}\n\n## 规则\n```yaml\n{items_yaml}```\n",
        id = id,
        name = name,
        vendor = vendor,
        category = category,
        source = source,
        tags_yaml = tags_yaml,
        paths = format_list(detect_paths),
        regs = format_list(detect_registry),
        exes = format_list(detect_executables),
        description = description,
        ai_prompt = ai_prompt,
        items_yaml = items_yaml
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_parse_blender_preset() {
        let md = r#"---
id: blender
name: Blender
vendor: Blender Foundation
category: 3D / CG
source: preset
tags: [3D, 开源]
platforms: [windows]
detect:
  paths:
    - "%APPDATA%\\Blender Foundation\\Blender"
---

# Blender

## 说明
测试说明文本。

## AI 提示词
跨版本注意兼容。

## 规则
```yaml
version: 1
items:
  - id: cfg
    name: 配置
    type: directory
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\config"
    defaultSelected: true
```
"#;
        let parsed = parse_rule_markdown(md, &PathBuf::from("Blender.rule.md"), "preset").unwrap();
        assert_eq!(parsed.frontmatter.id, "blender");
        assert_eq!(parsed.frontmatter.vendor, "Blender Foundation");
        assert_eq!(parsed.description, "测试说明文本。");
        assert_eq!(parsed.ai_prompt, "跨版本注意兼容。");
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.items[0].item_type, "directory");
    }

    #[test]
    fn test_parse_all_four_preset_files() {
        let presets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("rules")
            .join("presets");
        let expected = [
            ("Adobe Photoshop.rule.md", "adobe-photoshop", "Adobe"),
            ("Autodesk AutoCAD.rule.md", "autodesk-autocad", "Autodesk"),
            ("Siemens NX2412.rule.md", "siemens-nx2412", "Siemens"),
            ("Blender.rule.md", "blender", "Blender Foundation"),
        ];
        for (fname, exp_id, exp_vendor) in expected {
            let path = presets_dir.join(fname);
            let content = std::fs::read_to_string(&path).expect(&format!("missing {}", fname));
            let rule = parse_rule_markdown(&content, &path, "preset")
                .expect(&format!("failed to parse {}", fname));
            assert_eq!(rule.frontmatter.id, exp_id);
            assert_eq!(rule.frontmatter.vendor, exp_vendor);
            assert!(!rule.description.is_empty());
            assert!(!rule.ai_prompt.is_empty());
            assert!(!rule.items.is_empty());
        }
    }
}
