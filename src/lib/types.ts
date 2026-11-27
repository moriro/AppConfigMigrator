export type LlmProtocol = 'openai_chat' | 'openai_responses' | 'anthropic';

export interface LlmSettings {
  protocol: LlmProtocol;
  baseUrl: string;
  apiKey: string;
  model: string;
  temperature: number;
  customSystemPrompt: string;
}

export interface AppSettings {
  theme: 'light' | 'dark';
  timeFormat: string;
  repoDir: string;
  rulesDir: string;
  autoBackupBeforeImport: boolean;
  defaultExportNote: string;
  llm: LlmSettings;
}

export interface RuleDetect {
  paths: string[];
  registry: string[];
  executables: string[];
}

export interface RuleFrontmatter {
  id: string;
  name: string;
  vendor: string;
  category: string;
  source: 'preset' | 'auto' | 'manual' | 'ai' | 'community' | string;
  tags: string[];
  platforms: string[];
  detect: RuleDetect;
}

export interface RuleItem {
  id: string;
  name: string;
  type: 'file' | 'directory' | 'registry' | string;
  path: string;
  include: string[];
  exclude: string[];
  defaultSelected: boolean;
  note: string;
}

export interface AppRule {
  frontmatter: RuleFrontmatter;
  description: string;
  aiPrompt: string;
  items: RuleItem[];
  rawMarkdown: string;
  filePath: string;
  tier: 'preset' | 'custom' | 'community' | string;
}

export interface AppEntry {
  rule: AppRule;
  installed: boolean;
  installPath: string | null;
  totalSizeBytes: number;
  fileCount: number;
  installedAt: number | null;
  modifiedAt: number | null;
  archiveCount: number;
}

export interface InspectedItem {
  item: RuleItem;
  resolvedPaths: string[];
  exists: boolean;
  sizeBytes: number;
  fileCount: number;
  modifiedAt: number | null;
  registryKeyCount: number;
  registryValueCount: number;
}

export interface ArchiveSummary {
  archiveName: string;
  archivePath: string;
  appId: string;
  appName: string;
  vendor: string;
  createdAt: number;
  timezone: string;
  note: string;
  zipSizeBytes: number;
  fileCount: number;
  registryCount: number;
  itemIds: string[];
}

export interface ArchivePreviewEntry {
  path: string;
  sizeBytes: number;
  isDir: boolean;
}

export interface ArchivePreview {
  summary: ArchiveSummary;
  entries: ArchivePreviewEntry[];
  ruleMarkdown: string | null;
}

export interface DiffLine {
  tag: 'equal' | 'insert' | 'delete';
  oldLine: number | null;
  newLine: number | null;
  content: string;
}

export interface DiffEntry {
  status: 'added' | 'removed' | 'modified' | 'unchanged';
  itemId: string;
  itemName: string;
  kind: 'file' | 'registry';
  path: string;
  localSize: number | null;
  archiveSize: number | null;
  localModifiedAt: number | null;
  archiveModifiedAt: number | null;
  isBinary: boolean;
  lines: DiffLine[];
}

export interface DiffReport {
  appId: string;
  archiveName: string;
  archivePath: string;
  addedCount: number;
  removedCount: number;
  modifiedCount: number;
  unchangedCount: number;
  entries: DiffEntry[];
}

export interface OperationResult {
  success: boolean;
  message: string;
  archivePath: string | null;
  backupArchivePath: string | null;
  processedFiles: number;
  processedRegistryKeys: number;
  warnings: string[];
}

export interface ChatMessage {
  role: 'user' | 'assistant';
  content: string;
  timestamp?: number;
}

export interface AiChatRequest {
  messages: { role: string; content: string }[];
  appContextMarkdown: string | null;
  extraContext: string | null;
}

export interface AiChatResponse {
  reply: string;
  model: string;
  protocol: string;
}
