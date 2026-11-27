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
    onImportArchive: (arch: ArchiveSummary) => void;
  }

  let { title, archives, timeFormat, onClose, onCompareArchive, onImportArchive }: Props =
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

<div class="fixed inset-0 bg-black/45 z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-5xl h-[82vh] rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl flex flex-col overflow-hidden"
  >
    <div class="h-10 px-4 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="font-semibold text-xs flex items-center gap-2">
        <Icon name="archive" size={14} class="text-[var(--acm-muted)]" />
        <span>{title}</span>
        <span class="font-normal text-[var(--acm-muted)] tabular-nums">({archives.length})</span>
      </div>
      <button
        type="button"
        class="w-6 h-6 rounded flex items-center justify-center hover:bg-[var(--acm-hover)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={14} />
      </button>
    </div>

    <div class="flex-1 flex min-h-0">
      <div class="w-80 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto divide-y divide-[var(--acm-border)]/70">
        {#each archives as arch (arch.archivePath)}
          <button
            type="button"
            class="w-full text-left px-3 py-2.5 text-xs transition-colors cursor-pointer {selectedArchive?.archivePath === arch.archivePath
              ? 'bg-[var(--acm-accent-soft)]'
              : 'hover:bg-[var(--acm-hover)]/70'}"
            onclick={() => (selectedArchive = arch)}
          >
            <div class="font-medium truncate" title={arch.archiveName}>{arch.archiveName}</div>
            <div class="flex items-center justify-between text-[11px] text-[var(--acm-muted)] mt-1 font-mono tabular-nums">
              <span>{formatTime(arch.createdAt, timeFormat)}</span>
              <span>{formatBytes(arch.zipSizeBytes)}</span>
            </div>
            <div class="flex items-center gap-1.5 mt-1 text-[10px] text-[var(--acm-muted)]">
              <span class="px-1.5 py-0.2 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] tabular-nums">
                {arch.fileCount} 文件 / {arch.registryCount} 注册表
              </span>
              {#if arch.note}
                <span class="px-1.5 py-0.2 rounded border border-[var(--acm-border)] truncate">
                  「{arch.note}」
                </span>
              {/if}
            </div>
          </button>
        {:else}
          <div class="text-center py-12 px-4 text-xs text-[var(--acm-muted)]">
            `/repo/` 中暂无归档包。
          </div>
        {/each}
      </div>

      <div class="flex-1 flex flex-col min-w-0 min-h-0">
        {#if selectedArchive}
          <div class="px-3.5 py-2 border-b border-[var(--acm-border)] flex flex-wrap items-center justify-between gap-2 bg-[var(--acm-surface-2)]/60 text-xs">
            <div class="font-mono text-[11px] truncate">{selectedArchive.archiveName}</div>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="h-7 px-2.5 rounded border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)] cursor-pointer"
                onclick={() => {
                  if (selectedArchive) {
                    onCompareArchive(selectedArchive);
                    onClose();
                  }
                }}
              >
                比较差异
              </button>
              <button
                type="button"
                class="h-7 px-3 rounded bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white font-medium cursor-pointer"
                onclick={() => {
                  if (selectedArchive) {
                    onImportArchive(selectedArchive);
                    onClose();
                  }
                }}
              >
                对比并迁入
              </button>
            </div>
          </div>

          {#if loadingPreview}
            <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
              正在读取 ZIP 索引...
            </div>
          {:else if preview}
            <div class="flex-1 flex min-h-0">
              <div class="w-72 shrink-0 border-r border-[var(--acm-border)] overflow-y-auto p-1.5 font-mono text-[11px] space-y-0.5">
                {#each preview.entries as entry}
                  <button
                    type="button"
                    class="w-full text-left px-2 py-1 rounded hover:bg-[var(--acm-hover)] flex items-center justify-between gap-2 cursor-pointer {previewEntryPath === entry.path
                      ? 'bg-[var(--acm-accent-soft)] text-[var(--acm-text)] font-medium'
                      : ''}"
                    onclick={() => openEntry(entry.path)}
                  >
                    <span class="truncate" title={entry.path}>{entry.path}</span>
                    <span class="shrink-0 opacity-60 tabular-nums">{formatBytes(entry.sizeBytes)}</span>
                  </button>
                {/each}
              </div>
              <div class="flex-1 overflow-auto p-3 bg-[var(--acm-bg)] font-mono text-xs whitespace-pre-wrap break-all">
                {#if previewText !== null}
                  {previewText}
                {:else}
                  <div class="text-[var(--acm-muted)] text-center mt-10">
                    点击左侧条目免解压预览文本内容。
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        {:else}
          <div class="flex-1 flex items-center justify-center text-xs text-[var(--acm-muted)]">
            选择左侧归档查看内部结构
          </div>
        {/if}
      </div>
    </div>
  </div>
</div>
