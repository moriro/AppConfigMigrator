<script lang="ts">
  import type { AppEntry } from '../types';
  import { formatBytes, formatTime, sourceLabel } from '../time';
  import Icon from './Icon.svelte';

  interface Props {
    apps: AppEntry[];
    selectedAppId: string | null;
    timeFormat: string;
    isDraggingFile: boolean;
    onSelect: (appId: string) => void;
    onAddManualFile: () => void;
    onAddManualDir: () => void;
    onCreateRuleModal: () => void;
    onViewRepo: (app: AppEntry) => void;
    onQuickDiff: (app: AppEntry) => void;
    onEditRule: (app: AppEntry) => void;
    onQuickExport: (app: AppEntry) => void;
    onDeleteRule: (app: AppEntry) => void;
    onDropPaths: (paths: string[]) => void;
  }

  let {
    apps,
    selectedAppId,
    timeFormat,
    isDraggingFile,
    onSelect,
    onAddManualFile,
    onAddManualDir,
    onCreateRuleModal,
    onViewRepo,
    onQuickDiff,
    onEditRule,
    onQuickExport,
    onDeleteRule,
    onDropPaths,
  }: Props = $props();

  let search = $state('');
  let filterMode = $state<'all' | 'installed' | 'preset'>('all');
  let addMenuOpen = $state(false);

  let hoveredApp = $state<AppEntry | null>(null);
  let hoverY = $state(60);

  let ctxMenu = $state<{ app: AppEntry; x: number; y: number } | null>(null);

  let filteredApps = $derived(
    apps.filter((a) => {
      if (filterMode === 'installed' && !a.installed) return false;
      if (filterMode === 'preset' && a.rule.tier !== 'preset') return false;
      const q = search.trim().toLowerCase();
      if (!q) return true;
      const fm = a.rule.frontmatter;
      return (
        fm.name.toLowerCase().includes(q) ||
        fm.vendor.toLowerCase().includes(q) ||
        fm.category.toLowerCase().includes(q) ||
        fm.tags.some((t) => t.toLowerCase().includes(q))
      );
    })
  );

  function sourceTagClass(src: string): string {
    if (src === 'preset') return 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400';
    if (src === 'ai') return 'bg-violet-500/10 text-violet-700 dark:text-violet-400';
    if (src === 'auto') return 'bg-sky-500/10 text-sky-700 dark:text-sky-400';
    return 'bg-amber-500/10 text-amber-700 dark:text-amber-400';
  }

  function handleMouseEnter(app: AppEntry, e: MouseEvent) {
    hoveredApp = app;
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    hoverY = Math.min(Math.max(rect.top, 52), window.innerHeight - 200);
  }

  function handleContextMenu(app: AppEntry, e: MouseEvent) {
    e.preventDefault();
    hoveredApp = null;
    ctxMenu = {
      app,
      x: Math.min(e.clientX, window.innerWidth - 210),
      y: Math.min(e.clientY, window.innerHeight - 210),
    };
  }

  function handleHtmlDrop(e: DragEvent) {
    e.preventDefault();
    const files = Array.from(e.dataTransfer?.files ?? []);
    const paths = files
      .map((f) => (f as File & { path?: string }).path)
      .filter((p): p is string => Boolean(p));
    if (paths.length > 0) {
      onDropPaths(paths);
    }
  }
</script>

<svelte:window
  onclick={() => {
    ctxMenu = null;
    addMenuOpen = false;
  }}
/>

<aside
  class="w-72 shrink-0 flex flex-col border-r border-[var(--acm-border)] bg-[var(--acm-surface)] relative select-none"
  ondragover={(e) => e.preventDefault()}
  ondrop={handleHtmlDrop}
