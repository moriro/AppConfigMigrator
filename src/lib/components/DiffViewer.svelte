<script lang="ts">
  import type { ArchiveSummary, DiffEntry, DiffReport } from '../types';
  import { formatBytes, formatTime } from '../time';
  import Icon from './Icon.svelte';

  export interface PendingImportState {
    archivePath: string;
    archiveName: string;
    mode: 'import' | 'restore';
  }

  interface Props {
    report: DiffReport | null;
    archives: ArchiveSummary[];
    selectedArchivePath: string;
    loading: boolean;
    timeFormat: string;
    pendingImport: PendingImportState | null;
    backupBeforeImport: boolean;
    confirmingImport: boolean;
    selectedItemCount: number;
    onSelectArchive: (archivePath: string) => void;
    onPickExternalArchive: () => void;
    onRefreshDiff: () => void;
    onToggleBackupBeforeImport: (val: boolean) => void;
    onConfirmImport: () => void;
    onCancelPendingImport: () => void;
  }

  let {
    report,
    archives,
    selectedArchivePath,
    loading,
    timeFormat,
    pendingImport,
    backupBeforeImport,
    confirmingImport,
    selectedItemCount,
    onSelectArchive,
    onPickExternalArchive,
    onRefreshDiff,
    onToggleBackupBeforeImport,
    onConfirmImport,
    onCancelPendingImport,
  }: Props = $props();

  let statusFilter = $state<'changed' | 'all' | 'added' | 'removed' | 'modified'>('changed');
  let selectedEntryIndex = $state(0);

  let visibleEntries = $derived.by(() => {
    if (!report) return [] as DiffEntry[];
    return report.entries.filter((e) => {
      if (statusFilter === 'all') return true;
      if (statusFilter === 'changed') return e.status !== 'unchanged';
      return e.status === statusFilter;
    });
  });

  let activeEntry = $derived(visibleEntries[selectedEntryIndex] ?? visibleEntries[0] ?? null);

  $effect(() => {
    // Reset active entry index when list changes
    if (selectedEntryIndex >= visibleEntries.length) {
      selectedEntryIndex = 0;
    }
  });

  function badgeClass(status: DiffEntry['status']): string {
    switch (status) {
      case 'added':
        return 'bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 border-emerald-500/30';
      case 'removed':
        return 'bg-rose-500/15 text-rose-600 dark:text-rose-400 border-rose-500/30';
      case 'modified':
        return 'bg-amber-500/15 text-amber-600 dark:text-amber-400 border-amber-500/30';
      default:
        return 'bg-slate-500/10 text-[var(--acm-muted)] border-[var(--acm-border)]';
    }
  }

  function statusText(status: DiffEntry['status']): string {
    switch (status) {
      case 'added':
        return '增';
      case 'removed':
        return '减';
      case 'modified':
        return '改';
      default:
        return '同';
    }
  }
</script>

