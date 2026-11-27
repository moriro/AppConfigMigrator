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

  let messages = $state<ChatMessage[]>([
    {
      role: 'assistant',
      content:
        '你好！我是 ACM 配置迁移 AI 助手。\n我可以结合当前选中应用的 `AppName.rule.md` 规则与提示词，帮你：\n1. 自动识别未知软件的配置文件与注册表路径并生成 `.rule.md`\n2. 解读本地与 `/repo/` 备份的 Diff 差异\n3. 评估跨版本迁入风险（如 Photoshop / AutoCAD / NX2412 / Blender）',
    },
  ]);

  let inputText = $state('');
  let includeAppContext = $state(true);
  let sending = $state(false);
  let applyingIndex = $state<number | null>(null);
  let listEl: HTMLDivElement | undefined = $state();

  function buildExtraContext(): string | null {
    if (!includeAppContext || !selectedApp) return null;
    const lines: string[] = [];
    lines.push(
      `当前应用：${selectedApp.rule.frontmatter.vendor} ${selectedApp.rule.frontmatter.name}（本地识别状态：${selectedApp.installed ? '已安装/有配置' : '未检测到'}）`
    );
    if (inspectedItems.length > 0) {
      lines.push('配置项实时扫描：');
      for (const it of inspectedItems) {
        lines.push(
          `- [${it.item.type}] ${it.item.name} (${it.item.path}): ${it.exists ? `存在, ${formatBytes(it.sizeBytes)}, ${it.fileCount} 文件 / ${it.registryKeyCount} 键` : '本地不存在'}`
        );
      }
    }
    if (diffReport) {
      lines.push(
        `当前对比归档：${diffReport.archiveName}（新增 ${diffReport.addedCount}，减少 ${diffReport.removedCount}，修改 ${diffReport.modifiedCount}）`
      );
      for (const e of diffReport.entries.filter((x) => x.status !== 'unchanged').slice(0, 20)) {
        lines.push(`  · [${e.status}] (${e.kind}) ${e.path}`);
      }
    }
    return lines.join('\n');
  }

  /** Extracts an ACM `AppName.rule.md` block from an AI reply if present. */
  function extractRuleMarkdown(text: string): string | null {
    const mdFence = text.match(/```(?:markdown|md)\s*\n(---[\s\S]*?```yaml[\s\S]*?```[\s\S]*?)```/i);
    if (mdFence && mdFence[1]) {
      return mdFence[1].trim() + '\n';
    }
    // Fallback: raw frontmatter + yaml block directly in response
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
        { role: 'assistant', content: resp.reply || '(模型未返回内容)', timestamp: Date.now() },
      ];
    } catch (e) {
      messages = [
        ...messages,
        {
          role: 'assistant',
          content: `请求失败：${String(e)}\n\n提示：请检查右上角「设置 -> LLM API 与模型」中的协议、Base URL、Model 与 API Key。`,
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
        { role: 'assistant', content: '已将该 `AppName.rule.md` 规则验证并保存至自定义规则库！' },
      ];
    } catch (e) {
      messages = [
        ...messages,
        { role: 'assistant', content: `应用规则失败：${String(e)}` },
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
  class="w-92 shrink-0 border-l border-[var(--acm-border)] bg-[var(--acm-surface)] flex flex-col min-h-0"
>
  <!-- 头部 -->
  <div class="px-3.5 py-2.5 border-b border-[var(--acm-border)] flex items-center justify-between">
    <div class="flex items-center gap-2 min-w-0">
      <span class="text-sky-500 text-sm leading-none shrink-0">✦</span>
      <span class="font-semibold text-xs">AI 迁移助手</span>
      <button
        type="button"
        class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[var(--acm-surface-2)] text-[var(--acm-muted)] hover:text-[var(--acm-text)] truncate max-w-36 cursor-pointer"
        onclick={onOpenSettings}
        title="点击配置 LLM 协议与模型"
      >
        {protocolLabel(llm.protocol)} · {llm.model || '未配置'}
      </button>
    </div>
    <button
      type="button"
      class="p-1 rounded hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] cursor-pointer"
      onclick={onClose}
      title="收起 AI 助手"
    >
      <Icon name="x" size={14} />
    </button>
  </div>

  <!-- 上下文开关与快捷指令 -->
  <div class="px-3 py-2 border-b border-[var(--acm-border)] space-y-2 bg-[var(--acm-surface-2)]/40">
    <div class="flex items-center justify-between text-[11px]">
      <label class="flex items-center gap-1.5 cursor-pointer truncate">
        <input type="checkbox" bind:checked={includeAppContext} class="accent-sky-500" />
        <span class="truncate">
          注入当前上下文：{selectedApp ? selectedApp.rule.frontmatter.name : '未选中应用'}
        </span>
      </label>
      {#if !llm.apiKey}
        <button
          type="button"
          class="text-amber-500 hover:underline shrink-0 cursor-pointer"
          onclick={onOpenSettings}
        >
          去填 API Key
        </button>
      {/if}
    </div>

    <div class="flex flex-wrap gap-1">
      {#each [
        {
          label: '检查迁移风险',
          prompt: '请结合当前应用的规则、提示词和本地扫描状态，告诉我迁出或跨版本迁入时最需要注意哪些风险点？',
        },
        {
          label: '优化当前规则',
          prompt: '请检查当前应用的 AppName.rule.md，补充可能遗漏的配置文件或 Windows 注册表项，并输出完整的 ```markdown 规则文件。',
        },
        {
          label: '解读 Diff',
          prompt: '请帮我分析当前的配置 Diff 差异，哪些改动值得保留，哪些可能是临时缓存？',
        },
        {
          label: '生成新软件规则',
          prompt: '我想给一个新的 Windows 软件创建配置迁移规则，请先询问我软件名称，或直接给出标准 AppName.rule.md 模板。',
        },
      ] as qp}
        <button
          type="button"
          class="text-[10px] px-2 py-1 rounded-md border border-[var(--acm-border)] bg-[var(--acm-surface)] hover:border-sky-500/50 hover:text-sky-500 transition-colors cursor-pointer"
          onclick={() => sendPrompt(qp.prompt)}
          disabled={sending}
        >
          {qp.label}
        </button>
      {/each}
    </div>
  </div>

  <!-- 对话消息列表 -->
  <div bind:this={listEl} class="flex-1 overflow-y-auto p-3 space-y-3 text-xs">
    {#each messages as msg, idx}
      {@const extractedRule = msg.role === 'assistant' ? extractRuleMarkdown(msg.content) : null}
      <div class="flex flex-col {msg.role === 'user' ? 'items-end' : 'items-start'}">
        <div
          class="max-w-[92%] rounded-xl px-3 py-2 whitespace-pre-wrap break-words leading-relaxed {msg.role === 'user'
            ? 'bg-sky-600 text-white'
            : 'bg-[var(--acm-surface-2)] text-[var(--acm-text)] border border-[var(--acm-border)]'}"
        >
          {msg.content}
        </div>
        {#if extractedRule}
          <button
            type="button"
            class="mt-1.5 px-2.5 py-1 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-[11px] font-medium flex items-center gap-1 cursor-pointer"
            onclick={() => handleApplyRule(extractedRule, idx)}
            disabled={applyingIndex === idx}
          >
            <Icon name="plus" size={12} />
            <span>{applyingIndex === idx ? '保存中...' : '一键应用为 .rule.md 规则'}</span>
          </button>
        {/if}
      </div>
    {/each}

    {#if sending}
      <div class="text-[11px] text-[var(--acm-muted)] animate-pulse px-1">AI 正在思考...</div>
    {/if}
  </div>

  <!-- 输入框 -->
  <div class="p-2.5 border-t border-[var(--acm-border)]">
    <div class="flex items-end gap-1.5">
      <textarea
        rows="2"
        bind:value={inputText}
        placeholder="输入问题，例如：帮我生成 VS Code 的 .rule.md 规则..."
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendPrompt();
          }
        }}
        class="flex-1 px-2.5 py-1.5 text-xs rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] resize-none focus:outline-none focus:border-sky-500"
      ></textarea>
      <button
        type="button"
        class="p-2 rounded-lg bg-sky-600 hover:bg-sky-500 text-white disabled:opacity-50 cursor-pointer shrink-0"
        onclick={() => sendPrompt()}
        disabled={sending || !inputText.trim()}
        title="发送 (Enter)"
      >
        <Icon name="send" size={15} />
      </button>
    </div>
  </div>
</aside>
