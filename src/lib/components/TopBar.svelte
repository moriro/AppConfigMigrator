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
  class="h-11 shrink-0 flex items-center justify-between px-2.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] select-none z-30"
>
  <div class="flex items-center gap-1.5 relative">
    <!-- 左上角图标主菜单 -->
    <button
      type="button"
      class="flex items-center gap-2 px-2 py-1 rounded-lg hover:bg-[var(--acm-hover)] transition-colors cursor-pointer"
      onclick={(e) => {
        e.stopPropagation();
        menuOpen = !menuOpen;
      }}
      title="Config Migrator 主菜单"
    >
      <span
        class="w-6 h-6 rounded-md bg-[var(--acm-accent)] text-white flex items-center justify-center shadow-xs"
      >
        <Icon name="logo" size={14} />
      </span>
      <span class="font-semibold text-[13px] tracking-tight">Config Migrator</span>
      <span
        class="text-[10px] font-mono px-1.5 py-0.2 rounded bg-[var(--acm-accent-soft)] text-[var(--acm-accent)]"
      >
        ACM
      </span>
      <Icon name="chevron-down" size={12} class="text-[var(--acm-muted)]" />
    </button>

    {#if menuOpen}
      <div
        role="menu"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => e.key === 'Escape' && closeMenu()}
        class="absolute left-0 top-10 w-52 rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl py-1 z-50 text-xs"
      >
        <button
          type="button"
          class="w-full px-3 py-1.5 text-left flex items-center gap-2.5 hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onRefresh();
          }}
        >
          <Icon name="logo" size={14} class="text-[var(--acm-accent)]" />
          <span class="font-medium">Config Migrator</span>
        </button>

        <button
          type="button"
          class="w-full px-3 py-1.5 text-left flex items-center justify-between hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenCommunity();
          }}
        >
          <span class="flex items-center gap-2.5">
            <Icon name="globe" size={14} class="text-indigo-500" />
            <span>社区</span>
          </span>
          <span class="text-[10px] px-1.5 py-0.2 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)]">
            规划中
          </span>
        </button>

        <button
          type="button"
          class="w-full px-3 py-1.5 text-left flex items-center gap-2.5 hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenAbout();
          }}
        >
          <Icon name="info" size={14} class="text-teal-500" />
          <span>关于</span>
        </button>

        <div class="my-1 border-t border-[var(--acm-border)]"></div>

        <button
          type="button"
          class="w-full px-3 py-1.5 text-left flex items-center justify-between hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onToggleTheme();
          }}
        >
          <span class="flex items-center gap-2.5">
            <Icon name={theme === 'dark' ? 'sun' : 'moon'} size={14} class="text-amber-500" />
            <span>明亮 / 黑暗</span>
          </span>
          <span class="text-[11px] text-[var(--acm-muted)]">{theme === 'dark' ? '黑暗' : '明亮'}</span>
        </button>

        <button
          type="button"
          class="w-full px-3 py-1.5 text-left flex items-center gap-2.5 hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => {
            closeMenu();
            onOpenSettings();
          }}
        >
          <Icon name="settings" size={14} class="text-[var(--acm-muted)]" />
          <span>设置</span>
        </button>
      </div>
    {/if}

    <div class="w-px h-4 bg-[var(--acm-border)] mx-0.5"></div>

    <button
      type="button"
      class="w-7 h-7 rounded-md flex items-center justify-center transition-colors cursor-pointer {sidebarOpen
        ? 'bg-[var(--acm-surface-2)] text-[var(--acm-text)] border border-[var(--acm-border)]'
        : 'text-[var(--acm-muted)] hover:bg-[var(--acm-hover)] hover:text-[var(--acm-text)]'}"
      onclick={onToggleSidebar}
      title={sidebarOpen ? '收起应用列表' : '展开应用列表'}
    >
      <Icon name="panel-left" size={15} />
    </button>
  </div>

  <!-- 右侧工具按钮 -->
  <div class="flex items-center gap-1.5">
    <button
      type="button"
      class="h-7 px-2.5 rounded-md text-xs flex items-center gap-1.5 border border-[var(--acm-border)] bg-[var(--acm-surface-2)]/70 hover:bg-[var(--acm-hover)] transition-colors cursor-pointer"
      onclick={onOpenRepoAll}
      title="查看 /repo/ 全部备份归档"
    >
      <Icon name="archive" size={13} class="text-[var(--acm-accent)]" />
      <span class="font-mono text-[11px]">/repo/</span>
    </button>

    <button
      type="button"
      class="w-7 h-7 rounded-md flex items-center justify-center text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-hover)] transition-colors cursor-pointer"
      onclick={onRefresh}
      title="刷新扫描"
    >
      <Icon name="refresh" size={14} class={scanning ? 'animate-spin text-[var(--acm-accent)]' : ''} />
    </button>

    <button
      type="button"
      class="w-7 h-7 rounded-md flex items-center justify-center text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-hover)] transition-colors cursor-pointer"
      onclick={onToggleTheme}
      title="切换明亮 / 黑暗"
    >
      <Icon name={theme === 'dark' ? 'sun' : 'moon'} size={14} />
    </button>

    <button
      type="button"
      class="w-7 h-7 rounded-md flex items-center justify-center text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-hover)] transition-colors cursor-pointer"
      onclick={onOpenSettings}
      title="设置"
    >
      <Icon name="settings" size={14} />
    </button>

    <div class="w-px h-4 bg-[var(--acm-border)] mx-0.5"></div>

    <!-- 右侧 AI 对话窗口切换按钮（纯图标，无文字） -->
    <button
      type="button"
      class="w-7 h-7 rounded-md flex items-center justify-center transition-colors cursor-pointer {aiOpen
        ? 'bg-[var(--acm-accent)] text-white shadow-xs'
        : 'border border-[var(--acm-border)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-hover)]'}"
      onclick={onToggleAi}
      title={aiOpen ? '收起 AI 对话窗口' : '展开 AI 对话窗口'}
      aria-label="切换 AI 对话窗口"
    >
      <Icon name="assistant" size={15} />
    </button>
  </div>
</header>
