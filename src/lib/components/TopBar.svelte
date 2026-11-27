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
</script>

<header
  class="h-12 shrink-0 flex items-center justify-between px-3 border-b border-[var(--acm-border)] bg-[var(--acm-surface)] select-none z-30"
>
  <!-- 左侧品牌标识与侧边栏开关（已移除重复下拉菜单） -->
  <div class="flex items-center gap-2">
    <div class="flex items-center gap-2 px-1 py-1">
      <span
        class="w-7 h-7 rounded-lg bg-gradient-to-br from-sky-500 to-blue-600 text-white flex items-center justify-center shadow-sm"
      >
        <Icon name="logo" size={16} />
      </span>
      <span class="font-semibold text-sm tracking-tight">App Config Migrator</span>
      <span class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-sky-500/15 text-sky-600 dark:text-sky-400">
        ACM
      </span>
    </div>

    <button
      type="button"
      class="p-1.5 rounded-lg border border-transparent hover:border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onToggleSidebar}
      title={sidebarOpen ? '收起左侧应用列表' : '展开左侧应用列表'}
    >
      <Icon name="panel-left" size={16} />
    </button>
  </div>

  <!-- 右侧统一操作栏 -->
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
      onclick={onOpenCommunity}
      title="社区规则方案"
    >
      <Icon name="globe" size={15} />
    </button>

    <button
      type="button"
      class="p-1.5 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] transition-colors cursor-pointer"
      onclick={onOpenAbout}
      title="关于 App Config Migrator"
    >
      <Icon name="info" size={15} />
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
      class="ml-1 w-8 h-8 rounded-lg flex items-center justify-center text-base leading-none transition-colors cursor-pointer {aiOpen
        ? 'bg-sky-600 text-white hover:bg-sky-500'
        : 'border border-[var(--acm-border)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] hover:bg-[var(--acm-surface-2)]'}"
      onclick={onToggleAi}
      title="展开/收起右侧 AI 辅助窗口"
      aria-label="切换右侧 AI 辅助窗口"
    >
      ✦
    </button>
  </div>
</header>
