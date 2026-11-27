<script lang="ts">
  import type { AppEntry, ChatMessage, DiffReport, InspectedItem, LlmSettings } from '../types';
  import { api } from '../api';
  import { formatBytes } from '../time';
  import Icon from './Icon.svelte';

  interface Props {
    llm: LlmSettings;
    selectedApp: AppEntry | null;
    inspectedItems: InspectedItem[];
    diffReport: DiffReport | null;
    onClose: () => void;
    onOpenSettings: () => void;
    onApplyRuleMarkdown: (rawMarkdown: string) => Promise<void>;
  }

  let {
    llm,
    selectedApp,
    inspectedItems,
    diffReport,
    onClose,
    onOpenSettings,
    onApplyRuleMarkdown,
  }: Props = $props();

  let messages = $state<ChatMessage[]>([]);
  let inputText = $state('');
  let includeAppContext = $state(true);
  let sending = $state(false);
  let applyingIndex = $state<number | null>(null);
  let listEl: HTMLDivElement | undefined = $state();

  function buildExtraContext(): string | null {
    if (!includeAppContext || !selectedApp) return null;
    const lines: string[] = [];
    lines.push(
      `当前应用：${selectedApp.rule.frontmatter.vendor} ${selectedApp.rule.frontmatter.name}（状态：${selectedApp.installed ? '已识别' : '未检测到'}）`
    );
    if (inspectedItems.length > 0) {
      lines.push('配置项扫描：');
      for (const it of inspectedItems) {
        lines.push(
          `- [${it.item.type}] ${it.item.name} (${it.item.path}): ${it.exists ? `${formatBytes(it.sizeBytes)}, ${it.fileCount} 文件 / ${it.registryKeyCount} 键` : '不存在'}`
        );
      }
    }
    if (diffReport) {
      lines.push(
        `当前对比归档：${diffReport.archiveName}（+${diffReport.addedCount} / -${diffReport.removedCount} / ~${diffReport.modifiedCount}）`
      );
      for (const e of diffReport.entries.filter((x) => x.status !== 'unchanged').slice(0, 20)) {
        lines.push(`  · [${e.status}] (${e.kind}) ${e.path}`);
      }
    }
    return lines.join('\n');
  }

  function extractRuleMarkdown(text: string): string | null {
    const mdFence = text.match(/```(?:markdown|md)\s*\n(---[\s\S]*?```yaml[\s\S]*?```[\s\S]*?)```/i);
    if (mdFence && mdFence[1]) {
      return mdFence[1].trim() + '\n';
    }
    const rawIdx = text.indexOf('---\nid:');
    if (rawIdx !== -1 && text.includes('```yaml')) {
      return text.slice(rawIdx).trim() + '\n';
    }
    return null;
  }

  async function sendPrompt(customPrompt?: string) {
    const content = (customPrompt ?? inputText).trim();
    if (!content || sending) return;
    if (!customPrompt) inputText = '';

    messages = [...messages, { role: 'user', content, timestamp: Date.now() }];
    sending = true;
    scrollToBottom();

    try {
      const resp = await api.aiChat({
        messages: messages.map((m) => ({ role: m.role, content: m.content })),
        appContextMarkdown:
          includeAppContext && selectedApp ? selectedApp.rule.rawMarkdown : null,
        extraContext: buildExtraContext(),
      });
      messages = [
        ...messages,
        { role: 'assistant', content: resp.reply || '(无返回内容)', timestamp: Date.now() },
      ];
    } catch (e) {
      messages = [
        ...messages,
        {
          role: 'assistant',
          content: `请求失败：${String(e)}`,
          timestamp: Date.now(),
        },
      ];
    } finally {
      sending = false;
      scrollToBottom();
    }
  }

  function scrollToBottom() {
    requestAnimationFrame(() => {
      if (listEl) listEl.scrollTop = listEl.scrollHeight;
    });
  }

  async function handleApplyRule(raw: string, idx: number) {
    applyingIndex = idx;
    try {
      await onApplyRuleMarkdown(raw);
      messages = [
        ...messages,
        { role: 'assistant', content: '已验证并保存至 rules/custom/。' },
      ];
    } catch (e) {
      messages = [
        ...messages,
        { role: 'assistant', content: `保存规则失败：${String(e)}` },
      ];
    } finally {
      applyingIndex = null;
      scrollToBottom();
    }
  }

  function protocolLabel(p: string): string {
    if (p === 'anthropic') return 'Anthropic';
    if (p === 'openai_responses') return 'Responses';
    return 'OpenAI';
  }
</script>

<aside
  class="w-84 shrink-0 border-l border-[var(--acm-border)] bg-[var(--acm-surface)] flex flex-col min-h-0"
