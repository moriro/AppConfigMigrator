<script lang="ts">
  import { untrack } from 'svelte';
  import Icon from './Icon.svelte';

  interface Props {
    title: string;
    initialMarkdown: string;
    filePath?: string;
    onClose: () => void;
    onSave: (markdown: string) => Promise<void>;
  }

  let { title, initialMarkdown, filePath = '', onClose, onSave }: Props = $props();

  let markdown = $state(untrack(() => initialMarkdown));
  let saving = $state(false);
  let errorMsg = $state<string | null>(null);

  async function handleSave() {
    saving = true;
    errorMsg = null;
    try {
      await onSave(markdown);
      onClose();
    } catch (e) {
      errorMsg = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<div class="fixed inset-0 bg-black/50 backdrop-blur-[2px] z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-4xl h-[82vh] rounded-2xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-2xl flex flex-col overflow-hidden"
  >
    <div class="px-5 py-3 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div>
        <div class="font-semibold text-sm flex items-center gap-2">
          <Icon name="edit" size={16} class="text-sky-500" />
          <span>{title}</span>
        </div>
        {#if filePath}
          <div class="text-[11px] font-mono text-[var(--acm-muted)] mt-0.5">{filePath}</div>
        {/if}
      </div>
      <button
        type="button"
        class="p-1 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={16} />
      </button>
    </div>

    <div class="px-5 py-2 bg-[var(--acm-surface-2)]/60 border-b border-[var(--acm-border)] text-[11px] text-[var(--acm-muted)]">
      格式：`AppName.rule.md`（顶部 YAML Frontmatter + `## 说明` + `## AI 提示词` + `## 规则` 内的 ```yaml 块）。保存后将写入 `rules/custom/` 并覆盖同 ID 预设。
    </div>

    <textarea
      bind:value={markdown}
      spellcheck="false"
      class="flex-1 w-full p-4 bg-[var(--acm-bg)] font-mono text-xs leading-5 resize-none focus:outline-none"
    ></textarea>

    {#if errorMsg}
      <div class="px-5 py-2 bg-rose-500/15 text-rose-500 text-xs border-t border-rose-500/30">
        {errorMsg}
      </div>
    {/if}

    <div class="px-5 py-3 border-t border-[var(--acm-border)] flex items-center justify-end gap-2">
      <button
        type="button"
        class="px-3.5 py-1.5 rounded-lg text-xs border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] cursor-pointer"
        onclick={onClose}
      >
        取消
      </button>
      <button
        type="button"
        class="px-4 py-1.5 rounded-lg text-xs font-medium bg-sky-600 hover:bg-sky-500 text-white cursor-pointer"
        onclick={handleSave}
        disabled={saving}
      >
        {saving ? '验证并保存...' : '验证并保存规则'}
      </button>
    </div>
  </div>
</div>
