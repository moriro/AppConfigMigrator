use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmSettings {
    /// "openai_chat" | "openai_responses" | "anthropic"
    pub protocol: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub temperature: f32,
    pub custom_system_prompt: String,
}

impl Default for LlmSettings {
    fn default() -> Self {
        Self {
            protocol: "openai_chat".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: String::new(),
            model: "gpt-4.1-mini".to_string(),
            temperature: 0.3,
            custom_system_prompt: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// "light" | "dark"
    pub theme: String,
    /// e.g. "YYYY/MM/DD hh:mm:ss {timezone}" or "YYYYMMDD hhmmss {timezone}"
    pub time_format: String,
    pub repo_dir: String,
    pub rules_dir: String,
    pub auto_backup_before_import: bool,
    pub default_export_note: String,
    pub llm: LlmSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            time_format: "YYYY/MM/DD hh:mm:ss {timezone}".to_string(),
            repo_dir: "repo".to_string(),
            rules_dir: "rules".to_string(),
            auto_backup_before_import: true,
            default_export_note: String::new(),
            llm: LlmSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDetect {
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub registry: Vec<String>,
    #[serde(default)]
    pub executables: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleFrontmatter {
    pub id: String,
    pub name: String,
    #[serde(default = "default_vendor")]
    pub vendor: String,
    #[serde(default = "default_category")]
    pub category: String,
    /// "preset" | "auto" | "manual" | "ai" | "community"
    #[serde(default = "default_source")]
    pub source: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_platforms")]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub detect: RuleDetect,
}

fn default_vendor() -> String {
    "Custom".to_string()
}

fn default_category() -> String {
    "通用工具".to_string()
}

fn default_source() -> String {
    "manual".to_string()
}

fn default_platforms() -> Vec<String> {
    vec!["windows".to_string()]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleItem {
    pub id: String,
    pub name: String,
    /// "file" | "directory" | "registry"
    #[serde(rename = "type")]
    pub item_type: String,
    pub path: String,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default = "default_true")]
    pub default_selected: bool,
    #[serde(default)]
    pub note: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRule {
    pub frontmatter: RuleFrontmatter,
    pub description: String,
    pub ai_prompt: String,
    pub items: Vec<RuleItem>,
    pub raw_markdown: String,
    pub file_path: String,
    /// "preset" | "custom" | "community"
    pub tier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub rule: AppRule,
    pub installed: bool,
    pub install_path: Option<String>,
    pub total_size_bytes: u64,
    pub file_count: usize,
    pub installed_at: Option<i64>,
    pub modified_at: Option<i64>,
    pub archive_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectedItem {
    pub item: RuleItem,
    pub resolved_paths: Vec<String>,
    pub exists: bool,
    pub size_bytes: u64,
    pub file_count: usize,
    pub modified_at: Option<i64>,
    pub registry_key_count: usize,
    pub registry_value_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestFileRecord {
    pub item_id: String,
    pub zip_path: String,
    pub rel_path: String,
    pub target_base: String,
    pub original_path: String,
    pub size_bytes: u64,
    pub modified_at: Option<i64>,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestRegistryRecord {
    pub item_id: String,
    pub root_path: String,
    pub json_zip_path: String,
    pub reg_zip_path: String,
    pub key_count: usize,
    pub value_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveManifest {
    pub format_version: u32,
    pub app_id: String,
    pub app_name: String,
    pub vendor: String,
    pub created_at: i64,
    pub timezone: String,
    pub note: String,
    pub item_ids: Vec<String>,
    pub files: Vec<ManifestFileRecord>,
    pub registries: Vec<ManifestRegistryRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSummary {
    pub archive_name: String,
    pub archive_path: String,
    pub app_id: String,
    pub app_name: String,
    pub vendor: String,
    pub created_at: i64,
    pub timezone: String,
    pub note: String,
    pub zip_size_bytes: u64,
    pub file_count: usize,
    pub registry_count: usize,
    pub item_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePreviewEntry {
    pub path: String,
    pub size_bytes: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePreview {
    pub summary: ArchiveSummary,
    pub entries: Vec<ArchivePreviewEntry>,
    pub rule_markdown: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegValueEntry {
    pub value_type: String,
    pub data: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrySnapshot {
    pub root_path: String,
    /// subkey relative path ("" for root) -> (value_name -> entry)
    pub keys: BTreeMap<String, BTreeMap<String, RegValueEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    /// "equal" | "insert" | "delete"
    pub tag: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffEntry {
    /// "added" | "removed" | "modified" | "unchanged"
    pub status: String,
    pub item_id: String,
    pub item_name: String,
    /// "file" | "registry"
    pub kind: String,
    pub path: String,
    pub local_size: Option<u64>,
    pub archive_size: Option<u64>,
    pub local_modified_at: Option<i64>,
    pub archive_modified_at: Option<i64>,
    pub is_binary: bool,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffReport {
    pub app_id: String,
    pub archive_name: String,
    pub archive_path: String,
    pub added_count: usize,
    pub removed_count: usize,
    pub modified_count: usize,
    pub unchanged_count: usize,
    pub entries: Vec<DiffEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationResult {
    pub success: bool,
    pub message: String,
    pub archive_path: Option<String>,
    pub backup_archive_path: Option<String>,
    pub processed_files: usize,
    pub processed_registry_keys: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatRequest {
    pub messages: Vec<ChatMessage>,
    pub app_context_markdown: Option<String>,
    pub extra_context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatResponse {
    pub reply: String,
    pub model: String,
    pub protocol: String,
}