>
  <div class="h-10 px-3 border-b border-[var(--acm-border)] flex items-center justify-between">
    <div class="flex items-center gap-2 min-w-0">
      <Icon name="assistant" size={14} class="text-[var(--acm-muted)] shrink-0" />
      <button
        type="button"
        class="text-[11px] font-mono text-[var(--acm-muted)] hover:text-[var(--acm-text)] truncate cursor-pointer"
        onclick={onOpenSettings}
        title="配置 LLM API 与模型"
      >
        {protocolLabel(llm.protocol)} / {llm.model || '未配置模型'}
      </button>
    </div>
    <div class="flex items-center gap-1">
      {#if messages.length > 0}
        <button
          type="button"
          class="px-1.5 py-0.5 rounded text-[11px] text-[var(--acm-muted)] hover:bg-[var(--acm-hover)] cursor-pointer"
          onclick={() => (messages = [])}
        >
          清空
        </button>
      {/if}
      <button
        type="button"
        class="w-6 h-6 rounded flex items-center justify-center hover:bg-[var(--acm-hover)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
        title="关闭"
      >
        <Icon name="x" size={14} />
      </button>
    </div>
  </div>

  <div class="px-3 py-1.5 border-b border-[var(--acm-border)] bg-[var(--acm-surface-2)]/50 flex items-center justify-between text-[11px]">
    <label class="flex items-center gap-1.5 cursor-pointer truncate text-[var(--acm-muted)]">
      <input type="checkbox" bind:checked={includeAppContext} class="accent-[var(--acm-accent)]" />
      <span class="truncate">
        附带上下文：{selectedApp ? selectedApp.rule.frontmatter.name : '无'}
      </span>
    </label>
    {#if !llm.apiKey}
      <button
        type="button"
        class="text-[var(--acm-accent)] hover:underline shrink-0 cursor-pointer"
        onclick={onOpenSettings}
      >
        配置 Key
      </button>
    {/if}
  </div>

  <div bind:this={listEl} class="flex-1 overflow-y-auto p-3 space-y-2.5 text-xs">
    {#if messages.length === 0}
      <div class="py-6 space-y-3 text-[var(--acm-muted)]">
        <div class="text-[11px] leading-relaxed">
          可协助识别软件配置/注册表路径、解读 Diff 差异或生成标准 `AppName.rule.md`。
        </div>
        <div class="space-y-1">
          {#each [
            {
              label: '分析当前应用迁移注意事项',
              prompt: '结合当前应用的规则、提示词和扫描状态，简明列出迁出或跨版本迁入需要注意的风险点。',
            },
            {
              label: '补全当前应用的 .rule.md 规则',
              prompt: '检查当前应用的 AppName.rule.md，补充可能遗漏的配置路径或注册表项，并输出完整的 ```markdown 规则文件。',
            },
            {
              label: '解读当前 Diff 差异',
              prompt: '分析当前 Diff 差异，指出哪些变更属于有效用户配置、哪些属于缓存或临时文件。',
            },
          ] as qp}
            <button
              type="button"
              class="w-full text-left px-2.5 py-1.5 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)]/60 hover:bg-[var(--acm-hover)] text-[11px] text-[var(--acm-text)] cursor-pointer"
              onclick={() => sendPrompt(qp.prompt)}
              disabled={sending}
            >
              {qp.label}
            </button>
          {/each}
        </div>
      </div>
    {:else}
      {#each messages as msg, idx}
        {@const extractedRule = msg.role === 'assistant' ? extractRuleMarkdown(msg.content) : null}
        <div class="flex flex-col {msg.role === 'user' ? 'items-end' : 'items-start'}">
          <div
            class="max-w-[94%] rounded-md px-2.5 py-2 whitespace-pre-wrap break-words leading-relaxed {msg.role === 'user'
              ? 'bg-[var(--acm-accent)] text-white'
              : 'bg-[var(--acm-surface-2)] text-[var(--acm-text)] border border-[var(--acm-border)]'}"
          >
            {msg.content}
          </div>
          {#if extractedRule}
            <button
              type="button"
              class="mt-1 px-2 py-1 rounded border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] hover:bg-[var(--acm-hover)] text-[11px] font-medium flex items-center gap-1 cursor-pointer"
              onclick={() => handleApplyRule(extractedRule, idx)}
              disabled={applyingIndex === idx}
            >
              <Icon name="check" size={12} />
              <span>{applyingIndex === idx ? '保存中...' : '应用为 .rule.md 规则'}</span>
            </button>
          {/if}
        </div>
      {/each}
    {/if}

    {#if sending}
      <div class="text-[11px] text-[var(--acm-muted)]">正在响应...</div>
    {/if}
  </div>

  <div class="p-2 border-t border-[var(--acm-border)]">
    <div class="flex items-end gap-1.5">
      <textarea
        rows="2"
        bind:value={inputText}
        placeholder="输入问题或指令 (Enter 发送)..."
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendPrompt();
          }
        }}
        class="flex-1 px-2.5 py-1.5 text-xs rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] resize-none focus:outline-none focus:border-[var(--acm-accent)]"
      ></textarea>
      <button
        type="button"
        class="h-8 w-8 rounded bg-[var(--acm-accent)] hover:bg-[var(--acm-accent-hover)] text-white disabled:opacity-45 cursor-pointer shrink-0 flex items-center justify-center"
        onclick={() => sendPrompt()}
        disabled={sending || !inputText.trim()}
        title="发送"
      >
        <Icon name="send" size={14} />
      </button>
    </div>
  </div>
</aside>
