<script lang="ts">
  import type {
    AppEntry,
    ArchiveSummary,
    DiffReport,
    InspectedItem,
  } from '../types';
  import { formatBytes, formatTime, sourceLabel } from '../time';
  import DiffViewer, { type PendingImportState } from './DiffViewer.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    app: AppEntry | null;
    items: InspectedItem[];
    loadingItems: boolean;
    selectedItemIds: string[];
    archives: ArchiveSummary[];
    activeTab: 'items' | 'diff';
    diffArchivePath: string;
    diffReport: DiffReport | null;
    loadingDiff: boolean;
    busyAction: string | null;
    exportNote: string;
    timeFormat: string;
    pendingImport: PendingImportState | null;
    backupBeforeImport: boolean;
    onChangeTab: (tab: 'items' | 'diff') => void;
    onToggleItem: (itemId: string) => void;
    onSelectAllItems: (mode: 'all' | 'default' | 'none') => void;
    onChangeExportNote: (note: string) => void;
    onSelectDiffArchive: (path: string) => void;
    onPickExternalDiffArchive: () => void;
    onRefreshDiff: () => void;
    onToggleBackupBeforeImport: (val: boolean) => void;
    onConfirmPendingImport: () => void;
    onCancelPendingImport: () => void;
    onEditRule: () => void;
    onOpenRepo: () => void;
    onRestore: () => void;
    onImport: () => void;
    onExport: () => void;
  }

  let {
    app,
    items,
    loadingItems,
    selectedItemIds,
    archives,
    activeTab,
    diffArchivePath,
    diffReport,
    loadingDiff,
    busyAction,
    exportNote,
    timeFormat,
    pendingImport,
    backupBeforeImport,
    onChangeTab,
    onToggleItem,
    onSelectAllItems,
    onChangeExportNote,
    onSelectDiffArchive,
    onPickExternalDiffArchive,
    onRefreshDiff,
    onToggleBackupBeforeImport,
    onConfirmPendingImport,
    onCancelPendingImport,
    onEditRule,
    onOpenRepo,
    onRestore,
    onImport,
    onExport,
  }: Props = $props();

  let selectedSet = $derived(new Set(selectedItemIds));
  let selectedTotalBytes = $derived(
    items.filter((i) => selectedSet.has(i.item.id)).reduce((acc, i) => acc + i.sizeBytes, 0)
  );
  let selectedFileCount = $derived(
    items.filter((i) => selectedSet.has(i.item.id)).reduce((acc, i) => acc + i.fileCount, 0)
  );
  let selectedRegCount = $derived(
    items.filter((i) => selectedSet.has(i.item.id) && i.item.type === 'registry').length
  );

  function itemDiffStats(itemId: string) {
    if (!diffReport) return null;
    const matched = diffReport.entries.filter((e) => e.itemId === itemId);
    if (matched.length === 0) return null;
    return {
      added: matched.filter((e) => e.status === 'added').length,
      removed: matched.filter((e) => e.status === 'removed').length,
      modified: matched.filter((e) => e.status === 'modified').length,
    };
  }
</script>