<div class="flex-1 flex flex-col min-h-0">
  {#if pendingImport}
    <div
      class="px-4 py-2.5 border-b border-sky-500/35 bg-sky-500/10 flex flex-wrap items-center justify-between gap-2 text-xs"
    >
      <div class="flex items-center gap-2 min-w-0">
        <span class="px-2 py-0.5 rounded-md bg-sky-600 text-white text-[11px] font-medium shrink-0">
          {pendingImport.mode === 'restore' ? '待恢复确认' : '待迁入确认'}
        </span>
        <span class="font-mono truncate" title={pendingImport.archivePath}>
          {pendingImport.archiveName}
        </span>
        <span class="text-[var(--acm-muted)] shrink-0">
          （已选 {selectedItemCount} 项，请先核对下方差异）
        </span>
      </div>

      <div class="flex items-center gap-3 shrink-0">
        <label class="flex items-center gap-1.5 text-[11px] cursor-pointer select-none">
          <input
            type="checkbox"
            checked={backupBeforeImport}
            onchange={(e) => onToggleBackupBeforeImport((e.currentTarget as HTMLInputElement).checked)}
            class="accent-sky-600"
          />
          <span>写入前自动备份当前配置</span>
        </label>

        <button
          type="button"
          class="px-2.5 py-1 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-surface)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={onCancelPendingImport}
          disabled={confirmingImport}
        >
          取消
        </button>

        <button
          type="button"
          class="px-3 py-1 rounded-lg bg-sky-600 hover:bg-sky-500 text-white font-medium flex items-center gap-1 cursor-pointer disabled:opacity-50"
          onclick={onConfirmImport}
          disabled={loading || confirmingImport || selectedItemCount === 0}
        >
          <Icon name="check" size={13} />
          <span>{confirmingImport ? '正在写入...' : pendingImport.mode === 'restore' ? '确认恢复' : '确认迁入'}</span>
        </button>
      </div>
    </div>
  {/if}

  <!-- 对比目标选择条 -->
  <div class="px-4 py-2.5 border-b border-[var(--acm-border)] flex flex-wrap items-center gap-2 bg-[var(--acm-surface)]">
    <span class="text-xs text-[var(--acm-muted)]">对比基准归档：</span>
    <select
      class="text-xs px-2.5 py-1.5 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] max-w-md flex-1 min-w-48 focus:outline-none focus:border-sky-500"
      value={selectedArchivePath}
      onchange={(e) => onSelectArchive((e.currentTarget as HTMLSelectElement).value)}
    >
      <option value="">-- 选择 /repo/ 中的归档 --</option>
      {#each archives as arch}
        <option value={arch.archivePath}>
          {arch.archiveName} ({formatBytes(arch.zipSizeBytes)})
        </option>
      {/each}
      {#if selectedArchivePath && !archives.some((a) => a.archivePath === selectedArchivePath)}
        <option value={selectedArchivePath}>{selectedArchivePath}</option>
      {/if}
    </select>

    <button
      type="button"
      class="px-2.5 py-1.5 rounded-lg text-xs border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
      onclick={onPickExternalArchive}
    >
      选择外部 ZIP
    </button>

    <button
      type="button"
      class="px-2.5 py-1.5 rounded-lg text-xs border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] flex items-center gap-1 cursor-pointer"
      onclick={onRefreshDiff}
      disabled={!selectedArchivePath || loading}
    >
      <Icon name="refresh" size={13} class={loading ? 'animate-spin' : ''} />
      <span>刷新对比</span>
    </button>
  </div>

  {#if !selectedArchivePath}
    <div class="flex-1 flex flex-col items-center justify-center text-center p-8 text-[var(--acm-muted)]">
      <Icon name="diff" size={32} class="mb-3 opacity-50" />
      <div class="text-sm font-medium text-[var(--acm-text)]">请选择一个归档包进行对比</div>
      <div class="text-xs mt-1 max-w-md">
        可从上方下拉框选择 `/repo/` 中已迁出的 UTF-8 ZIP 归档，或选择外部 ZIP，以查看当前本地配置与归档之间的
        <span class="text-emerald-500 font-medium">绿色新增</span>、
        <span class="text-rose-500 font-medium">红色缺失</span>、
        <span class="text-amber-500 font-medium">橙色修改</span> 详情。
      </div>
    </div>
  {:else if loading}
    <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
      正在免解压计算文件哈希与内容 Diff...
    </div>
  {:else if report}
    <!-- 统计与筛选栏 -->
    <div class="px-4 py-2 border-b border-[var(--acm-border)] flex flex-wrap items-center justify-between gap-2 text-xs">
      <div class="flex items-center gap-1.5 flex-wrap">
        <button
          type="button"
          class="px-2 py-0.5 rounded-md border cursor-pointer {statusFilter === 'changed'
            ? 'border-sky-500 bg-sky-500/15 text-sky-600 dark:text-sky-400 font-medium'
            : 'border-[var(--acm-border)] text-[var(--acm-muted)]'}"
          onclick={() => (statusFilter = 'changed')}
        >
          仅变更 ({report.addedCount + report.removedCount + report.modifiedCount})
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded-md border cursor-pointer {statusFilter === 'added'
            ? 'border-emerald-500 bg-emerald-500/20 text-emerald-600 dark:text-emerald-400 font-medium'
            : 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'}"
          onclick={() => (statusFilter = 'added')}
        >
          + 新增 {report.addedCount}
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded-md border cursor-pointer {statusFilter === 'removed'
            ? 'border-rose-500 bg-rose-500/20 text-rose-600 dark:text-rose-400 font-medium'
            : 'border-rose-500/30 bg-rose-500/10 text-rose-600 dark:text-rose-400'}"
          onclick={() => (statusFilter = 'removed')}
        >
          - 减少 {report.removedCount}
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded-md border cursor-pointer {statusFilter === 'modified'
            ? 'border-amber-500 bg-amber-500/20 text-amber-600 dark:text-amber-400 font-medium'
            : 'border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400'}"
          onclick={() => (statusFilter = 'modified')}
        >
          ~ 修改 {report.modifiedCount}
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded-md border cursor-pointer {statusFilter === 'all'
            ? 'border-sky-500 bg-sky-500/15 text-sky-600 dark:text-sky-400 font-medium'
            : 'border-[var(--acm-border)] text-[var(--acm-muted)]'}"
          onclick={() => (statusFilter = 'all')}
        >
          全部 ({report.entries.length})
        </button>
      </div>
      <span class="text-[11px] text-[var(--acm-muted)] font-mono truncate max-w-xs" title={report.archiveName}>
        基准：{report.archiveName}
      </span>
    </div>

    <!-- 左右分栏：变更条目列表 + 内容 Diff -->
    <div class="flex-1 flex min-h-0">
      <div class="w-72 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto p-2 space-y-1">
        {#each visibleEntries as entry, idx}
          <button
            type="button"
            class="w-full text-left p-2 rounded-lg border text-xs transition-colors cursor-pointer {activeEntry === entry
              ? 'border-sky-500/60 bg-sky-500/10'
              : 'border-transparent hover:bg-[var(--acm-surface-2)]'}"
            onclick={() => (selectedEntryIndex = idx)}
          >
            <div class="flex items-center gap-1.5">
              <span class="px-1.5 py-0.2 rounded border text-[10px] font-bold shrink-0 {badgeClass(entry.status)}">
                {statusText(entry.status)}
              </span>
              <span class="text-[10px] font-mono text-[var(--acm-muted)] uppercase shrink-0">
                {entry.kind === 'registry' ? 'REG' : 'FILE'}
              </span>
              <span class="truncate font-mono text-[11px]" title={entry.path}>{entry.path}</span>
            </div>
            <div class="flex items-center justify-between text-[10px] text-[var(--acm-muted)] mt-1">
              <span class="truncate">{entry.itemName}</span>
              <span class="font-mono shrink-0">
                {formatBytes(entry.archiveSize)} → {formatBytes(entry.localSize)}
              </span>
            </div>
          </button>
        {:else}
          <div class="text-center py-8 text-xs text-[var(--acm-muted)]">
            当前筛选条件下无差异项（本地与归档完全一致）。
          </div>
        {/each}
      </div>

      <!-- 右侧内容 Diff 详情 -->
      <div class="flex-1 flex flex-col min-w-0 min-h-0 bg-[var(--acm-bg)]">
        {#if activeEntry}
          <div class="px-3.5 py-2 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] text-xs flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2 min-w-0">
              <span class="px-1.5 py-0.5 rounded border text-[10px] font-bold {badgeClass(activeEntry.status)}">
                {statusText(activeEntry.status)}
              </span>
              <span class="font-mono font-medium truncate">{activeEntry.path}</span>
            </div>
            <div class="flex items-center gap-3 text-[11px] text-[var(--acm-muted)] font-mono">
              <span>归档：{formatBytes(activeEntry.archiveSize)} · {formatTime(activeEntry.archiveModifiedAt, timeFormat)}</span>
              <span>本地：{formatBytes(activeEntry.localSize)} · {formatTime(activeEntry.localModifiedAt, timeFormat)}</span>
            </div>
          </div>

          <div class="flex-1 overflow-auto font-mono text-xs p-2">
            {#if activeEntry.status === 'unchanged'}
              <div class="p-6 text-center text-[var(--acm-muted)]">SHA-256 校验一致，内容无变化。</div>
            {:else if activeEntry.isBinary}
              <div class="p-6 text-center text-[var(--acm-muted)] space-y-1">
                <div class="font-semibold text-[var(--acm-text)]">二进制文件（不支持文本逐行 Diff）</div>
                <div>
                  归档大小：{formatBytes(activeEntry.archiveSize)} | 本地大小：{formatBytes(activeEntry.localSize)}
                </div>
              </div>
            {:else if activeEntry.lines.length === 0}
              <div class="p-6 text-center text-[var(--acm-muted)]">无可显示的文本行差异。</div>
            {:else}
              <div class="rounded-lg border border-[var(--acm-border)] overflow-hidden bg-[var(--acm-surface)]">
                {#each activeEntry.lines as line}
                  <div
                    class="flex leading-5 px-2 whitespace-pre-wrap break-all {line.tag === 'insert'
                      ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300'
                      : line.tag === 'delete'
                        ? 'bg-rose-500/15 text-rose-700 dark:text-rose-300'
                        : 'text-[var(--acm-text)]/85'}"
                  >
                    <span class="w-9 shrink-0 text-right pr-2 select-none opacity-45">
                      {line.oldLine ?? ''}
                    </span>
                    <span class="w-9 shrink-0 text-right pr-2 select-none opacity-45">
                      {line.newLine ?? ''}
                    </span>
                    <span class="w-4 shrink-0 select-none font-bold">
                      {line.tag === 'insert' ? '+' : line.tag === 'delete' ? '-' : ' '}
                    </span>
                    <span class="flex-1">{line.content}</span>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {:else}
          <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
            从左侧选择条目查看差异细节
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>
