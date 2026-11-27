<script lang="ts">
  import { untrack } from 'svelte';
  import type { ArchivePreview, ArchiveSummary } from '../types';
  import { api } from '../api';
  import { formatBytes, formatTime } from '../time';
  import Icon from './Icon.svelte';

  interface Props {
    title: string;
    archives: ArchiveSummary[];
    timeFormat: string;
    onClose: () => void;
    onCompareArchive: (arch: ArchiveSummary) => void;
    onRestoreArchive: (arch: ArchiveSummary, backupFirst: boolean) => void;
  }

  let { title, archives, timeFormat, onClose, onCompareArchive, onRestoreArchive }: Props =
    $props();

  let selectedArchive = $state<ArchiveSummary | null>(untrack(() => archives[0] ?? null));
  let preview = $state<ArchivePreview | null>(null);
  let loadingPreview = $state(false);
  let previewText = $state<string | null>(null);
  let previewEntryPath = $state<string | null>(null);

  $effect(() => {
    if (selectedArchive) {
      loadPreview(selectedArchive.archivePath);
    } else {
      preview = null;
    }
  });

  async function loadPreview(path: string) {
    loadingPreview = true;
    previewText = null;
    previewEntryPath = null;
    try {
      preview = await api.readArchivePreview(path);
    } catch {
      preview = null;
    } finally {
      loadingPreview = false;
    }
  }

  async function openEntry(entryPath: string) {
    if (!selectedArchive) return;
    previewEntryPath = entryPath;
    try {
      previewText = await api.readArchiveEntryText(selectedArchive.archivePath, entryPath);
    } catch (e) {
      previewText = String(e);
    }
  }
</script>

<div class="fixed inset-0 bg-black/50 backdrop-blur-[2px] z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-5xl h-[82vh] rounded-2xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-2xl flex flex-col overflow-hidden"
  >
    <div class="px-5 py-3 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="font-semibold text-sm flex items-center gap-2">
        <Icon name="archive" size={16} class="text-sky-500" />
        <span>{title}</span>
        <span class="text-xs font-normal text-[var(--acm-muted)]">({archives.length} 个 UTF-8 ZIP 归档)</span>
      </div>
      <button
        type="button"
        class="p-1 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={16} />
      </button>
    </div>

    <div class="flex-1 flex min-h-0">
      <!-- 左侧归档列表 -->
      <div class="w-80 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto p-2.5 space-y-1.5">
        {#each archives as arch (arch.archivePath)}
          <button
            type="button"
            class="w-full text-left p-2.5 rounded-xl border text-xs transition-colors cursor-pointer {selectedArchive?.archivePath === arch.archivePath
              ? 'border-sky-500/70 bg-sky-500/10'
              : 'border-[var(--acm-border)]/60 hover:bg-[var(--acm-surface-2)]'}"
            onclick={() => (selectedArchive = arch)}
          >
            <div class="font-medium truncate" title={arch.archiveName}>{arch.archiveName}</div>
            <div class="flex items-center justify-between text-[11px] text-[var(--acm-muted)] mt-1 font-mono">
              <span>{formatTime(arch.createdAt, timeFormat)}</span>
              <span>{formatBytes(arch.zipSizeBytes)}</span>
            </div>
            <div class="flex items-center gap-2 mt-1 text-[10px]">
              <span class="px-1.5 py-0.5 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
                {arch.fileCount} 文件 / {arch.registryCount} 注册表
              </span>
              {#if arch.note}
                <span class="px-1.5 py-0.5 rounded bg-sky-500/15 text-sky-600 dark:text-sky-400 truncate">
                  「{arch.note}」
                </span>
              {/if}
            </div>
          </button>
        {:else}
          <div class="text-center py-12 text-xs text-[var(--acm-muted)]">
            `/repo/` 目录中暂无归档包。可点击底部「迁出」生成第一个 UTF-8 ZIP 备份。
          </div>
        {/each}
      </div>

      <!-- 右侧免解压包内结构与预览 -->
      <div class="flex-1 flex flex-col min-w-0 min-h-0">
        {#if selectedArchive}
          <div class="px-4 py-2.5 border-b border-[var(--acm-border)] flex flex-wrap items-center justify-between gap-2 bg-[var(--acm-surface-2)]/40 text-xs">
            <div class="font-mono truncate">{selectedArchive.archiveName}</div>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="px-2.5 py-1 rounded-lg bg-amber-500/15 text-amber-600 dark:text-amber-400 border border-amber-500/30 hover:bg-amber-500/25 font-medium cursor-pointer"
                onclick={() => {
                  if (selectedArchive) {
                    onCompareArchive(selectedArchive);
                    onClose();
                  }
                }}
              >
                对比差异 (Diff)
              </button>
              <button
                type="button"
                class="px-2.5 py-1 rounded-lg bg-sky-600 hover:bg-sky-500 text-white font-medium cursor-pointer"
                onclick={() => {
                  if (selectedArchive) {
                    onRestoreArchive(selectedArchive, true);
                    onClose();
                  }
                }}
              >
                备份后恢复
              </button>
            </div>
          </div>

          {#if loadingPreview}
            <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
              正在读取 UTF-8 ZIP 索引...
            </div>
          {:else if preview}
            <div class="flex-1 flex min-h-0">
              <div class="w-72 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto p-2 font-mono text-[11px] space-y-0.5">
                {#each preview.entries as entry}
                  <button
                    type="button"
                    class="w-full text-left px-2 py-1 rounded hover:bg-[var(--acm-surface-2)] flex items-center justify-between gap-2 cursor-pointer {previewEntryPath === entry.path
                      ? 'bg-sky-500/15 text-sky-500'
                      : ''}"
                    onclick={() => openEntry(entry.path)}
                  >
                    <span class="truncate" title={entry.path}>{entry.path}</span>
                    <span class="shrink-0 opacity-60">{formatBytes(entry.sizeBytes)}</span>
                  </button>
                {/each}
              </div>
              <div class="flex-1 overflow-auto p-3 bg-[var(--acm-bg)] font-mono text-xs whitespace-pre-wrap break-all">
                {#if previewText !== null}
                  {previewText}
                {:else}
                  <div class="text-[var(--acm-muted)] text-center mt-10">
                    点击左侧 ZIP 条目即可免解压预览文本内容（如 `manifest.json`、`rule.md`、`registry/*.json`）。
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        {:else}
          <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
            选择左侧归档包以查看内容
          </div>
        {/if}
      </div>
    </div>
  </div>
</div>
