import type {
  AiChatRequest,
  AiChatResponse,
  AppEntry,
  AppRule,
  AppSettings,
  ArchivePreview,
  ArchiveSummary,
  DiffReport,
  InspectedItem,
  LlmSettings,
  OperationResult,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

export async function openPathDialog(options: {
  directory?: boolean;
  title?: string;
  filters?: { name: string; extensions: string[] }[];
}): Promise<string | null> {
  if (!isTauriRuntime()) {
    const manual = window.prompt(options.title || '请输入本地文件或目录路径：');
    return manual?.trim() || null;
  }
  const { open } = await import('@tauri-apps/plugin-dialog');
  const selected = await open({
    multiple: false,
    directory: options.directory ?? false,
    title: options.title,
    filters: options.filters,
  });
  return typeof selected === 'string' ? selected : null;
}

// --- Browser Preview Fallback (only used when running `npm run dev` outside Tauri) ---
const MOCK_SETTINGS_KEY = 'acm_preview_settings_v1';

const DEFAULT_SETTINGS: AppSettings = {
  theme: 'dark',
  timeFormat: 'YYYY/MM/DD hh:mm:ss {timezone}',
  repoDir: 'repo',
  rulesDir: 'rules',
  autoBackupBeforeImport: true,
  defaultExportNote: '',
  llm: {
    protocol: 'openai_chat',
    baseUrl: 'https://api.openai.com/v1',
    apiKey: '',
    model: 'gpt-4.1-mini',
    temperature: 0.3,
    customSystemPrompt: '',
  },
};

function makeMockApps(): AppEntry[] {
  const now = Date.now();
  return [
    {
      rule: {
        frontmatter: {
          id: 'adobe-photoshop',
          name: 'Photoshop',
          vendor: 'Adobe',
          category: '图像设计',
          source: 'preset',
          tags: ['平面设计', '修图', 'Creative Cloud'],
          platforms: ['windows'],
          detect: { paths: ['%APPDATA%\\Adobe\\Adobe Photoshop *'], registry: [], executables: ['Photoshop.exe'] },
        },
        description: '备份与迁移 Adobe Photoshop 首选项、自定义快捷键、工作区布局、画笔/动作预设与 UXP 插件设置。',
        aiPrompt: '跨大版本迁入时提醒用户核对年份子目录，优先保留工作区、动作与快捷键。',
        items: [
          {
            id: 'ps-settings',
            name: '核心首选项、快捷键与动作设置',
            type: 'directory',
            path: '%APPDATA%\\Adobe\\Adobe Photoshop *\\Adobe Photoshop * Settings',
            include: [],
            exclude: ['**/AutoRecover/**'],
            defaultSelected: true,
            note: '包含首选项(.psp)、快捷键与工作区',
          },
          {
            id: 'ps-presets',
            name: '用户预设（画笔/渐变/色板/样式）',
            type: 'directory',
            path: '%APPDATA%\\Adobe\\Adobe Photoshop *\\Presets',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: '自定义画笔、图案与脚本预设',
          },
          {
            id: 'ps-registry',
            name: 'Photoshop 注册表用户项',
            type: 'registry',
            path: 'HKCU\\Software\\Adobe\\Photoshop',
            include: [],
            exclude: [],
            defaultSelected: false,
            note: '窗口状态与部分偏好注册表项',
          },
        ],
        rawMarkdown: '---\nid: adobe-photoshop\nname: Photoshop\nvendor: Adobe\n---\n# Photoshop\n',
        filePath: 'rules/presets/Adobe Photoshop.rule.md',
        tier: 'preset',
      },
      installed: true,
      installPath: 'C:\\Users\\User\\AppData\\Roaming\\Adobe\\Adobe Photoshop 2025',
      totalSizeBytes: 18_452_120,
      fileCount: 64,
      installedAt: now - 86400_000 * 92,
      modifiedAt: now - 3600_000 * 5,
      archiveCount: 2,
    },
    {
      rule: {
        frontmatter: {
          id: 'autodesk-autocad',
          name: 'AutoCAD',
          vendor: 'Autodesk',
          category: 'CAD / 工程制图',
          source: 'preset',
          tags: ['CAD', '2D/3D', '工程制图'],
          platforms: ['windows'],
          detect: { paths: ['%APPDATA%\\Autodesk\\AutoCAD *'], registry: ['HKCU\\Software\\Autodesk\\AutoCAD'], executables: ['acad.exe'] },
        },
        description: '备份 AutoCAD 命令别名 (acad.pgp)、界面 (.cuix)、打印样式 (.ctb/.pc3)、样板 (.dwt) 及 Profile 注册表。',
        aiPrompt: '跨大版本迁移时重点迁移 Support 与 Plotters，并提示检查注册表绝对路径。',
        items: [
          {
            id: 'acad-support',
            name: '支持文件（acad.pgp / .cuix / 线型与填充）',
            type: 'directory',
            path: '%APPDATA%\\Autodesk\\AutoCAD *\\R*\\*\\Support',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: '核心自定义配置',
          },
          {
            id: 'acad-registry',
            name: 'AutoCAD 用户配置与 Profile 注册表',
            type: 'registry',
            path: 'HKCU\\Software\\Autodesk\\AutoCAD',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: '界面选项与搜索路径',
          },
        ],
        rawMarkdown: '---\nid: autodesk-autocad\nname: AutoCAD\nvendor: Autodesk\n---\n# AutoCAD\n',
        filePath: 'rules/presets/Autodesk AutoCAD.rule.md',
        tier: 'preset',
      },
      installed: true,
      installPath: 'C:\\Users\\User\\AppData\\Roaming\\Autodesk\\AutoCAD 2025',
      totalSizeBytes: 9_214_000,
      fileCount: 38,
      installedAt: now - 86400_000 * 140,
      modifiedAt: now - 86400_000 * 2,
      archiveCount: 1,
    },
    {
      rule: {
        frontmatter: {
          id: 'siemens-nx2412',
          name: 'NX2412',
          vendor: 'Siemens',
          category: 'CAD / CAM / CAE',
          source: 'preset',
          tags: ['工业设计', '三维建模', 'PLM', 'NX'],
          platforms: ['windows'],
          detect: { paths: ['%LOCALAPPDATA%\\Siemens\\NX2412'], registry: [], executables: ['ugraf.exe'] },
        },
        description: '备份 Siemens NX 2412 用户角色 (.mtx)、用户默认设置 (NX_user.dpv)、对话框记忆与注册表首选项。',
        aiPrompt: '注意 user.mtx、NX_user.dpv 与 UGII_USER_DIR 路径映射，避免覆盖许可证路径。',
        items: [
          {
            id: 'nx2412-local',
            name: '本地用户角色、默认设置与对话框记忆',
            type: 'directory',
            path: '%LOCALAPPDATA%\\Siemens\\NX2412',
            include: [],
            exclude: ['**/*.syslog'],
            defaultSelected: true,
            note: 'user.mtx / NX_user.dpv / DialogMemory.dlx',
          },
          {
            id: 'nx2412-registry',
            name: 'NX2412 用户注册表项',
            type: 'registry',
            path: 'HKCU\\Software\\Unigraphics Solutions\\NX\\2412',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: '窗口布局与用户级偏好',
          },
        ],
        rawMarkdown: '---\nid: siemens-nx2412\nname: NX2412\nvendor: Siemens\n---\n# NX2412\n',
        filePath: 'rules/presets/Siemens NX2412.rule.md',
        tier: 'preset',
      },
      installed: false,
      installPath: null,
      totalSizeBytes: 0,
      fileCount: 0,
      installedAt: null,
      modifiedAt: null,
      archiveCount: 0,
    },
    {
      rule: {
        frontmatter: {
          id: 'blender',
          name: 'Blender',
          vendor: 'Blender Foundation',
          category: '3D / CG',
          source: 'preset',
          tags: ['3D', '建模', '渲染', '开源'],
          platforms: ['windows'],
          detect: { paths: ['%APPDATA%\\Blender Foundation\\Blender'], registry: [], executables: ['blender.exe'] },
        },
        description: '备份 Blender 用户首选项 (userpref.blend)、启动文件、快捷键与主题预设以及插件。',
        aiPrompt: '跨大版本迁入时检查版本号子目录与插件 API 兼容性。',
        items: [
          {
            id: 'blender-config',
            name: '用户首选项与启动文件 (config)',
            type: 'directory',
            path: '%APPDATA%\\Blender Foundation\\Blender\\*\\config',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: 'userpref.blend / startup.blend',
          },
          {
            id: 'blender-presets',
            name: '快捷键、主题与渲染预设',
            type: 'directory',
            path: '%APPDATA%\\Blender Foundation\\Blender\\*\\scripts\\presets',
            include: [],
            exclude: [],
            defaultSelected: true,
            note: 'Keymap 与界面主题',
          },
        ],
        rawMarkdown: '---\nid: blender\nname: Blender\nvendor: Blender Foundation\n---\n# Blender\n',
        filePath: 'rules/presets/Blender.rule.md',
        tier: 'preset',
      },
      installed: true,
      installPath: 'C:\\Users\\User\\AppData\\Roaming\\Blender Foundation\\Blender',
      totalSizeBytes: 4_820_512,
      fileCount: 19,
      installedAt: now - 86400_000 * 45,
      modifiedAt: now - 1800_000,
      archiveCount: 1,
    },
  ];
}

export const api = {
  async getSettings(): Promise<AppSettings> {
    if (isTauriRuntime()) return tauriInvoke<AppSettings>('get_settings');
    try {
      const saved = localStorage.getItem(MOCK_SETTINGS_KEY);
      if (saved) return { ...DEFAULT_SETTINGS, ...JSON.parse(saved) };
    } catch {}
    return DEFAULT_SETTINGS;
  },

  async saveSettings(newSettings: AppSettings): Promise<AppSettings> {
    if (isTauriRuntime()) return tauriInvoke<AppSettings>('save_settings', { newSettings });
    localStorage.setItem(MOCK_SETTINGS_KEY, JSON.stringify(newSettings));
    return newSettings;
  },

  async scanApps(): Promise<AppEntry[]> {
    if (isTauriRuntime()) return tauriInvoke<AppEntry[]>('scan_apps');
    return makeMockApps();
  },

  async inspectAppItems(appId: string): Promise<InspectedItem[]> {
    if (isTauriRuntime()) return tauriInvoke<InspectedItem[]>('inspect_app_items', { appId });
    const app = makeMockApps().find((a) => a.rule.frontmatter.id === appId);
    if (!app) return [];
    return app.rule.items.map((item, i) => ({
      item,
      resolvedPaths: [item.path],
      exists: app.installed,
      sizeBytes: app.installed ? (i + 1) * 1_420_000 : 0,
      fileCount: app.installed && item.type !== 'registry' ? (i + 1) * 12 : 0,
      modifiedAt: app.modifiedAt,
      registryKeyCount: app.installed && item.type === 'registry' ? 14 : 0,
      registryValueCount: app.installed && item.type === 'registry' ? 52 : 0,
    }));
  },

  async addAppFromPath(path: string): Promise<AppRule> {
    if (isTauriRuntime()) return tauriInvoke<AppRule>('add_app_from_path', { path });
    throw new Error('浏览器预览模式不支持本地文件系统写入，请使用 Tauri 桌面端运行。');
  },

  async saveRuleMarkdown(rawMarkdown: string): Promise<AppRule> {
    if (isTauriRuntime()) return tauriInvoke<AppRule>('save_rule_markdown', { rawMarkdown });
    throw new Error('浏览器预览模式不支持写入规则文件，请使用 Tauri 桌面端运行。');
  },

  async deleteCustomRule(appId: string): Promise<void> {
    if (isTauriRuntime()) return tauriInvoke<void>('delete_custom_rule', { appId });
  },

  async listRepoArchives(appId?: string): Promise<ArchiveSummary[]> {
    if (isTauriRuntime()) {
      return tauriInvoke<ArchiveSummary[]>('list_repo_archives', { appId: appId ?? null });
    }
    return [];
  },

  async readArchivePreview(archivePath: string): Promise<ArchivePreview> {
    return tauriInvoke<ArchivePreview>('read_archive_preview', { archivePath });
  },

  async readArchiveEntryText(archivePath: string, entryPath: string): Promise<string> {
    return tauriInvoke<string>('read_archive_entry_text', { archivePath, entryPath });
  },

  async exportAppConfig(
    appId: string,
    selectedItemIds: string[],
    note: string
  ): Promise<OperationResult> {
    return tauriInvoke<OperationResult>('export_app_config', {
      appId,
      selectedItemIds,
      note,
    });
  },

  async importAppConfig(
    appId: string,
    archivePath: string,
    selectedItemIds: string[],
    backupFirst: boolean
  ): Promise<OperationResult> {
    return tauriInvoke<OperationResult>('import_app_config', {
      appId,
      archivePath,
      selectedItemIds,
      backupFirst,
    });
  },

  async diffAppWithArchive(
    appId: string,
    archivePath: string,
    selectedItemIds: string[]
  ): Promise<DiffReport> {
    return tauriInvoke<DiffReport>('diff_app_with_archive', {
      appId,
      archivePath,
      selectedItemIds,
    });
  },

  async aiChat(request: AiChatRequest): Promise<AiChatResponse> {
    return tauriInvoke<AiChatResponse>('ai_chat', { request });
  },

  async testLlmConnection(llmSettings: LlmSettings): Promise<string> {
    return tauriInvoke<string>('test_llm_connection', { llmSettings });
  },
};
