<script lang="ts">
  import { onMount } from 'svelte';
  import type {
    AppEntry,
    AppSettings,
    ArchiveSummary,
    DiffReport,
    InspectedItem,
  } from './lib/types';
  import { api, isTauriRuntime, openPathDialog } from './lib/api';
  import TopBar from './lib/components/TopBar.svelte';
  import AppSidebar from './lib/components/AppSidebar.svelte';
  import AppDetail from './lib/components/AppDetail.svelte';
  import type { PendingImportState } from './lib/components/DiffViewer.svelte';
  import AiAssistantPanel from './lib/components/AiAssistantPanel.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import RuleEditorModal from './lib/components/RuleEditorModal.svelte';
  import RepoModal from './lib/components/RepoModal.svelte';
  import InfoModal from './lib/components/InfoModal.svelte';

  const NEW_RULE_TEMPLATE = `---
id: my-app
name: MyApp
vendor: Custom
category: 实用工具
source: manual
tags: [自定义]
platforms: [windows]
detect:
  paths:
    - "%APPDATA%\\\\MyApp"
  registry: []
  executables: []
---

# MyApp

## 说明
在此描述该应用的配置文件用途与迁移注意事项。

## AI 提示词
当迁移该应用配置时，提示用户注意检查版本兼容性和路径映射。

## 规则
\`\`\`yaml
version: 1
items:
  - id: main-config
    name: 主配置目录
    type: directory
    path: "%APPDATA%\\\\MyApp"
    exclude:
      - "**/Cache/**"
      - "**/*.log"
    defaultSelected: true
    note: 核心配置文件
\`\`\`
`;

  let settings = $state<AppSettings>({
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
  });

  let apps = $state<AppEntry[]>([]);
  let selectedAppId = $state<string | null>(null);
  let inspectedItems = $state<InspectedItem[]>([]);
  let selectedItemIds = $state<string[]>([]);
  let appArchives = $state<ArchiveSummary[]>([]);
  let allArchives = $state<ArchiveSummary[]>([]);

  let sidebarOpen = $state(true);
  let aiOpen = $state(false);
  let scanning = $state(false);
  let loadingItems = $state(false);
  let activeTab = $state<'items' | 'diff'>('items');
  let diffArchivePath = $state('');
  let diffReport = $state<DiffReport | null>(null);
  let loadingDiff = $state(false);
  let busyAction = $state<string | null>(null);
  let exportNote = $state('');
  let isDraggingFile = $state(false);

  // Compare-first import/restore flow state
  let pendingImport = $state<PendingImportState | null>(null);
  let backupBeforeImport = $state(true);

  // Modals
  let showSettings = $state(false);
  let infoModalMode = $state<'about' | 'community' | null>(null);
  let ruleEditorState = $state<{ title: string; markdown: string; filePath?: string } | null>(null);
  let repoModalState = $state<{ title: string; archives: ArchiveSummary[] } | null>(null);

  // Toast
  let toast = $state<{ text: string; kind: 'ok' | 'err' | 'info' } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  let selectedApp = $derived(
    apps.find((a) => a.rule.frontmatter.id === selectedAppId) ?? null
  );

  function basename(p: string): string {
    const normalized = p.replace(/\\/g, '/');
    return normalized.slice(normalized.lastIndexOf('/') + 1) || p;
  }

  function showToast(text: string, kind: 'ok' | 'err' | 'info' = 'info') {
    toast = { text, kind };
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
    }, 4500);
  }

  function applyTheme(theme: 'light' | 'dark') {
    document.documentElement.classList.toggle('dark', theme === 'dark');
  }

  async function refreshAll(keepSelection = true) {
    scanning = true;
    try {
      const [scanned, archives] = await Promise.all([api.scanApps(), api.listRepoArchives()]);
      apps = scanned;
      allArchives = archives;
      if (!keepSelection || !selectedAppId || !apps.some((a) => a.rule.frontmatter.id === selectedAppId)) {
        selectedAppId = apps[0]?.rule.frontmatter.id ?? null;
      }
      if (selectedAppId) {
        await loadAppDetails(selectedAppId);
      }
    } catch (e) {
      showToast(`扫描失败：${String(e)}`, 'err');
    } finally {
      scanning = false;
    }
  }

  async function loadAppDetails(appId: string) {
    loadingItems = true;
    diffReport = null;
    diffArchivePath = '';
    pendingImport = null;
    try {
      const [items, archives] = await Promise.all([
        api.inspectAppItems(appId),
        api.listRepoArchives(appId),
      ]);
      inspectedItems = items;
      appArchives = archives;
      selectedItemIds = items.filter((i) => i.item.defaultSelected).map((i) => i.item.id);
      if (selectedItemIds.length === 0) {
        selectedItemIds = items.map((i) => i.item.id);
      }
      if (archives.length > 0) {
        diffArchivePath = archives[0].archivePath;
        void runDiff(appId, archives[0].archivePath, selectedItemIds);
      }
    } catch (e) {
      showToast(`加载配置项失败：${String(e)}`, 'err');
    } finally {
      loadingItems = false;
    }
  }

  async function runDiff(appId: string, archivePath: string, itemIds: string[]) {
    if (!archivePath) {
      diffReport = null;
      return;
    }
    loadingDiff = true;
    try {
      diffReport = await api.diffAppWithArchive(appId, archivePath, itemIds);
    } catch (e) {
      showToast(`对比失败：${String(e)}`, 'err');
      diffReport = null;
    } finally {
      loadingDiff = false;
    }
  }

  async function handleSelectApp(appId: string) {
    selectedAppId = appId;
    activeTab = 'items';
    await loadAppDetails(appId);
  }

  async function handleToggleTheme() {
    const nextTheme = settings.theme === 'dark' ? 'light' : 'dark';
    settings = { ...settings, theme: nextTheme };
    applyTheme(nextTheme);
    try {
      await api.saveSettings(settings);
    } catch {}
  }

  async function handleSaveSettings(updated: AppSettings) {
    settings = await api.saveSettings(updated);
    exportNote = settings.defaultExportNote;
    backupBeforeImport = settings.autoBackupBeforeImport;
    applyTheme(settings.theme);
    showToast('设置已保存', 'ok');
    await refreshAll(true);
  }

  async function handleDropPaths(paths: string[]) {
    for (const p of paths) {
      try {
        const added = await api.addAppFromPath(p);
        showToast(`已添加：${added.frontmatter.name}`, 'ok');
        await refreshAll(true);
        await handleSelectApp(added.frontmatter.id);
      } catch (e) {
        showToast(`添加失败：${String(e)}`, 'err');
      }
    }
  }

  async function handleAddManualFile() {
    const picked = await openPathDialog({
      title: '选择应用 (.exe) 或规则 (.rule.md)',
      filters: [{ name: '应用与规则', extensions: ['exe', 'md', 'lnk'] }],
    });
    if (picked) await handleDropPaths([picked]);
  }

  async function handleAddManualDir() {
    const picked = await openPathDialog({
      directory: true,
      title: '选择配置目录',
    });
    if (picked) await handleDropPaths([picked]);
  }

  async function handleSaveRule(markdown: string) {
    const saved = await api.saveRuleMarkdown(markdown);
    showToast(`规则已保存：${saved.frontmatter.name}`, 'ok');
    await refreshAll(true);
    await handleSelectApp(saved.frontmatter.id);
  }

  async function handleDeleteRule(app: AppEntry) {
    if (!confirm(`确定删除自定义规则「${app.rule.frontmatter.name}」？`)) return;
    try {
      await api.deleteCustomRule(app.rule.frontmatter.id);
      showToast('已删除规则', 'ok');
      await refreshAll(false);
    } catch (e) {
      showToast(`删除失败：${String(e)}`, 'err');
    }
  }

  async function handleExport(targetApp?: AppEntry) {
    const app = targetApp ?? selectedApp;
    if (!app) return;
    const ids = targetApp
      ? targetApp.rule.items.filter((i) => i.defaultSelected).map((i) => i.id)
      : selectedItemIds;
    busyAction = 'export';
    try {
      const res = await api.exportAppConfig(app.rule.frontmatter.id, ids, exportNote);
      showToast(res.message, 'ok');
      await refreshAll(true);
    } catch (e) {
      showToast(`迁出失败：${String(e)}`, 'err');
    } finally {
      busyAction = null;
    }
  }

  /**
   * 每次迁入 / 恢复均先进入对比视图显示差异，用户核对后再点击「确认迁入 / 确认恢复」。
   */
  async function stageCompareBeforeImport(
    appId: string,
    archivePath: string,
    mode: 'import' | 'restore',
    archiveName?: string
  ) {
    backupBeforeImport = settings.autoBackupBeforeImport;
    diffArchivePath = archivePath;
    pendingImport = {
      archivePath,
      archiveName: archiveName || basename(archivePath),
      mode,
    };
    activeTab = 'diff';
    await runDiff(appId, archivePath, selectedItemIds);
  }

  async function handleRestore() {
    if (!selectedApp) return;
    if (appArchives.length === 0) {
      showToast('当前应用在 /repo/ 中暂无归档，可先迁出或点击「迁入」选择外部 ZIP。', 'info');
      return;
    }
    const targetPath = diffArchivePath || appArchives[0].archivePath;
    const archName = appArchives.find((a) => a.archivePath === targetPath)?.archiveName;
    await stageCompareBeforeImport(selectedApp.rule.frontmatter.id, targetPath, 'restore', archName);
  }

  async function handleImport() {
    if (!selectedApp) return;
    const picked = await openPathDialog({
      title: '选择要迁入的 UTF-8 ZIP 归档（将先展示差异对比）',
      filters: [{ name: 'ACM 归档 (ZIP)', extensions: ['zip'] }],
    });
    if (!picked) return;
    await stageCompareBeforeImport(selectedApp.rule.frontmatter.id, picked, 'import');
  }

  async function handleConfirmPendingImport() {
    if (!selectedApp || !pendingImport) return;
    const current = pendingImport;
    busyAction = current.mode;
    try {
      const res = await api.importAppConfig(
        selectedApp.rule.frontmatter.id,
        current.archivePath,
        selectedItemIds,
        backupBeforeImport
      );
      pendingImport = null;
      showToast(res.message, 'ok');
      await refreshAll(true);
    } catch (e) {
      showToast(`操作失败：${String(e)}`, 'err');
    } finally {
      busyAction = null;
    }
  }

  async function handlePickExternalDiffArchive() {
    if (!selectedApp) return;
    const picked = await openPathDialog({
      title: '选择外部 ZIP 归档用于对比',
      filters: [{ name: 'ACM 归档 (ZIP)', extensions: ['zip'] }],
    });
    if (picked) {
      diffArchivePath = picked;
      pendingImport = null;
      activeTab = 'diff';
      await runDiff(selectedApp.rule.frontmatter.id, picked, selectedItemIds);
    }
  }

  onMount(() => {
    let unlistenDrag: (() => void) | null = null;

    (async () => {
      settings = await api.getSettings();
      exportNote = settings.defaultExportNote || '';
      backupBeforeImport = settings.autoBackupBeforeImport;
      applyTheme(settings.theme);
      await refreshAll(false);

      if (isTauriRuntime()) {
        try {
          const { getCurrentWebview } = await import('@tauri-apps/api/webview');
          unlistenDrag = await getCurrentWebview().onDragDropEvent((event) => {
            if (event.payload.type === 'enter' || event.payload.type === 'over') {
              isDraggingFile = true;
            } else if (event.payload.type === 'leave') {
              isDraggingFile = false;
            } else if (event.payload.type === 'drop') {
              isDraggingFile = false;
              if (event.payload.paths?.length) {
                void handleDropPaths(event.payload.paths);
              }
            }
          });
        } catch (e) {
          console.warn('DragDrop listener setup skipped:', e);
        }
      }
    })();

    return () => {
      if (unlistenDrag) unlistenDrag();
    };
  });
