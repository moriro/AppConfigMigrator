<script lang="ts">
  import Icon from './Icon.svelte';

  interface Props {
    mode: 'about' | 'community';
    onClose: () => void;
  }

  let { mode, onClose }: Props = $props();
</script>

<div class="fixed inset-0 bg-black/50 backdrop-blur-[2px] z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-lg rounded-2xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-2xl overflow-hidden"
  >
    <div class="px-5 py-3.5 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="font-semibold text-sm flex items-center gap-2">
        <Icon name={mode === 'community' ? 'globe' : 'info'} size={17} class="text-sky-500" />
        <span>{mode === 'community' ? '社区规则方案（未来规划）' : '关于 (App) Config Migrator'}</span>
      </div>
      <button
        type="button"
        class="p-1 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={16} />
      </button>
    </div>

    <div class="p-5 text-xs space-y-3 leading-relaxed">
      {#if mode === 'community'}
        <p class="text-[var(--acm-text)]">
          ACM 规则采用开放的单文件 <code class="px-1 py-0.5 rounded bg-[var(--acm-surface-2)]">AppName.rule.md</code> 格式（YAML Frontmatter + 说明 + AI 提示词 + YAML 规则块），天然适配 GitHub 社区共建。
        </p>
        <div class="rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface-2)]/50 p-3.5 space-y-1.5">
          <div class="font-semibold">即将支持的社区能力：</div>
          <ul class="list-disc pl-4 space-y-1 text-[var(--acm-muted)]">
            <li>在线检索与一键订阅社区维护的软件配置规则库</li>
            <li>规则版本更新检测与哈希签名校验</li>
            <li>一键将本地调试好的 <code>.rule.md</code> 投稿至社区仓库</li>
            <li>跨版本配置转换钩子与社区排障提示词共享</li>
          </ul>
        </div>
        <p class="text-[var(--acm-muted)]">
          当前你已可以直接将他人分享的 <code>.rule.md</code> 文件拖入左侧应用列表完成导入。
        </p>
      {:else}
        <div class="flex items-center gap-3">
          <div class="w-11 h-11 rounded-xl bg-gradient-to-br from-sky-500 to-blue-600 text-white flex items-center justify-center">
            <Icon name="logo" size={22} />
          </div>
          <div>
            <div class="text-sm font-bold">(App) Config Migrator (ACM)</div>
            <div class="text-[11px] text-[var(--acm-muted)] font-mono">v0.1.0 · Tauri v2 + Rust + Svelte 5</div>
          </div>
        </div>
        <p class="text-[var(--acm-muted)]">
          一款小巧高性能的桌面应用配置与运行环境备份、对比、迁入、迁出工具。支持预设规则、自动识别、拖入添加、AI 辅助规则生成、UTF-8 ZIP 归档仓库 (`/repo/`) 与文件/注册表内容 Diff。
        </p>
        <div class="rounded-xl border border-[var(--acm-border)] bg-[var(--acm-surface-2)]/50 p-3 font-mono text-[11px] space-y-1">
          <div>规则规范：AppName.rule.md（Frontmatter + Markdown + YAML）</div>
          <div>归档格式：UTF-8 ZIP (manifest.json + files/ + registry/)</div>
          <div>AI 协议：OpenAI Chat / OpenAI Responses / Anthropic</div>
        </div>
      {/if}
    </div>

    <div class="px-5 py-3 border-t border-[var(--acm-border)] flex justify-end">
      <button
        type="button"
        class="px-4 py-1.5 rounded-lg text-xs font-medium bg-sky-600 hover:bg-sky-500 text-white cursor-pointer"
        onclick={onClose}
      >
        关闭
      </button>
    </div>
  </div>
</div>
