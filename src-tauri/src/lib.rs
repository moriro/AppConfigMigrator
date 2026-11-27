pub mod diff_engine;
pub mod llm;
pub mod models;
pub mod registry;
pub mod repo;
pub mod rule_parser;
pub mod scanner;
pub mod settings;
pub mod time_fmt;

use models::{
    AiChatRequest, AiChatResponse, AppEntry, AppRule, AppSettings, ArchivePreview, ArchiveSummary,
    ChatMessage, DiffReport, InspectedItem, OperationResult,
};

#[tauri::command]
fn get_settings() -> AppSettings {
    settings::load_settings()
}

#[tauri::command]
fn save_settings(new_settings: AppSettings) -> Result<AppSettings, String> {
    settings::save_settings(&new_settings)?;
    Ok(new_settings)
}

#[tauri::command]
fn get_local_timezone() -> String {
    time_fmt::local_timezone_code()
}

#[tauri::command]
fn scan_apps() -> Vec<AppEntry> {
    let cfg = settings::load_settings();
    let counts = repo::count_archives_by_app(&cfg);
    scanner::scan_all_apps(&cfg, &counts)
}

#[tauri::command]
fn inspect_app_items(app_id: String) -> Result<Vec<InspectedItem>, String> {
    let cfg = settings::load_settings();
    let rules = scanner::load_all_rules(&cfg);
    let rule = rules
        .into_iter()
        .find(|r| r.frontmatter.id == app_id)
        .ok_or_else(|| format!("未找到应用规则: {}", app_id))?;
    Ok(rule.items.iter().map(scanner::inspect_single_item).collect())
}

#[tauri::command]
fn add_app_from_path(path: String) -> Result<AppRule, String> {
    let cfg = settings::load_settings();
    scanner::add_app_from_path(&path, &cfg)
}

#[tauri::command]
fn save_rule_markdown(raw_markdown: String) -> Result<AppRule, String> {
    let cfg = settings::load_settings();
    scanner::save_rule_markdown(&raw_markdown, &cfg)
}

#[tauri::command]
fn delete_custom_rule(app_id: String) -> Result<(), String> {
    let cfg = settings::load_settings();
    scanner::delete_custom_rule(&app_id, &cfg)
}

#[tauri::command]
fn list_repo_archives(app_id: Option<String>) -> Vec<ArchiveSummary> {
    let cfg = settings::load_settings();
    repo::list_repo_archives(&cfg, app_id.as_deref())
}

#[tauri::command]
fn read_archive_preview(archive_path: String) -> Result<ArchivePreview, String> {
    repo::read_archive_preview(&archive_path)
}

#[tauri::command]
fn read_archive_entry_text(archive_path: String, entry_path: String) -> Result<String, String> {
    repo::read_archive_entry_text(&archive_path, &entry_path)
}

#[tauri::command]
fn export_app_config(
    app_id: String,
    selected_item_ids: Vec<String>,
    note: String,
) -> Result<OperationResult, String> {
    let cfg = settings::load_settings();
    let rule = scanner::load_all_rules(&cfg)
        .into_iter()
        .find(|r| r.frontmatter.id == app_id)
        .ok_or_else(|| format!("未找到应用规则: {}", app_id))?;
    repo::export_app_config(&rule, &selected_item_ids, &note, &cfg)
}

#[tauri::command]
fn import_app_config(
    app_id: String,
    archive_path: String,
    selected_item_ids: Vec<String>,
    backup_first: bool,
) -> Result<OperationResult, String> {
    let cfg = settings::load_settings();
    let rule = scanner::load_all_rules(&cfg)
        .into_iter()
        .find(|r| r.frontmatter.id == app_id)
        .ok_or_else(|| format!("未找到应用规则: {}", app_id))?;
    repo::import_app_config(&rule, &archive_path, &selected_item_ids, backup_first, &cfg)
}

#[tauri::command]
fn diff_app_with_archive(
    app_id: String,
    archive_path: String,
    selected_item_ids: Vec<String>,
) -> Result<DiffReport, String> {
    let cfg = settings::load_settings();
    let rule = scanner::load_all_rules(&cfg)
        .into_iter()
        .find(|r| r.frontmatter.id == app_id)
        .ok_or_else(|| format!("未找到应用规则: {}", app_id))?;
    diff_engine::diff_app_with_archive(&rule, &archive_path, &selected_item_ids)
}

#[tauri::command]
async fn ai_chat(request: AiChatRequest) -> Result<AiChatResponse, String> {
    let cfg = settings::load_settings();
    llm::send_ai_chat(&cfg.llm, &request).await
}

#[tauri::command]
async fn test_llm_connection(llm_settings: models::LlmSettings) -> Result<String, String> {
    let req = AiChatRequest {
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: "Reply with OK".to_string(),
        }],
        app_context_markdown: None,
        extra_context: None,
    };
    let res = llm::send_ai_chat(&llm_settings, &req).await?;
    Ok(format!("连接成功 ({} / {}): {}", res.protocol, res.model, res.reply.trim()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            get_local_timezone,
            scan_apps,
            inspect_app_items,
            add_app_from_path,
            save_rule_markdown,
            delete_custom_rule,
            list_repo_archives,
            read_archive_preview,
            read_archive_entry_text,
            export_app_config,
            import_app_config,
            diff_app_with_archive,
            ai_chat,
            test_llm_connection
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