<main class="flex-1 flex flex-col min-w-0 min-h-0 bg-[var(--acm-bg)]">
  {#if !app}
    <div class="flex-1 flex flex-col items-center justify-center text-center p-8 text-[var(--acm-muted)]">
      <div
        class="w-14 h-14 rounded-2xl bg-sky-500/15 text-sky-500 flex items-center justify-center mb-4"
      >
        <Icon name="logo" size={28} />
      </div>
      <div class="text-base font-semibold text-[var(--acm-text)]">选择一个应用以管理配置与迁移</div>
      <div class="text-xs mt-1.5 max-w-md leading-relaxed">
        可在左侧选择预设或自动识别的应用，也可以直接拖入 `.exe`、配置目录或 `AppName.rule.md` 快速加入管理。
      </div>
    </div>
  {:else}
    {@const fm = app.rule.frontmatter}
    <!-- 应用头部摘要 -->
    <div class="px-5 py-3.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] space-y-2">
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h1 class="text-lg font-bold tracking-tight">
              {#if fm.vendor && fm.vendor !== 'Custom' && fm.vendor !== 'Blender Foundation' && fm.vendor !== '自定义'}
                <span class="text-[var(--acm-muted)] font-medium">[{fm.vendor}]</span>
              {/if}
              {fm.name}
            </h1>
            <span
              class="text-[11px] px-2 py-0.5 rounded-full font-medium {app.installed
                ? 'bg-emerald-500/15 text-emerald-600 dark:text-emerald-400'
                : 'bg-slate-500/15 text-[var(--acm-muted)]'}"
            >
              {app.installed ? '已识别' : '未检测到本地配置'}
            </span>
            <span class="text-[11px] px-2 py-0.5 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
              {fm.vendor}
            </span>
            <span class="text-[11px] px-2 py-0.5 rounded bg-indigo-500/10 text-indigo-600 dark:text-indigo-300">
              {fm.category}
            </span>
            <span class="text-[11px] px-2 py-0.5 rounded bg-sky-500/10 text-sky-600 dark:text-sky-400">
              {sourceLabel(fm.source)}
            </span>
          </div>

          {#if app.rule.description}
            <p class="text-xs text-[var(--acm-muted)] mt-1 leading-relaxed line-clamp-2">
              {app.rule.description}
            </p>
          {/if}
        </div>

        <div class="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            class="px-2.5 py-1.5 rounded-lg text-xs border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] flex items-center gap-1.5 cursor-pointer"
            onclick={onOpenRepo}
          >
            <Icon name="archive" size={14} class="text-sky-500" />
            <span>归档 ({archives.length})</span>
          </button>
          <button
            type="button"
            class="px-2.5 py-1.5 rounded-lg text-xs border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] flex items-center gap-1.5 cursor-pointer"
            onclick={onEditRule}
          >
            <Icon name="edit" size={14} class="text-indigo-500" />
            <span>规则 (.rule.md)</span>
          </button>
        </div>
      </div>

      <!-- 视图 Tabs 与 汇总指标 -->
      <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
        <div class="flex items-center gap-1 bg-[var(--acm-surface-2)] p-0.5 rounded-lg text-xs">
          <button
            type="button"
            class="px-3 py-1 rounded-md font-medium transition-colors cursor-pointer {activeTab === 'items'
              ? 'bg-[var(--acm-surface)] text-[var(--acm-text)] shadow-xs'
              : 'text-[var(--acm-muted)] hover:text-[var(--acm-text)]'}"
            onclick={() => onChangeTab('items')}
          >
            配置项目 ({items.length})
          </button>
          <button
            type="button"
            class="px-3 py-1 rounded-md font-medium transition-colors flex items-center gap-1.5 cursor-pointer {activeTab === 'diff'
              ? 'bg-[var(--acm-surface)] text-[var(--acm-text)] shadow-xs'
              : 'text-[var(--acm-muted)] hover:text-[var(--acm-text)]'}"
            onclick={() => onChangeTab('diff')}
          >
            <span>差异对比 (Diff)</span>
            {#if diffReport}
              <span class="font-mono text-[10px] flex items-center gap-1">
                {#if diffReport.addedCount > 0}
                  <span class="text-emerald-500">+{diffReport.addedCount}</span>
                {/if}
                {#if diffReport.removedCount > 0}
                  <span class="text-rose-500">-{diffReport.removedCount}</span>
                {/if}
                {#if diffReport.modifiedCount > 0}
                  <span class="text-amber-500">~{diffReport.modifiedCount}</span>
                {/if}
              </span>
            {/if}
          </button>
        </div>

        <div class="flex items-center gap-3 text-[11px] text-[var(--acm-muted)] font-mono">
          <span>已选 {selectedItemIds.length}/{items.length} 项</span>
          <span>体积 {formatBytes(selectedTotalBytes)}</span>
          <span>{selectedFileCount} 文件{selectedRegCount > 0 ? ` + ${selectedRegCount} 注册表` : ''}</span>
          {#if app.modifiedAt}
            <span>改动：{formatTime(app.modifiedAt, timeFormat)}</span>
          {/if}
        </div>
      </div>
    </div>

    <!-- 中间主体区域 -->
    {#if activeTab === 'items'}
      <div class="flex-1 overflow-y-auto p-4 space-y-2.5">
        <div class="flex items-center justify-between text-xs pb-1">
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="px-2 py-0.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
              onclick={() => onSelectAllItems('all')}
            >
              全选
            </button>
            <button
              type="button"
              class="px-2 py-0.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
              onclick={() => onSelectAllItems('default')}
            >
              推荐默认
            </button>
            <button
              type="button"
              class="px-2 py-0.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
              onclick={() => onSelectAllItems('none')}
            >
              全不选
            </button>
          </div>

          {#if archives.length > 0}
            <button
              type="button"
              class="text-sky-600 dark:text-sky-400 hover:underline flex items-center gap-1 cursor-pointer"
              onclick={() => {
                if (!diffArchivePath && archives[0]) {
                  onSelectDiffArchive(archives[0].archivePath);
                }
                onChangeTab('diff');
              }}
            >
              <Icon name="diff" size={13} />
              <span>与最新归档对比内容 Diff →</span>
            </button>
          {/if}
        </div>

        {#if loadingItems}
          <div class="py-12 text-center text-xs text-[var(--acm-muted)]">正在扫描配置项与注册表...</div>
        {:else}
          {#each items as entry (entry.item.id)}
            {@const checked = selectedSet.has(entry.item.id)}
            {@const stats = itemDiffStats(entry.item.id)}
            <label
              class="block rounded-xl border p-3.5 transition-all cursor-pointer {checked
                ? 'border-sky-500/60 bg-[var(--acm-surface)] shadow-xs'
                : 'border-[var(--acm-border)] bg-[var(--acm-surface)]/65 opacity-80 hover:opacity-100'}"
            >
              <div class="flex items-start gap-3">
                <input
                  type="checkbox"
                  class="mt-1 accent-sky-600 w-4 h-4 shrink-0 cursor-pointer"
                  {checked}
                  onchange={() => onToggleItem(entry.item.id)}
                />
                <div class="flex-1 min-w-0 space-y-1">
                  <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex items-center gap-2 min-w-0">
                      <span
                        class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-mono font-semibold uppercase {entry.item.type === 'registry'
                          ? 'bg-purple-500/15 text-purple-600 dark:text-purple-300'
                          : entry.item.type === 'file'
                            ? 'bg-teal-500/15 text-teal-600 dark:text-teal-300'
                            : 'bg-sky-500/15 text-sky-600 dark:text-sky-300'}"
                      >
                        <Icon
                          name={entry.item.type === 'registry'
                            ? 'key'
                            : entry.item.type === 'file'
                              ? 'file'
                              : 'folder'}
                          size={11}
                        />
                        {entry.item.type === 'registry' ? 'REG' : entry.item.type === 'file' ? 'FILE' : 'DIR'}
                      </span>
                      <span class="font-semibold text-sm truncate">{entry.item.name}</span>

                      {#if stats && (stats.added || stats.removed || stats.modified)}
                        <span class="inline-flex items-center gap-1 text-[10px] font-mono">
                          {#if stats.added > 0}
                            <span class="px-1 rounded bg-emerald-500/15 text-emerald-600 dark:text-emerald-400">
                              +{stats.added}
                            </span>
                          {/if}
                          {#if stats.removed > 0}
                            <span class="px-1 rounded bg-rose-500/15 text-rose-600 dark:text-rose-400">
                              -{stats.removed}
                            </span>
                          {/if}
                          {#if stats.modified > 0}
                            <span class="px-1 rounded bg-amber-500/15 text-amber-600 dark:text-amber-400">
                              ~{stats.modified}
                            </span>
                          {/if}
                        </span>
                      {/if}
                    </div>

                    <div class="flex items-center gap-3 text-[11px] font-mono text-[var(--acm-muted)] shrink-0">
                      {#if entry.exists}
                        {#if entry.item.type === 'registry'}
                          <span class="text-emerald-600 dark:text-emerald-400">
                            {entry.registryKeyCount} 键 / {entry.registryValueCount} 值
                          </span>
                        {:else}
                          <span>{formatBytes(entry.sizeBytes)}</span>
                          <span>{entry.fileCount} 文件</span>
                          <span>{formatTime(entry.modifiedAt, timeFormat)}</span>
                        {/if}
                      {:else}
                        <span class="text-rose-500/80">本地未找到</span>
                      {/if}
                    </div>
                  </div>

                  <div class="font-mono text-[11px] text-[var(--acm-muted)] break-all">
                    {entry.item.path}
                  </div>

                  {#if entry.resolvedPaths.length > 0 && entry.resolvedPaths[0] !== entry.item.path}
                    <div class="text-[10px] font-mono text-sky-600/80 dark:text-sky-400/80 break-all">
                      实际匹配 ({entry.resolvedPaths.length})：{entry.resolvedPaths.join('  |  ')}
                    </div>
                  {/if}

                  {#if entry.item.note}
                    <div class="text-[11px] text-[var(--acm-muted)]">{entry.item.note}</div>
                  {/if}
                </div>
              </div>
            </label>
          {/each}
        {/if}
      </div>
    {:else}
      <DiffViewer
        report={diffReport}
        {archives}
        selectedArchivePath={diffArchivePath}
        loading={loadingDiff}
        {timeFormat}
        {pendingImport}
        {backupBeforeImport}
        confirmingImport={busyAction === 'import' || busyAction === 'restore'}
        selectedItemCount={selectedItemIds.length}
        onSelectArchive={onSelectDiffArchive}
        onPickExternalArchive={onPickExternalDiffArchive}
        onRefreshDiff={onRefreshDiff}
        onToggleBackupBeforeImport={onToggleBackupBeforeImport}
        onConfirmImport={onConfirmPendingImport}
        onCancelPendingImport={onCancelPendingImport}
      />
    {/if}

    <!-- 底部核心操作栏：恢复、迁入、迁出 -->
    <footer
      class="px-5 py-3 border-t border-[var(--acm-border)] bg-[var(--acm-surface)] flex flex-wrap items-center justify-between gap-3 shrink-0"
    >
      <div class="flex items-center gap-2 flex-1 min-w-48 max-w-sm">
        <span class="text-xs text-[var(--acm-muted)] shrink-0">「备注」</span>
        <input
          type="text"
          value={exportNote}
          oninput={(e) => onChangeExportNote((e.currentTarget as HTMLInputElement).value)}
          placeholder="可选，如：重装前 / 稳定版"
          class="flex-1 px-2.5 py-1.5 text-xs rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-sky-500"
        />
      </div>

      <div class="flex items-center gap-2 flex-wrap">
        <button
          type="button"
          class="px-3.5 py-2 rounded-lg text-xs font-medium border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
          onclick={onRestore}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="对比并从 /repo/ 归档恢复已选项目"
        >
          <Icon name="rotate" size={14} class="text-amber-500" />
          <span>{busyAction === 'restore' ? '恢复中...' : '恢复'}</span>
        </button>

        <button
          type="button"
          class="px-3.5 py-2 rounded-lg text-xs font-medium border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
          onclick={onImport}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="选择 ZIP 归档，先对比差异再确认迁入"
        >
          <Icon name="download" size={14} class="text-indigo-500" />
          <span>{busyAction === 'import' ? '迁入中...' : '迁入'}</span>
        </button>

        <button
          type="button"
          class="px-4 py-2 rounded-lg text-xs font-medium bg-sky-600 hover:bg-sky-500 text-white flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
          onclick={onExport}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="将已选配置文件与注册表打包为 UTF-8 ZIP 迁出至 /repo/"
        >
          <Icon name="upload" size={14} />
          <span>{busyAction === 'export' ? '迁出打包中...' : '迁出'}</span>
        </button>
      </div>
    </footer>
  {/if}
</main>
