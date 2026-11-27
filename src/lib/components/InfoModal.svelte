<script lang="ts">
  import Icon from './Icon.svelte';

  interface Props {
    mode: 'about' | 'community';
    onClose: () => void;
  }

  let { mode, onClose }: Props = $props();
</script>

<div class="fixed inset-0 bg-black/45 z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-md rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl overflow-hidden"
  >
    <div class="h-10 px-4 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="font-semibold text-xs flex items-center gap-2">
        <Icon name={mode === 'community' ? 'globe' : 'info'} size={14} class="text-[var(--acm-muted)]" />
        <span>{mode === 'community' ? '社区规则方案' : '关于 Config Migrator'}</span>
      </div>
      <button
        type="button"
        class="w-6 h-6 rounded flex items-center justify-center hover:bg-[var(--acm-hover)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={14} />
      </button>
    </div>

    <div class="p-4 text-xs space-y-3 leading-relaxed">
      {#if mode === 'community'}
        <p>
          规则采用开放的单文件 <code class="px-1 py-0.5 rounded bg-[var(--acm-surface-2)] font-mono">AppName.rule.md</code> 格式，社区规则库功能处于规划阶段：
        </p>
        <ul class="list-disc pl-4 space-y-1 text-[var(--acm-muted)]">
          <li>在线检索与一键拉取社区维护的应用规则</li>
          <li>规则版本检查与哈希校验</li>
          <li>提交本地自定义规则至社区仓库</li>
        </ul>
        <p class="text-[var(--acm-muted)]">
          当前可直接将他人分享的 `.rule.md` 拖入左侧列表导入。
        </p>
      {:else}
        <div class="flex items-center gap-2.5">
          <div class="w-8 h-8 rounded bg-[var(--acm-text)] text-[var(--acm-surface)] flex items-center justify-center">
            <Icon name="logo" size={16} />
          </div>
          <div>
            <div class="text-sm font-semibold">(App) Config Migrator (ACM)</div>
            <div class="text-[11px] text-[var(--acm-muted)] font-mono">v0.1.0 · Tauri v2 / Rust / Svelte 5</div>
          </div>
        </div>
        <p class="text-[var(--acm-muted)]">
          桌面软件配置与运行环境备份、对比、迁入迁出工具。
        </p>
        <div class="rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] p-2.5 font-mono text-[11px] space-y-1 text-[var(--acm-muted)]">
          <div>规则：AppName.rule.md</div>
          <div>归档：/repo/ UTF-8 ZIP</div>
          <div>协议：OpenAI Chat / Responses / Anthropic</div>
        </div>
      {/if}
    </div>

    <div class="px-4 py-2.5 border-t border-[var(--acm-border)] flex justify-end">
      <button
        type="button"
        class="h-7 px-3.5 rounded text-xs border border-[var(--acm-border-strong)] hover:bg-[var(--acm-hover)] cursor-pointer"
        onclick={onClose}
      >
        关闭
      </button>
    </div>
  </div>
</div>
