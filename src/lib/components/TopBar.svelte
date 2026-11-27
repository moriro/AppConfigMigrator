<script lang="ts">
  import Icon from './Icon.svelte';

  interface Props {
    theme: 'light' | 'dark';
    sidebarOpen: boolean;
    aiOpen: boolean;
    scanning: boolean;
    onToggleSidebar: () => void;
    onToggleAi: () => void;
    onToggleTheme: () => void;
    onOpenSettings: () => void;
    onOpenCommunity: () => void;
    onOpenAbout: () => void;
    onRefresh: () => void;
    onOpenRepoAll: () => void;
  }

  let {
    theme,
    sidebarOpen,
    aiOpen,
    scanning,
    onToggleSidebar,
    onToggleAi,
    onToggleTheme,
    onOpenSettings,
    onOpenCommunity,
    onOpenAbout,
    onRefresh,
    onOpenRepoAll,
  }: Props = $props();

  let menuOpen = $state(false);

  function closeMenu() {
    menuOpen = false;
  }
</script>

<svelte:window onclick={() => (menuOpen = false)} />

<header
  class="h-12 shrink-0 flex items-center justify-between px-3 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] select-none z-30"
>
  <div class="flex items-center gap-2 relative">
    <!-- 左上角 ACM 图标与下拉主菜单 -->
    <button
      type="button"
      class="flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-[var(--acm-surface-2)] transition-colors cursor-pointer"
      onclick={(e) => {
        e.stopPropagation();
        menuOpen = !menuOpen;
      }}
      title="ACM 主菜单"
    >
      <span
        class="w-7 h-7 rounded-lg bg-gradient-to-br from-sky-500 to-blue-600 text-white flex items-center justify-center shadow-sm"
      >
        <Icon name="logo" size={16} />
      </span>
      <span class="font-semibold text-sm tracking-tight">Config Migrator</span>
      <span class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-sky-500/15 text-sky-600 dark:text-sky-400">
        ACM
      </span>
      <Icon name="chevron-down" size={13} class="text-[var(--acm-muted)]" />
    </button>

    {#if menuOpen}
      <div
        role="menu"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => e.key === 'Escape' && closeMenu()}
        class="absolute left-0 top-11 w-56 rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-xl py-1.5 z-50"
      >
        <button
          type="button"
          class="w-full px-3 py-2 text-left text-sm flex items-center gap-2.5 hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onRefresh();
          }}
        >
          <Icon name="logo" size={15} class="text-sky-500" />
          <div class="flex-1">
            <div class="font-medium leading-tight">Config Migrator</div>
            <div class="text-[11px] text-[var(--acm-muted)]">刷新扫描应用与仓库</div>
          </div>
        </button>

        <button
          type="button"
          class="w-full px-3 py-2 text-left text-sm flex items-center gap-2.5 hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenCommunity();
          }}
        >
          <Icon name="globe" size={15} class="text-indigo-500" />
          <span class="flex-1">社区</span>
          <span class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
            规划中
          </span>
        </button>

        <button
          type="button"
          class="w-full px-3 py-2 text-left text-sm flex items-center gap-2.5 hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenAbout();
          }}
        >
          <Icon name="info" size={15} class="text-teal-500" />
          <span>关于</span>
        </button>

        <div class="my-1 border-t border-[var(--acm-border)]"></div>

        <button
          type="button"
          class="w-full px-3 py-2 text-left text-sm flex items-center gap-2.5 hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onToggleTheme();
          }}
        >
          <Icon name={theme === 'dark' ? 'sun' : 'moon'} size={15} class="text-amber-500" />
          <span class="flex-1">明亮 / 黑暗</span>
          <span class="text-xs text-[var(--acm-muted)]">{theme === 'dark' ? '黑暗' : '明亮'}</span>
        </button>

        <button
          type="button"
          class="w-full px-3 py-2 text-left text-sm flex items-center gap-2.5 hover:bg-[var(--acm-surface-2)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenSettings();
          }}
        >
          <Icon name="settings" size={15} class="text-[var(--acm-muted)]" />
          <span>设置</span>
        </button>
      </div>
    {/if}

    <button
      type="button"
      class="p-1.5 rounded-lg border border-transparent hover:border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onToggleSidebar}
      title={sidebarOpen ? '收起左侧应用列表' : '展开左侧应用列表'}
    >
      <Icon name="panel-left" size={16} />
    </button>
  </div>

  <!-- 右侧快捷工具栏 -->
  <div class="flex items-center gap-1.5">
    <button
      type="button"
      class="px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] transition-colors cursor-pointer"
      onclick={onOpenRepoAll}
      title="浏览 /repo/ 所有归档备份"
    >
      <Icon name="archive" size={14} class="text-sky-500" />
      <span>/repo/ 仓库</span>
    </button>

    <button
      type="button"
      class="p-1.5 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onRefresh}
      title="重新扫描应用与配置"
    >
      <Icon name="refresh" size={15} class={scanning ? 'animate-spin text-sky-500' : ''} />
    </button>

    <button
      type="button"
      class="p-1.5 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onToggleTheme}
      title="切换明亮 / 黑暗主题"
    >
      <Icon name={theme === 'dark' ? 'sun' : 'moon'} size={15} />
    </button>

    <button
      type="button"
      class="p-1.5 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onOpenSettings}
      title="设置"
    >
      <Icon name="settings" size={15} />
    </button>

    <button
      type="button"
      class="ml-1 p-1.5 rounded-lg flex items-center justify-center transition-colors cursor-pointer {aiOpen
        ? 'bg-sky-600 text-white hover:bg-sky-500'
        : 'border border-[var(--acm-border)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-surface-2)]'}"
      onclick={onToggleAi}
      title="展开/收起右侧 AI 辅助窗口"
      aria-label="切换右侧 AI 辅助窗口"
    >
      <Icon name="sparkles" size={15} />
    </button>
  </div>
</header>