>
  <!-- 搜索与添加 -->
  <div class="p-2.5 border-b border-[var(--acm-border)] space-y-2">
    <div class="flex items-center gap-1.5">
      <div class="relative flex-1">
        <Icon
          name="search"
          size={13}
          class="absolute left-2.5 top-1/2 -translate-y-1/2 text-[var(--acm-muted)]"
        />
        <input
          type="text"
          bind:value={search}
          placeholder="搜索应用 / 厂商 / 标签..."
          class="w-full h-7.5 pl-7.5 pr-2 text-xs rounded-md border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-[var(--acm-accent)]"
        />
      </div>

      <div class="relative">
        <button
          type="button"
          class="h-7.5 px-2 rounded-md bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white text-xs font-medium flex items-center gap-1 cursor-pointer"
          onclick={(e) => {
            e.stopPropagation();
            addMenuOpen = !addMenuOpen;
          }}
          title="手动添加应用或规则"
        >
          <Icon name="plus" size={13} />
          <span>添加</span>
        </button>

        {#if addMenuOpen}
          <div
            role="menu"
            tabindex="-1"
            onclick={(e) => e.stopPropagation()}
            onkeydown={(e) => e.key === 'Escape' && (addMenuOpen = false)}
            class="absolute right-0 top-9 w-46 rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl py-1 z-50 text-xs"
          >
            <button
              type="button"
              class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onAddManualFile();
              }}
            >
              <Icon name="file" size={13} class="text-[var(--acm-accent)]" />
              <span>选择 .exe / .rule.md</span>
            </button>
            <button
              type="button"
              class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onAddManualDir();
              }}
            >
              <Icon name="folder" size={13} class="text-amber-500" />
              <span>选择配置目录</span>
            </button>
            <div class="my-1 border-t border-[var(--acm-border)]"></div>
            <button
              type="button"
              class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onCreateRuleModal();
              }}
            >
              <Icon name="edit" size={13} class="text-emerald-500" />
              <span>手动编写 .rule.md</span>
            </button>
          </div>
        {/if}
      </div>
    </div>

    <div class="flex items-center gap-1 text-[11px]">
      {#each [
        { id: 'all', label: `全部 (${apps.length})` },
        { id: 'installed', label: `已识别 (${apps.filter((a) => a.installed).length})` },
        { id: 'preset', label: `预设 (${apps.filter((a) => a.rule.tier === 'preset').length})` },
      ] as tab}
        <button
          type="button"
          class="px-2 py-0.5 rounded-md transition-colors cursor-pointer tabular-nums {filterMode === tab.id
            ? 'bg-[var(--acm-accent-soft)] text-[var(--acm-accent)] font-medium'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]'}"
          onclick={() => (filterMode = tab.id as 'all' | 'installed' | 'preset')}
        >
          {tab.label}
        </button>
      {/each}
    </div>
  </div>

  <!-- 应用卡片列表（折中紧凑圆角卡片） -->
  <div class="flex-1 overflow-y-auto p-2 space-y-1.5 relative">
    {#if isDraggingFile}
      <div
        class="absolute inset-2 rounded-lg border-2 border-dashed border-[var(--acm-accent)] bg-[var(--acm-surface)]/95 z-30 flex flex-col items-center justify-center text-center p-4 pointer-events-none"
      >
        <Icon name="plus" size={24} class="text-[var(--acm-accent)] mb-1.5" />
        <div class="text-xs font-semibold">释放以添加应用</div>
        <div class="text-[11px] text-[var(--acm-muted)] mt-0.5">支持 .exe / 配置目录 / .rule.md</div>
      </div>
    {/if}

    {#each filteredApps as app (app.rule.frontmatter.id)}
      {@const fm = app.rule.frontmatter}
      {@const active = selectedAppId === fm.id}
      <div
        role="button"
        tabindex="0"
        class="rounded-lg px-2.5 py-2 border transition-colors cursor-pointer {active
          ? 'border-[var(--acm-accent)]/60 bg-[var(--acm-accent-soft)]'
          : 'border-transparent hover:border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)]/80'}"
        onclick={() => onSelect(fm.id)}
        onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && onSelect(fm.id)}
        onmouseenter={(e) => handleMouseEnter(app, e)}
        onmouseleave={() => (hoveredApp = null)}
        oncontextmenu={(e) => handleContextMenu(app, e)}
      >
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-1.5 min-w-0">
            <span
              class="w-2 h-2 rounded-full shrink-0 {app.installed
                ? 'bg-emerald-500'
                : 'bg-slate-400/40'}"
            ></span>
            <span class="text-[13px] font-semibold truncate">
              {#if fm.vendor && fm.vendor !== 'Custom' && fm.vendor !== 'Blender Foundation' && fm.vendor !== '自定义'}
                <span class="text-[var(--acm-muted)] font-normal">[{fm.vendor}]</span>
              {/if}
              {fm.name}
            </span>
          </div>

          {#if app.archiveCount > 0}
            <span class="text-[10px] font-mono tabular-nums px-1.5 py-0.2 rounded bg-[var(--acm-accent-soft)] text-[var(--acm-accent)] shrink-0">
              {app.archiveCount} 备份
            </span>
          {/if}
        </div>

        <!-- 作者/公司, 类型, 添加方式 tag -->
        <div class="flex flex-wrap items-center gap-1 mt-1.5">
          <span class="text-[10px] px-1.5 py-0.2 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)] border border-[var(--acm-border)]/80">
            {fm.vendor}
          </span>
          <span class="text-[10px] px-1.5 py-0.2 rounded bg-slate-500/10 text-slate-600 dark:text-slate-300">
            {fm.category}
          </span>
          <span class="text-[10px] px-1.5 py-0.2 rounded {sourceTagClass(fm.source)}">
            {sourceLabel(fm.source)}
          </span>
        </div>

        <div class="flex items-center justify-between text-[11px] text-[var(--acm-muted)] mt-1.5 font-mono tabular-nums">
          <span>{app.installed ? formatBytes(app.totalSizeBytes) : '未检测到'}</span>
          <span>{app.rule.items.length} 项</span>
        </div>
      </div>
    {:else}
      <div class="text-center py-10 px-4 text-xs text-[var(--acm-muted)]">
        无匹配应用。点击上方“添加”或拖入文件添加。
      </div>
    {/each}
  </div>

  <div
    class="px-3 py-1.5 border-t border-[var(--acm-border)] text-[11px] text-[var(--acm-muted)] flex items-center justify-between bg-[var(--acm-surface-2)]/50"
  >
    <span>拖入 .exe / 目录 / .rule.md</span>
    <span>右键查 / 比</span>
  </div>

  <!-- Hover 扫过浮窗 -->
  {#if hoveredApp && !ctxMenu}
    {@const fm = hoveredApp.rule.frontmatter}
    <div
      style="top: {hoverY}px;"
      class="fixed left-[296px] w-72 rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl p-3 z-50 pointer-events-none text-xs space-y-1.5"
    >
      <div class="flex items-center justify-between border-b border-[var(--acm-border)] pb-1.5">
        <span class="font-semibold">{fm.name}</span>
        <span
          class="text-[10px] px-1.5 py-0.2 rounded {hoveredApp.installed
            ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-400'
            : 'bg-[var(--acm-surface-2)] text-[var(--acm-muted)]'}"
        >
          {hoveredApp.installed ? '已识别' : '未安装'}
        </span>
      </div>

      <div class="grid grid-cols-[60px_1fr] gap-y-1 text-[11px]">
        <span class="text-[var(--acm-muted)]">来源：</span>
        <span class="truncate">{sourceLabel(fm.source)} · {fm.vendor}</span>

        <span class="text-[var(--acm-muted)]">大小：</span>
        <span class="font-mono tabular-nums">
          {formatBytes(hoveredApp.totalSizeBytes)} ({hoveredApp.fileCount} 文件)
        </span>

        <span class="text-[var(--acm-muted)]">安装时间：</span>
        <span class="font-mono tabular-nums">{formatTime(hoveredApp.installedAt, timeFormat)}</span>

        <span class="text-[var(--acm-muted)]">改动时间：</span>
        <span class="font-mono tabular-nums">{formatTime(hoveredApp.modifiedAt, timeFormat)}</span>
      </div>

      {#if hoveredApp.installPath}
        <div class="pt-1 border-t border-[var(--acm-border)] text-[10px] text-[var(--acm-muted)] break-all font-mono">
          {hoveredApp.installPath}
        </div>
      {/if}
    </div>
  {/if}

  <!-- 右键菜单 -->
  {#if ctxMenu}
    {@const target = ctxMenu.app}
    <div
      role="menu"
      tabindex="-1"
      style="left: {ctxMenu.x}px; top: {ctxMenu.y}px;"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && (ctxMenu = null)}
      class="fixed w-48 rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl py-1 z-50 text-xs"
    >
      <div class="px-3 py-1 text-[11px] font-medium text-[var(--acm-muted)] border-b border-[var(--acm-border)] mb-1 truncate">
        {target.rule.frontmatter.name}
      </div>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onViewRepo(target);
        }}
      >
        <Icon name="archive" size={13} class="text-[var(--acm-accent)]" />
        <span>查看 /repo/ 归档 ({target.archiveCount})</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onQuickDiff(target);
        }}
      >
        <Icon name="diff" size={13} class="text-amber-500" />
        <span>与最新归档比较</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onQuickExport(target);
        }}
      >
        <Icon name="upload" size={13} class="text-emerald-500" />
        <span>快速迁出</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-hover)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onEditRule(target);
        }}
      >
        <Icon name="edit" size={13} class="text-indigo-500" />
        <span>编辑规则 (.rule.md)</span>
      </button>
      {#if target.rule.tier === 'custom'}
        <div class="my-1 border-t border-[var(--acm-border)]"></div>
        <button
          type="button"
          class="w-full px-3 py-1.5 text-left hover:bg-rose-500/10 text-rose-600 dark:text-rose-400 flex items-center gap-2 cursor-pointer"
          onclick={() => {
            ctxMenu = null;
            onDeleteRule(target);
          }}
        >
          <Icon name="trash" size={13} />
          <span>删除规则</span>
        </button>
      {/if}
    </div>
  {/if}
</aside>
