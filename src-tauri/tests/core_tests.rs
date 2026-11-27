use app_config_migrator_lib::diff_engine::diff_app_with_archive;
use app_config_migrator_lib::models::{AppRule, AppSettings, RuleDetect, RuleFrontmatter, RuleItem};
use app_config_migrator_lib::repo::{export_app_config, import_app_config, list_repo_archives};
use app_config_migrator_lib::rule_parser::parse_rule_markdown;
use app_config_migrator_lib::time_fmt::{build_archive_filename, format_offset_seconds};
use chrono::Local;
use std::fs;
use std::path::PathBuf;

#[test]
fn test_timezone_and_archive_naming() {
    assert_eq!(format_offset_seconds(0), "Z0");
    assert_eq!(format_offset_seconds(8 * 3600), "E8");
    assert_eq!(format_offset_seconds(-8 * 3600), "W8");
    assert_eq!(format_offset_seconds(5 * 3600 + 30 * 60), "E5.5");

    let with_note = build_archive_filename("Adobe: Photoshop", "升级前/备份", 1764246770000);
    assert!(with_note.starts_with("Adobe_ Photoshop "));
    assert!(with_note.contains("「升级前_备份」.zip"));
    assert!(!with_note.contains(':'));
    assert!(!with_note.contains('/'));

    let plain = build_archive_filename("Blender", "", 1764246770000);
    assert!(!plain.contains('「'));
    assert!(plain.ends_with(".zip"));
}

#[test]
fn test_parse_all_four_preset_rule_files() {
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
        let content = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", fname));
        let rule = parse_rule_markdown(&content, &path, "preset")
            .unwrap_or_else(|e| panic!("failed to parse {}: {}", fname, e));
        assert_eq!(rule.frontmatter.id, exp_id);
        assert_eq!(rule.frontmatter.vendor, exp_vendor);
        assert!(!rule.description.is_empty());
        assert!(!rule.ai_prompt.is_empty());
        assert!(!rule.items.is_empty());
    }
}

#[test]
fn test_utf8_zip_export_diff_and_backup_import_roundtrip() {
    let tmp = std::env::temp_dir().join(format!("acm_integ_{}", Local::now().timestamp_millis()));
    let src_dir = tmp.join("app_cfg");
    let repo_dir = tmp.join("repo");
    fs::create_dir_all(&src_dir).unwrap();

    let cfg_file = src_dir.join("中文首选项.ini");
    let keep_file = src_dir.join("theme.json");
    fs::write(&cfg_file, "mode=dark\nzoom=100\n").unwrap();
    fs::write(&keep_file, "{\"accent\":\"sky\"}\n").unwrap();

    let rule = AppRule {
        frontmatter: RuleFrontmatter {
            id: "test-acm".into(),
            name: "测试软件".into(),
            vendor: "ACM".into(),
            category: "工具".into(),
            source: "manual".into(),
            tags: vec!["测试".into()],
            platforms: vec!["windows".into()],
            detect: RuleDetect::default(),
        },
        description: "集成测试规则".into(),
        ai_prompt: "测试提示词".into(),
        items: vec![RuleItem {
            id: "cfg".into(),
            name: "主配置".into(),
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

    // 1. Export UTF-8 ZIP with Chinese note
    let exported = export_app_config(&rule, &["cfg".into()], "初始快照", &settings).unwrap();
    assert!(exported.success);
    assert_eq!(exported.processed_files, 2);
    let zip_path = exported.archive_path.clone().unwrap();
    assert!(zip_path.contains("「初始快照」.zip"));

    // 2. Verify list_repo_archives reads manifest without extracting
    let listed = list_repo_archives(&settings, Some("test-acm"));
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].note, "初始快照");
    assert_eq!(listed[0].file_count, 2);

    // 3. Modify 1 file, add 1 file, remove 1 file -> verify Diff engine (green/red/orange)
    fs::write(&cfg_file, "mode=light\nzoom=125\n").unwrap();
    fs::remove_file(&keep_file).unwrap();
    fs::write(src_dir.join("added.txt"), "hello\n").unwrap();

    let report = diff_app_with_archive(&rule, &zip_path, &["cfg".into()]).unwrap();
    assert_eq!(report.modified_count, 1);
    assert_eq!(report.removed_count, 1);
    assert_eq!(report.added_count, 1);

    // 4. Backup & Import -> creates automatic backup archive and restores original content
    let imported = import_app_config(&rule, &zip_path, &["cfg".into()], true, &settings).unwrap();
    assert!(imported.success);
    assert!(imported.backup_archive_path.is_some());
    assert_eq!(fs::read_to_string(&cfg_file).unwrap(), "mode=dark\nzoom=100\n");
    assert!(keep_file.exists());

    let listed_after = list_repo_archives(&settings, Some("test-acm"));
    assert_eq!(listed_after.len(), 2);

    let _ = fs::remove_dir_all(&tmp);
}