</script>

<div class="h-screen w-screen flex flex-col overflow-hidden bg-[var(--acm-bg)] text-[var(--acm-text)]">
  <TopBar
    theme={settings.theme}
    {sidebarOpen}
    {aiOpen}
    {scanning}
    onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
    onToggleAi={() => (aiOpen = !aiOpen)}
    onToggleTheme={handleToggleTheme}
    onOpenSettings={() => (showSettings = true)}
    onOpenCommunity={() => (infoModalMode = 'community')}
    onOpenAbout={() => (infoModalMode = 'about')}
    onRefresh={() => refreshAll(true)}
    onOpenRepoAll={() => {
      repoModalState = { title: '/repo/ 全部备份归档', archives: allArchives };
    }}
  />

  <div class="flex-1 flex min-h-0 overflow-hidden">
    {#if sidebarOpen}
      <AppSidebar
        {apps}
        {selectedAppId}
        timeFormat={settings.timeFormat}
        {isDraggingFile}
        onSelect={handleSelectApp}
        onAddManualFile={handleAddManualFile}
        onAddManualDir={handleAddManualDir}
        onCreateRuleModal={() => {
          ruleEditorState = { title: '新建应用规则 (AppName.rule.md)', markdown: NEW_RULE_TEMPLATE };
        }}
        onViewRepo={async (app) => {
          const list = await api.listRepoArchives(app.rule.frontmatter.id);
          repoModalState = {
            title: `${app.rule.frontmatter.name} — /repo/ 归档`,
            archives: list,
          };
        }}
        onQuickDiff={async (app) => {
          await handleSelectApp(app.rule.frontmatter.id);
          if (appArchives.length > 0) {
            diffArchivePath = appArchives[0].archivePath;
            activeTab = 'diff';
            await runDiff(app.rule.frontmatter.id, appArchives[0].archivePath, selectedItemIds);
          } else {
            activeTab = 'diff';
            showToast('该应用暂无 /repo/ 归档，可点击“选择外部 ZIP”进行对比', 'info');
          }
        }}
        onEditRule={(app) => {
          ruleEditorState = {
            title: `编辑规则：${app.rule.frontmatter.name}.rule.md`,
            markdown: app.rule.rawMarkdown,
            filePath: app.rule.filePath,
          };
        }}
        onQuickExport={(app) => handleExport(app)}
        onDeleteRule={handleDeleteRule}
        onDropPaths={handleDropPaths}
      />
    {/if}

    <AppDetail
      app={selectedApp}
      items={inspectedItems}
      {loadingItems}
      {selectedItemIds}
      archives={appArchives}
      {activeTab}
      {diffArchivePath}
      {diffReport}
      {loadingDiff}
      {busyAction}
      {exportNote}
      timeFormat={settings.timeFormat}
      {pendingImport}
      {backupBeforeImport}
      onChangeTab={(t) => (activeTab = t)}
      onToggleItem={(id) => {
        if (selectedItemIds.includes(id)) {
          selectedItemIds = selectedItemIds.filter((x) => x !== id);
        } else {
          selectedItemIds = [...selectedItemIds, id];
        }
      }}
      onSelectAllItems={(mode) => {
        if (mode === 'all') selectedItemIds = inspectedItems.map((i) => i.item.id);
        else if (mode === 'none') selectedItemIds = [];
        else selectedItemIds = inspectedItems.filter((i) => i.item.defaultSelected).map((i) => i.item.id);
      }}
      onChangeExportNote={(v) => (exportNote = v)}
      onSelectDiffArchive={(p) => {
        diffArchivePath = p;
        pendingImport = null;
        if (selectedApp) void runDiff(selectedApp.rule.frontmatter.id, p, selectedItemIds);
      }}
      onPickExternalDiffArchive={handlePickExternalDiffArchive}
      onRefreshDiff={() => {
        if (selectedApp && diffArchivePath) {
          void runDiff(selectedApp.rule.frontmatter.id, diffArchivePath, selectedItemIds);
        }
      }}
      onToggleBackupBeforeImport={(val) => (backupBeforeImport = val)}
      onConfirmPendingImport={handleConfirmPendingImport}
      onCancelPendingImport={() => (pendingImport = null)}
      onEditRule={() => {
        if (!selectedApp) return;
        ruleEditorState = {
          title: `编辑规则：${selectedApp.rule.frontmatter.name}.rule.md`,
          markdown: selectedApp.rule.rawMarkdown,
          filePath: selectedApp.rule.filePath,
        };
      }}
      onOpenRepo={() => {
        if (!selectedApp) return;
        repoModalState = {
          title: `${selectedApp.rule.frontmatter.name} — /repo/ 归档`,
          archives: appArchives,
        };
      }}
      onRestore={handleRestore}
      onImport={handleImport}
      onExport={() => handleExport()}
    />

    {#if aiOpen}
      <AiAssistantPanel
        llm={settings.llm}
        {selectedApp}
        {inspectedItems}
        {diffReport}
        onClose={() => (aiOpen = false)}
        onOpenSettings={() => (showSettings = true)}
        onApplyRuleMarkdown={handleSaveRule}
      />
    {/if}
  </div>

  {#if showSettings}
    <SettingsModal
      {settings}
      onClose={() => (showSettings = false)}
      onSave={handleSaveSettings}
    />
  {/if}

  {#if ruleEditorState}
    <RuleEditorModal
      title={ruleEditorState.title}
      initialMarkdown={ruleEditorState.markdown}
      filePath={ruleEditorState.filePath}
      onClose={() => (ruleEditorState = null)}
      onSave={handleSaveRule}
    />
  {/if}

  {#if repoModalState}
    <RepoModal
      title={repoModalState.title}
      archives={repoModalState.archives}
      timeFormat={settings.timeFormat}
      onClose={() => (repoModalState = null)}
      onCompareArchive={async (arch) => {
        if (selectedAppId !== arch.appId) {
          await handleSelectApp(arch.appId);
        }
        diffArchivePath = arch.archivePath;
        pendingImport = null;
        activeTab = 'diff';
        await runDiff(arch.appId, arch.archivePath, selectedItemIds);
      }}
      onImportArchive={async (arch) => {
        if (selectedAppId !== arch.appId) {
          await handleSelectApp(arch.appId);
        }
        await stageCompareBeforeImport(arch.appId, arch.archivePath, 'import', arch.archiveName);
      }}
    />
  {/if}

  {#if infoModalMode}
    <InfoModal mode={infoModalMode} onClose={() => (infoModalMode = null)} />
  {/if}

  {#if toast}
    <div
      class="fixed bottom-14 left-1/2 -translate-x-1/2 z-50 px-3.5 py-2 rounded-md shadow-lg border text-xs font-medium {toast.kind === 'ok'
        ? 'bg-[var(--acm-surface)] border-emerald-500/50 text-emerald-700 dark:text-emerald-400'
        : toast.kind === 'err'
          ? 'bg-[var(--acm-surface)] border-rose-500/50 text-rose-700 dark:text-rose-400'
          : 'bg-[var(--acm-surface)] border-[var(--acm-border-strong)] text-[var(--acm-text)]'}"
    >
      {toast.text}
    </div>
  {/if}
</div>
