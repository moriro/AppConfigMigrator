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

  // Hover floating card state
  let hoveredApp = $state<AppEntry | null>(null);
  let hoverY = $state(80);

  // Context menu state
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

  function handleMouseEnter(app: AppEntry, e: MouseEvent) {
    hoveredApp = app;
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    hoverY = Math.min(Math.max(rect.top, 56), window.innerHeight - 210);
  }

  function handleContextMenu(app: AppEntry, e: MouseEvent) {
    e.preventDefault();
    hoveredApp = null;
    ctxMenu = {
      app,
      x: Math.min(e.clientX, window.innerWidth - 220),
      y: Math.min(e.clientY, window.innerHeight - 220),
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
  class="w-76 shrink-0 flex flex-col border-r border-[var(--acm-border)] bg-[var(--acm-surface)] relative select-none"
  ondragover={(e) => e.preventDefault()}
  ondrop={handleHtmlDrop}
>
  <!-- 顶部搜索与添加栏 -->
  <div class="p-2.5 border-b border-[var(--acm-border)] space-y-2">
    <div class="flex items-center gap-1.5">
      <div class="relative flex-1">
        <Icon
          name="search"
          size={14}
          class="absolute left-2.5 top-1/2 -translate-y-1/2 text-[var(--acm-muted)]"
        />
        <input
          type="text"
          bind:value={search}
          placeholder="搜索应用 / 厂商 / 标签..."
          class="w-full pl-8 pr-2.5 py-1.5 text-xs rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-sky-500"
        />
      </div>

      <div class="relative">
        <button
          type="button"
          class="px-2 py-1.5 rounded-lg bg-sky-600 hover:bg-sky-500 text-white text-xs font-medium flex items-center gap-1 cursor-pointer"
          onclick={(e) => {
            e.stopPropagation();
            addMenuOpen = !addMenuOpen;
          }}
          title="手动添加应用或导入规则"
        >
          <Icon name="plus" size={14} />
          <span>添加</span>
        </button>

        {#if addMenuOpen}
          <div
            role="menu"
            tabindex="-1"
            onclick={(e) => e.stopPropagation()}
            onkeydown={(e) => e.key === 'Escape' && (addMenuOpen = false)}
            class="absolute right-0 top-9 w-48 rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-xl py-1 z-50 text-xs"
          >
            <button
              type="button"
              class="w-full px-3 py-2 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onAddManualFile();
              }}
            >
              <Icon name="file" size={14} class="text-sky-500" />
              <span>选择 .exe 或 .rule.md</span>
            </button>
            <button
              type="button"
              class="w-full px-3 py-2 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onAddManualDir();
              }}
            >
              <Icon name="folder" size={14} class="text-amber-500" />
              <span>选择配置目录</span>
            </button>
            <div class="my-1 border-t border-[var(--acm-border)]"></div>
            <button
              type="button"
              class="w-full px-3 py-2 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
              onclick={() => {
                addMenuOpen = false;
                onCreateRuleModal();
              }}
            >
              <Icon name="edit" size={14} class="text-emerald-500" />
              <span>手动编写 .rule.md</span>
            </button>
          </div>
        {/if}
      </div>
    </div>

    <!-- 过滤标签 -->
    <div class="flex items-center gap-1 text-[11px]">
      {#each [
        { id: 'all', label: `全部 (${apps.length})` },
        { id: 'installed', label: `已识别 (${apps.filter((a) => a.installed).length})` },
        { id: 'preset', label: `预设 (${apps.filter((a) => a.rule.tier === 'preset').length})` },
      ] as tab}
        <button
          type="button"
          class="px-2 py-0.5 rounded-md transition-colors cursor-pointer {filterMode === tab.id
            ? 'bg-sky-500/15 text-sky-600 dark:text-sky-400 font-medium'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
          onclick={() => (filterMode = tab.id as 'all' | 'installed' | 'preset')}
        >
          {tab.label}
        </button>
      {/each}
    </div>
  </div>

  <!-- 拖入提示区 / 列表 -->
  <div class="flex-1 overflow-y-auto p-2 space-y-1.5 relative">
    {#if isDraggingFile}
      <div
        class="absolute inset-2 rounded-xl border-2 border-dashed border-sky-500 bg-sky-500/10 backdrop-blur-[1px] z-30 flex flex-col items-center justify-center text-center p-4 pointer-events-none"
      >
        <Icon name="plus" size={28} class="text-sky-500 mb-2" />
        <div class="text-sm font-semibold text-sky-600 dark:text-sky-300">释放即可添加应用</div>
        <div class="text-xs text-[var(--acm-muted)] mt-1">
          支持拖入 .exe、配置文件夹或 AppName.rule.md
        </div>
      </div>
    {/if}

    {#each filteredApps as app (app.rule.frontmatter.id)}
      {@const fm = app.rule.frontmatter}
      {@const active = selectedAppId === fm.id}
      <div
        role="button"
        tabindex="0"
        class="group rounded-xl p-2.5 border transition-all cursor-pointer {active
          ? 'border-sky-500/70 bg-sky-500/10 shadow-xs'
          : 'border-transparent hover:border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)]/70'}"
        onclick={() => onSelect(fm.id)}
        onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && onSelect(fm.id)}
        onmouseenter={(e) => handleMouseEnter(app, e)}
        onmouseleave={() => (hoveredApp = null)}
        oncontextmenu={(e) => handleContextMenu(app, e)}
      >
        <div class="flex items-start justify-between gap-2">
          <div class="min-w-0">
            <div class="flex items-center gap-1.5">
              <span
                class="w-2 h-2 rounded-full shrink-0 {app.installed
                  ? 'bg-emerald-500'
                  : 'bg-slate-400/50'}"
                title={app.installed ? '已在本机识别到配置或安装' : '未在本机检测到'}
              ></span>
              <span class="text-sm font-semibold truncate">
                {#if fm.vendor && fm.vendor !== 'Custom' && fm.vendor !== 'Blender Foundation' && fm.vendor !== '自定义'}
                  <span class="text-[var(--acm-muted)] font-normal">[{fm.vendor}]</span>
                {/if}
                {fm.name}
              </span>
            </div>
          </div>

          {#if app.archiveCount > 0}
            <span
              class="shrink-0 text-[10px] font-mono px-1.5 py-0.5 rounded-full bg-sky-500/15 text-sky-600 dark:text-sky-400"
              title={`/repo/ 中共有 ${app.archiveCount} 个备份归档`}
            >
              {app.archiveCount} 备份
            </span>
          {/if}
        </div>

        <!-- 作者/公司, 类型, 添加方式 tag -->
        <div class="flex flex-wrap items-center gap-1 mt-1.5">
          <span
            class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)] border border-[var(--acm-border)]/70"
          >
            {fm.vendor}
          </span>
          <span
            class="text-[10px] px-1.5 py-0.5 rounded bg-indigo-500/10 text-indigo-600 dark:text-indigo-300"
          >
            {fm.category}
          </span>
          <span
            class="text-[10px] px-1.5 py-0.5 rounded {fm.source === 'preset'
              ? 'bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'
              : fm.source === 'ai'
                ? 'bg-purple-500/10 text-purple-600 dark:text-purple-300'
                : 'bg-amber-500/10 text-amber-600 dark:text-amber-400'}"
          >
            {sourceLabel(fm.source)}
          </span>
        </div>

        <div class="flex items-center justify-between text-[11px] text-[var(--acm-muted)] mt-1.5 font-mono">
          <span>{app.installed ? formatBytes(app.totalSizeBytes) : '未检测到'}</span>
          <span>{app.rule.items.length} 项规则</span>
        </div>
      </div>
    {:else}
      <div class="text-center py-10 px-4 text-xs text-[var(--acm-muted)]">
        没有匹配的应用，可点击上方“添加”或直接拖入软件目录 / `.exe` / `.rule.md`。
      </div>
    {/each}
  </div>

  <!-- 底部拖入提示条 -->
  <div
    class="px-3 py-2 border-t border-[var(--acm-border)] text-[11px] text-[var(--acm-muted)] flex items-center justify-between"
  >
    <span>拖入 .exe / 目录 / .rule.md 添加</span>
    <span>右键查/比</span>
  </div>

  <!-- Hover 扫过浮窗：来源、大小、安装时间、改动时间 -->
  {#if hoveredApp && !ctxMenu}
    {@const fm = hoveredApp.rule.frontmatter}
    <div
      style="top: {hoverY}px;"
      class="fixed left-[312px] w-76 rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface)]/95 backdrop-blur-md shadow-2xl p-3 z-50 pointer-events-none text-xs space-y-1.5"
    >
      <div class="flex items-center justify-between border-b border-[var(--acm-border)] pb-1.5">
        <span class="font-semibold text-sm">{fm.name}</span>
        <span
          class="text-[10px] px-1.5 py-0.5 rounded {hoveredApp.installed
            ? 'bg-emerald-500/15 text-emerald-600 dark:text-emerald-400'
            : 'bg-slate-500/15 text-[var(--acm-muted)]'}"
        >
          {hoveredApp.installed ? '已识别' : '未安装'}
        </span>
      </div>

      <div class="grid grid-cols-[64px_1fr] gap-y-1 text-[11px]">
        <span class="text-[var(--acm-muted)]">来源：</span>
        <span class="truncate">{sourceLabel(fm.source)} · {fm.vendor} ({fm.category})</span>

        <span class="text-[var(--acm-muted)]">配置大小：</span>
        <span class="font-mono">
          {formatBytes(hoveredApp.totalSizeBytes)} ({hoveredApp.fileCount} 个文件)
        </span>

        <span class="text-[var(--acm-muted)]">安装时间：</span>
        <span class="font-mono">{formatTime(hoveredApp.installedAt, timeFormat)}</span>

        <span class="text-[var(--acm-muted)]">改动时间：</span>
        <span class="font-mono">{formatTime(hoveredApp.modifiedAt, timeFormat)}</span>
      </div>

      {#if hoveredApp.installPath}
        <div class="pt-1 border-t border-[var(--acm-border)] text-[10px] text-[var(--acm-muted)] break-all font-mono">
          {hoveredApp.installPath}
        </div>
      {/if}
    </div>
  {/if}

  <!-- 右键上下文菜单：查看、比较、编辑规则、快速迁出 -->
  {#if ctxMenu}
    {@const target = ctxMenu.app}
    <div
      role="menu"
      tabindex="-1"
      style="left: {ctxMenu.x}px; top: {ctxMenu.y}px;"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.key === 'Escape' && (ctxMenu = null)}
      class="fixed w-52 rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-2xl py-1.5 z-50 text-xs"
    >
      <div class="px-3 py-1 text-[11px] font-semibold text-[var(--acm-muted)] border-b border-[var(--acm-border)] mb-1 truncate">
        {target.rule.frontmatter.name}
      </div>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onViewRepo(target);
        }}
      >
        <Icon name="archive" size={14} class="text-sky-500" />
        <span>查看 /repo/ 归档 ({target.archiveCount})</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onQuickDiff(target);
        }}
      >
        <Icon name="diff" size={14} class="text-amber-500" />
        <span>与最新归档比较 (Diff)</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onQuickExport(target);
        }}
      >
        <Icon name="upload" size={14} class="text-emerald-500" />
        <span>快速迁出到 /repo/</span>
      </button>
      <button
        type="button"
        class="w-full px-3 py-1.5 text-left hover:bg-[var(--acm-surface-2)] flex items-center gap-2 cursor-pointer"
        onclick={() => {
          ctxMenu = null;
          onEditRule(target);
        }}
      >
        <Icon name="edit" size={14} class="text-indigo-500" />
        <span>查看 / 编辑规则 (.rule.md)</span>
      </button>
      {#if target.rule.tier === 'custom'}
        <div class="my-1 border-t border-[var(--acm-border)]"></div>
        <button
          type="button"
          class="w-full px-3 py-1.5 text-left hover:bg-rose-500/15 text-rose-500 flex items-center gap-2 cursor-pointer"
          onclick={() => {
            ctxMenu = null;
            onDeleteRule(target);
          }}
        >
          <Icon name="trash" size={14} />
          <span>删除自定义规则</span>
        </button>
      {/if}
    </div>
  {/if}
</aside>
