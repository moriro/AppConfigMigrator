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

<div class="fixed inset-0 bg-black/45 z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-4xl h-[82vh] rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl flex flex-col overflow-hidden"
  >
    <div class="h-10 px-4 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="flex items-center gap-2 min-w-0">
        <Icon name="edit" size={14} class="text-[var(--acm-muted)] shrink-0" />
        <span class="font-semibold text-xs truncate">{title}</span>
        {#if filePath}
          <span class="text-[11px] font-mono text-[var(--acm-muted)] truncate">{filePath}</span>
        {/if}
      </div>
      <button
        type="button"
        class="w-6 h-6 rounded flex items-center justify-center hover:bg-[var(--acm-hover)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={14} />
      </button>
    </div>

    <div class="px-4 py-1.5 bg-[var(--acm-surface-2)]/60 border-b border-[var(--acm-border)] text-[11px] text-[var(--acm-muted)]">
      规范：顶部 YAML Frontmatter + `## 说明` + `## AI 提示词` + `## 规则` 内的 ```yaml 块，保存后写入 `rules/custom/`。
    </div>

    <textarea
      bind:value={markdown}
      spellcheck="false"
      class="flex-1 w-full p-4 bg-[var(--acm-bg)] font-mono text-xs leading-5 resize-none focus:outline-none"
    ></textarea>

    {#if errorMsg}
      <div class="px-4 py-2 bg-rose-500/12 text-rose-600 dark:text-rose-400 text-xs border-t border-rose-500/30">
        {errorMsg}
      </div>
    {/if}

    <div class="px-4 py-2.5 border-t border-[var(--acm-border)] flex items-center justify-end gap-2">
      <button
        type="button"
        class="h-7 px-3 rounded text-xs border border-[var(--acm-border-strong)] hover:bg-[var(--acm-hover)] cursor-pointer"
        onclick={onClose}
      >
        取消
      </button>
      <button
        type="button"
        class="h-7 px-3.5 rounded text-xs font-medium bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white cursor-pointer"
        onclick={handleSave}
        disabled={saving}
      >
        {saving ? '保存中...' : '保存规则'}
      </button>
    </div>
  </div>
</div>
