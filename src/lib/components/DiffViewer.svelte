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
    if (selectedEntryIndex >= visibleEntries.length) {
      selectedEntryIndex = 0;
    }
  });

  function badgeClass(status: DiffEntry['status']): string {
    switch (status) {
      case 'added':
        return 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-400 border-emerald-500/35';
      case 'removed':
        return 'bg-rose-500/15 text-rose-700 dark:text-rose-400 border-rose-500/35';
      case 'modified':
        return 'bg-amber-500/15 text-amber-700 dark:text-amber-400 border-amber-500/35';
      default:
        return 'bg-[var(--acm-surface-2)] text-[var(--acm-muted)] border-[var(--acm-border)]';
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
  <!-- 迁入/恢复前对比确认栏 -->
  {#if pendingImport}
    <div
      class="px-4 py-2 border-b border-[var(--acm-accent)]/40 bg-[var(--acm-accent-soft)] flex flex-wrap items-center justify-between gap-2 text-xs"
    >
      <div class="flex items-center gap-2 min-w-0">
        <span class="px-1.5 py-0.5 rounded bg-[var(--acm-accent)] text-white text-[11px] font-medium shrink-0">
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
        <label class="flex items-center gap-1.5 text-[11px] text-[var(--acm-text)] cursor-pointer select-none">
          <input
            type="checkbox"
            checked={backupBeforeImport}
            onchange={(e) => onToggleBackupBeforeImport((e.currentTarget as HTMLInputElement).checked)}
            class="accent-[var(--acm-accent)]"
          />
          <span>写入前自动备份当前配置</span>
        </label>

        <button
          type="button"
          class="h-7 px-2.5 rounded border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={onCancelPendingImport}
          disabled={confirmingImport}
        >
          取消
        </button>

        <button
          type="button"
          class="h-7 px-3 rounded bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white font-medium flex items-center gap-1 cursor-pointer disabled:opacity-50"
          onclick={onConfirmImport}
          disabled={loading || confirmingImport || selectedItemCount === 0}
        >
          <Icon name="check" size={13} />
          <span>{confirmingImport ? '正在写入...' : pendingImport.mode === 'restore' ? '确认恢复' : '确认迁入'}</span>
        </button>
      </div>
    </div>
  {/if}

  <!-- 对比目标栏 -->
  <div class="px-4 py-2 border-b border-[var(--acm-border)] flex flex-wrap items-center gap-2 bg-[var(--acm-surface)] text-xs">
    <span class="text-[var(--acm-muted)]">基准归档</span>
    <select
      class="h-7 px-2 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] max-w-md flex-1 min-w-44 focus:outline-none focus:border-[var(--acm-accent)] font-mono text-[11px]"
      value={selectedArchivePath}
      onchange={(e) => onSelectArchive((e.currentTarget as HTMLSelectElement).value)}
    >
      <option value="">选择 /repo/ 中的归档...</option>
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
      class="h-7 px-2.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-hover)] cursor-pointer"
      onclick={onPickExternalArchive}
    >
      选择外部 ZIP
    </button>

    <button
      type="button"
      class="h-7 px-2.5 rounded border border-[var(--acm-border)] hover:bg-[var(--acm-hover)] flex items-center gap-1 cursor-pointer disabled:opacity-50"
      onclick={onRefreshDiff}
      disabled={!selectedArchivePath || loading}
    >
      <Icon name="refresh" size={12} class={loading ? 'animate-spin' : ''} />
      <span>刷新</span>
    </button>
  </div>

  {#if !selectedArchivePath}
    <div class="flex-1 flex flex-col items-center justify-center text-center p-8 text-[var(--acm-muted)] text-xs">
      <div class="font-medium text-[var(--acm-text)]">未选择对比归档</div>
      <div class="mt-1">
        选择上方 `/repo/` 归档或外部 ZIP，对比当前配置与归档的
        <span class="text-emerald-600 dark:text-emerald-400">增</span> /
        <span class="text-rose-600 dark:text-rose-400">减</span> /
        <span class="text-amber-600 dark:text-amber-400">改</span> 差异。
      </div>
    </div>
  {:else if loading}
    <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
      正在计算文件哈希与内容差异...
    </div>
  {:else if report}
    <!-- 差异统计筛选条 -->
    <div class="px-4 py-1.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface-2)]/60 flex flex-wrap items-center justify-between gap-2 text-[11px]">
      <div class="flex items-center gap-1 flex-wrap tabular-nums">
        <button
          type="button"
          class="px-2 py-0.5 rounded border cursor-pointer {statusFilter === 'changed'
            ? 'border-[var(--acm-border-strong)] bg-[var(--acm-surface)] text-[var(--acm-text)] font-medium'
            : 'border-transparent text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]'}"
          onclick={() => (statusFilter = 'changed')}
        >
          差异 {report.addedCount + report.removedCount + report.modifiedCount}
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded border cursor-pointer {statusFilter === 'added'
            ? 'border-emerald-500/50 bg-emerald-500/15 text-emerald-700 dark:text-emerald-400 font-medium'
            : 'border-transparent text-emerald-600 dark:text-emerald-400 hover:bg-emerald-500/10'}"
          onclick={() => (statusFilter = 'added')}
        >
          +{report.addedCount} 增
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded border cursor-pointer {statusFilter === 'removed'
            ? 'border-rose-500/50 bg-rose-500/15 text-rose-700 dark:text-rose-400 font-medium'
            : 'border-transparent text-rose-600 dark:text-rose-400 hover:bg-rose-500/10'}"
          onclick={() => (statusFilter = 'removed')}
        >
          -{report.removedCount} 减
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded border cursor-pointer {statusFilter === 'modified'
            ? 'border-amber-500/50 bg-amber-500/15 text-amber-700 dark:text-amber-400 font-medium'
            : 'border-transparent text-amber-600 dark:text-amber-400 hover:bg-amber-500/10'}"
          onclick={() => (statusFilter = 'modified')}
        >
          ~{report.modifiedCount} 改
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded border cursor-pointer {statusFilter === 'all'
            ? 'border-[var(--acm-border-strong)] bg-[var(--acm-surface)] text-[var(--acm-text)] font-medium'
            : 'border-transparent text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]'}"
          onclick={() => (statusFilter = 'all')}
        >
          全部 {report.entries.length}
        </button>
      </div>
      <span class="text-[var(--acm-muted)] font-mono truncate max-w-xs" title={report.archiveName}>
        {report.archiveName}
      </span>
    </div>

    <!-- 左右分栏 -->
    <div class="flex-1 flex min-h-0">
      <div class="w-72 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto divide-y divide-[var(--acm-border)]/60 bg-[var(--acm-surface)]">
        {#each visibleEntries as entry, idx}
          <button
            type="button"
            class="w-full text-left px-2.5 py-2 text-xs transition-colors cursor-pointer {activeEntry === entry
              ? 'bg-[var(--acm-accent-soft)]'
              : 'hover:bg-[var(--acm-hover)]/70'}"
            onclick={() => (selectedEntryIndex = idx)}
          >
            <div class="flex items-center gap-1.5">
              <span class="px-1 py-0.2 rounded border text-[10px] font-semibold shrink-0 {badgeClass(entry.status)}">
                {statusText(entry.status)}
              </span>
              <span class="text-[10px] font-mono text-[var(--acm-muted)] shrink-0">
                {entry.kind === 'registry' ? 'REG' : 'FILE'}
              </span>
              <span class="truncate font-mono text-[11px]" title={entry.path}>{entry.path}</span>
            </div>
            <div class="flex items-center justify-between text-[10px] text-[var(--acm-muted)] mt-1 tabular-nums">
              <span class="truncate">{entry.itemName}</span>
              <span class="font-mono shrink-0">
                {formatBytes(entry.archiveSize)} → {formatBytes(entry.localSize)}
              </span>
            </div>
          </button>
        {:else}
          <div class="text-center py-8 text-xs text-[var(--acm-muted)]">
            当前筛选条件下无差异。
          </div>
        {/each}
      </div>

      <!-- 行级 Diff -->
      <div class="flex-1 flex flex-col min-w-0 min-h-0 bg-[var(--acm-bg)]">
        {#if activeEntry}
          <div class="px-3 py-1.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] text-[11px] flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2 min-w-0">
              <span class="px-1.5 py-0.2 rounded border text-[10px] font-semibold {badgeClass(activeEntry.status)}">
                {statusText(activeEntry.status)}
              </span>
              <span class="font-mono font-medium truncate">{activeEntry.path}</span>
            </div>
            <div class="flex items-center gap-3 text-[var(--acm-muted)] font-mono tabular-nums">
              <span>归档 {formatBytes(activeEntry.archiveSize)} · {formatTime(activeEntry.archiveModifiedAt, timeFormat)}</span>
              <span>本地 {formatBytes(activeEntry.localSize)} · {formatTime(activeEntry.localModifiedAt, timeFormat)}</span>
            </div>
          </div>

          <div class="flex-1 overflow-auto font-mono text-xs">
            {#if activeEntry.status === 'unchanged'}
              <div class="p-6 text-center text-[var(--acm-muted)]">SHA-256 校验一致，无变更。</div>
            {:else if activeEntry.isBinary}
              <div class="p-6 text-center text-[var(--acm-muted)] space-y-1">
                <div class="font-medium text-[var(--acm-text)]">二进制文件</div>
                <div class="tabular-nums">
                  归档：{formatBytes(activeEntry.archiveSize)} / 本地：{formatBytes(activeEntry.localSize)}
                </div>
              </div>
            {:else if activeEntry.lines.length === 0}
              <div class="p-6 text-center text-[var(--acm-muted)]">无可显示的文本差异。</div>
            {:else}
              <div class="bg-[var(--acm-surface)] min-h-full">
                {#each activeEntry.lines as line}
                  <div
                    class="flex leading-5 px-2 whitespace-pre-wrap break-all {line.tag === 'insert'
                      ? 'bg-emerald-500/12 text-emerald-800 dark:text-emerald-300'
                      : line.tag === 'delete'
                        ? 'bg-rose-500/12 text-rose-800 dark:text-rose-300'
                        : 'text-[var(--acm-text)]/85'}"
                  >
                    <span class="w-9 shrink-0 text-right pr-2 select-none opacity-40 tabular-nums">
                      {line.oldLine ?? ''}
                    </span>
                    <span class="w-9 shrink-0 text-right pr-2 select-none opacity-40 tabular-nums">
                      {line.newLine ?? ''}
                    </span>
                    <span class="w-4 shrink-0 select-none font-semibold">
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
            选择左侧条目查看内容对比
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>
