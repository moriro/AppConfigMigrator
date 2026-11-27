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
    <div class="flex-1 flex flex-col items-center justify-center text-center p-8 text-[var(--acm-muted)] text-xs">
      <div class="text-sm font-medium text-[var(--acm-text)]">选择左侧应用开始管理</div>
      <div class="mt-1">支持自动识别、手动添加，或将 `.exe` / 配置目录 / `.rule.md` 直接拖入窗口。</div>
    </div>
  {:else}
    {@const fm = app.rule.frontmatter}
    <!-- 应用头部信息栏 -->
    <div class="px-4 pt-3 pb-0 border-b border-[var(--acm-border)] bg-[var(--acm-surface)]">
      <div class="flex flex-wrap items-start justify-between gap-2 pb-2.5">
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h1 class="text-base font-semibold tracking-tight">
              {#if fm.vendor && fm.vendor !== 'Custom' && fm.vendor !== 'Blender Foundation' && fm.vendor !== '自定义'}
                <span class="text-[var(--acm-muted)] font-normal">[{fm.vendor}]</span>
              {/if}
              {fm.name}
            </h1>
            <span class="text-[11px] px-1.5 py-0.2 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
              {fm.vendor}
            </span>
            <span class="text-[11px] px-1.5 py-0.2 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
              {fm.category}
            </span>
            <span class="text-[11px] px-1.5 py-0.2 rounded border border-[var(--acm-border)] text-[var(--acm-muted)]">
              {sourceLabel(fm.source)}
            </span>
            <span
              class="text-[11px] {app.installed
                ? 'text-emerald-600 dark:text-emerald-400'
                : 'text-[var(--acm-muted)]'}"
            >
              · {app.installed ? '已识别' : '未检测到本地配置'}
            </span>
          </div>

          {#if app.rule.description}
            <p class="text-xs text-[var(--acm-muted)] mt-1 leading-normal line-clamp-2">
              {app.rule.description}
            </p>
          {/if}
        </div>

        <div class="flex items-center gap-1.5 shrink-0 text-xs">
          <button
            type="button"
            class="h-7 px-2.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-hover)] flex items-center gap-1.5 cursor-pointer tabular-nums"
            onclick={onOpenRepo}
          >
            <Icon name="archive" size={13} class="text-[var(--acm-muted)]" />
            <span>归档 ({archives.length})</span>
          </button>
          <button
            type="button"
            class="h-7 px-2.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-hover)] flex items-center gap-1.5 cursor-pointer"
            onclick={onEditRule}
          >
            <Icon name="edit" size={13} class="text-[var(--acm-muted)]" />
            <span>规则</span>
          </button>
        </div>
      </div>

      <!-- Tab 条与统计 -->
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-4 text-xs">
          <button
            type="button"
            class="pb-2 border-b-2 transition-colors cursor-pointer {activeTab === 'items'
              ? 'border-[var(--acm-accent)] text-[var(--acm-text)] font-medium'
              : 'border-transparent text-[var(--acm-muted)] hover:text-[var(--acm-text)]'}"
            onclick={() => onChangeTab('items')}
          >
            配置项目 ({items.length})
          </button>
          <button
            type="button"
            class="pb-2 border-b-2 transition-colors flex items-center gap-1.5 cursor-pointer {activeTab === 'diff'
              ? 'border-[var(--acm-accent)] text-[var(--acm-text)] font-medium'
              : 'border-transparent text-[var(--acm-muted)] hover:text-[var(--acm-text)]'}"
            onclick={() => onChangeTab('diff')}
          >
            <span>比较 (Diff)</span>
            {#if diffReport}
              <span class="font-mono text-[10px] flex items-center gap-1 tabular-nums">
                {#if diffReport.addedCount > 0}
                  <span class="text-emerald-600 dark:text-emerald-400">+{diffReport.addedCount}</span>
                {/if}
                {#if diffReport.removedCount > 0}
                  <span class="text-rose-600 dark:text-rose-400">-{diffReport.removedCount}</span>
                {/if}
                {#if diffReport.modifiedCount > 0}
                  <span class="text-amber-600 dark:text-amber-400">~{diffReport.modifiedCount}</span>
                {/if}
              </span>
            {/if}
          </button>
        </div>

        <div class="flex items-center gap-3 pb-2 text-[11px] text-[var(--acm-muted)] font-mono tabular-nums">
          <span>已选 {selectedItemIds.length}/{items.length}</span>
          <span>{formatBytes(selectedTotalBytes)}</span>
          <span>{selectedFileCount} 文件{selectedRegCount > 0 ? ` / ${selectedRegCount} 注册表` : ''}</span>
          {#if app.modifiedAt}
            <span>{formatTime(app.modifiedAt, timeFormat)}</span>
          {/if}
        </div>
      </div>
    </div>

    <!-- 主体区 -->
    {#if activeTab === 'items'}
      <div class="flex-1 flex flex-col min-h-0">
        <!-- 列表操作条 -->
        <div class="px-4 py-1.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface-2)]/60 flex items-center justify-between text-[11px]">
          <div class="flex items-center gap-2 text-[var(--acm-muted)]">
            <button
              type="button"
              class="hover:text-[var(--acm-text)] cursor-pointer"
              onclick={() => onSelectAllItems('all')}
            >
              全选
            </button>
            <span>/</span>
            <button
              type="button"
              class="hover:text-[var(--acm-text)] cursor-pointer"
              onclick={() => onSelectAllItems('default')}
            >
              默认推荐
            </button>
            <span>/</span>
            <button
              type="button"
              class="hover:text-[var(--acm-text)] cursor-pointer"
              onclick={() => onSelectAllItems('none')}
            >
              清空
            </button>
          </div>

          {#if archives.length > 0}
            <button
              type="button"
              class="text-[var(--acm-accent)] hover:underline cursor-pointer"
              onclick={() => {
                if (!diffArchivePath && archives[0]) {
                  onSelectDiffArchive(archives[0].archivePath);
                }
                onChangeTab('diff');
              }}
            >
              查看与最新归档的差异
            </button>
          {/if}
        </div>

        <!-- 紧凑表格风配置项列表 -->
        <div class="flex-1 overflow-y-auto bg-[var(--acm-surface)] divide-y divide-[var(--acm-border)]/70">
          {#if loadingItems}
            <div class="py-10 text-center text-xs text-[var(--acm-muted)]">正在扫描配置项...</div>
          {:else}
            {#each items as entry (entry.item.id)}
              {@const checked = selectedSet.has(entry.item.id)}
              {@const stats = itemDiffStats(entry.item.id)}
              <label
                class="flex items-start gap-3 px-4 py-2.5 transition-colors cursor-pointer {checked
                  ? 'bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)]/50'
                  : 'bg-[var(--acm-surface)]/50 opacity-65 hover:opacity-100 hover:bg-[var(--acm-hover)]/40'}"
              >
                <input
                  type="checkbox"
                  class="mt-0.5 accent-[var(--acm-accent)] w-3.5 h-3.5 shrink-0 cursor-pointer"
                  {checked}
                  onchange={() => onToggleItem(entry.item.id)}
                />

                <div class="flex-1 min-w-0">
                  <div class="flex items-center justify-between gap-3">
                    <div class="flex items-center gap-2 min-w-0">
                      <span
                        class="text-[10px] font-mono px-1.5 py-0.2 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] text-[var(--acm-muted)] shrink-0"
                      >
                        {entry.item.type === 'registry' ? 'REG' : entry.item.type === 'file' ? 'FILE' : 'DIR'}
                      </span>
                      <span class="font-medium text-[13px] truncate">{entry.item.name}</span>

                      {#if stats && (stats.added || stats.removed || stats.modified)}
                        <span class="inline-flex items-center gap-1 text-[10px] font-mono tabular-nums">
                          {#if stats.added > 0}
                            <span class="px-1 rounded bg-emerald-500/15 text-emerald-700 dark:text-emerald-400">
                              +{stats.added}
                            </span>
                          {/if}
                          {#if stats.removed > 0}
                            <span class="px-1 rounded bg-rose-500/15 text-rose-700 dark:text-rose-400">
                              -{stats.removed}
                            </span>
                          {/if}
                          {#if stats.modified > 0}
                            <span class="px-1 rounded bg-amber-500/15 text-amber-700 dark:text-amber-400">
                              ~{stats.modified}
                            </span>
                          {/if}
                        </span>
                      {/if}
                    </div>

                    <div class="flex items-center gap-3 text-[11px] font-mono tabular-nums text-[var(--acm-muted)] shrink-0">
                      {#if entry.exists}
                        {#if entry.item.type === 'registry'}
                          <span>{entry.registryKeyCount} 键 / {entry.registryValueCount} 值</span>
                        {:else}
                          <span>{formatBytes(entry.sizeBytes)}</span>
                          <span>{entry.fileCount} 项</span>
                          <span>{formatTime(entry.modifiedAt, timeFormat)}</span>
                        {/if}
                      {:else}
                        <span>未找到</span>
                      {/if}
                    </div>
                  </div>

                  <div class="font-mono text-[11px] text-[var(--acm-muted)] mt-0.5 break-all">
                    {entry.item.path}
                  </div>

                  {#if entry.resolvedPaths.length > 0 && entry.resolvedPaths[0] !== entry.item.path}
                    <div class="text-[10px] font-mono text-[var(--acm-muted)]/80 mt-0.5 break-all">
                      匹配：{entry.resolvedPaths.join('  |  ')}
                    </div>
                  {/if}

                  {#if entry.item.note}
                    <div class="text-[11px] text-[var(--acm-muted)] mt-0.5">{entry.item.note}</div>
                  {/if}
                </div>
              </label>
            {/each}
          {/if}
        </div>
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

    <!-- 底部操作栏：恢复、迁入、迁出 -->
    <footer
      class="px-4 py-2.5 border-t border-[var(--acm-border)] bg-[var(--acm-surface)] flex flex-wrap items-center justify-between gap-3 shrink-0"
    >
      <div class="flex items-center gap-2 flex-1 min-w-44 max-w-xs">
        <span class="text-xs text-[var(--acm-muted)] shrink-0">备注</span>
        <input
          type="text"
          value={exportNote}
          oninput={(e) => onChangeExportNote((e.currentTarget as HTMLInputElement).value)}
          placeholder="可选，写入「备注」"
          class="flex-1 h-7 px-2 text-xs rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-[var(--acm-accent)]"
        />
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="h-8 px-3.5 rounded text-xs font-medium border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)] flex items-center gap-1.5 cursor-pointer disabled:opacity-45"
          onclick={onRestore}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="对比并从 /repo/ 归档恢复已选项目"
        >
          <Icon name="rotate" size={13} class="text-[var(--acm-muted)]" />
          <span>{busyAction === 'restore' ? '恢复中...' : '恢复'}</span>
        </button>

        <button
          type="button"
          class="h-8 px-3.5 rounded text-xs font-medium border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)] flex items-center gap-1.5 cursor-pointer disabled:opacity-45"
          onclick={onImport}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="选择 ZIP 归档，先对比差异再确认迁入"
        >
          <Icon name="download" size={13} class="text-[var(--acm-muted)]" />
          <span>{busyAction === 'import' ? '迁入中...' : '迁入'}</span>
        </button>

        <button
          type="button"
          class="h-8 px-4 rounded text-xs font-medium bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white flex items-center gap-1.5 cursor-pointer disabled:opacity-45"
          onclick={onExport}
          disabled={Boolean(busyAction) || selectedItemIds.length === 0}
          title="将已选配置与注册表打包为 UTF-8 ZIP 迁出至 /repo/"
        >
          <Icon name="upload" size={13} />
          <span>{busyAction === 'export' ? '迁出中...' : '迁出'}</span>
        </button>
      </div>
    </footer>
  {/if}
</main>
