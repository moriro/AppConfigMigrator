<script lang="ts">
  import { untrack } from 'svelte';
  import type { AppSettings, LlmProtocol } from '../types';
  import { api } from '../api';
  import Icon from './Icon.svelte';

  interface Props {
    settings: AppSettings;
    onClose: () => void;
    onSave: (updated: AppSettings) => Promise<void>;
  }

  interface LlmPreset {
    id: string;
    name: string;
    protocol: LlmProtocol;
    baseUrl: string;
    model: string;
    models: string[];
    defaultApiKey?: string;
    hint?: string;
  }

  const LLM_PRESETS: LlmPreset[] = [
    {
      id: 'deepseek',
      name: 'DeepSeek',
      protocol: 'openai_chat',
      baseUrl: 'https://api.deepseek.com/v1',
      model: 'deepseek-chat',
      models: ['deepseek-chat', 'deepseek-reasoner'],
      hint: 'DeepSeek 官方 API（OpenAI 兼容）',
    },
    {
      id: 'gemini',
      name: 'Google Gemini',
      protocol: 'openai_chat',
      baseUrl: 'https://generativelanguage.googleapis.com/v1beta/openai',
      model: 'gemini-2.5-flash',
      models: ['gemini-2.5-flash', 'gemini-2.5-pro', 'gemini-2.0-flash'],
      hint: 'Google AI Studio OpenAI 兼容端点',
    },
    {
      id: 'openai-chat',
      name: 'OpenAI Chat',
      protocol: 'openai_chat',
      baseUrl: 'https://api.openai.com/v1',
      model: 'gpt-4.1-mini',
      models: ['gpt-4.1-mini', 'gpt-4.1', 'gpt-4o-mini'],
    },
    {
      id: 'openai-responses',
      name: 'OpenAI Responses',
      protocol: 'openai_responses',
      baseUrl: 'https://api.openai.com/v1',
      model: 'gpt-4.1',
      models: ['gpt-4.1', 'gpt-4.1-mini', 'o4-mini'],
    },
    {
      id: 'anthropic',
      name: 'Anthropic Claude',
      protocol: 'anthropic',
      baseUrl: 'https://api.anthropic.com',
      model: 'claude-sonnet-4-20250514',
      models: ['claude-sonnet-4-20250514', 'claude-opus-4-20250514', 'claude-3-5-haiku-20241022'],
    },
    {
      id: 'openrouter',
      name: 'OpenRouter',
      protocol: 'openai_chat',
      baseUrl: 'https://openrouter.ai/api/v1',
      model: 'anthropic/claude-sonnet-4',
      models: ['anthropic/claude-sonnet-4', 'google/gemini-2.5-flash', 'deepseek/deepseek-chat-v3-0324'],
    },
    {
      id: 'qwen',
      name: '通义千问 Qwen',
      protocol: 'openai_chat',
      baseUrl: 'https://dashscope.aliyuncs.com/compatible-mode/v1',
      model: 'qwen-plus',
      models: ['qwen-plus', 'qwen-max', 'qwen-turbo'],
    },
    {
      id: 'zhipu',
      name: '智谱 GLM',
      protocol: 'openai_chat',
      baseUrl: 'https://open.bigmodel.cn/api/paas/v4',
      model: 'glm-4-plus',
      models: ['glm-4-plus', 'glm-4-air', 'glm-4-flash'],
    },
    {
      id: 'kimi',
      name: '月之暗面 Kimi',
      protocol: 'openai_chat',
      baseUrl: 'https://api.moonshot.cn/v1',
      model: 'kimi-k2-0711-preview',
      models: ['kimi-k2-0711-preview', 'moonshot-v1-8k', 'moonshot-v1-32k'],
    },
    {
      id: 'ollama',
      name: 'Ollama (本地)',
      protocol: 'openai_chat',
      baseUrl: 'http://127.0.0.1:11434/v1',
      model: 'qwen2.5:14b',
      models: ['qwen2.5:14b', 'deepseek-r1:14b', 'llama3.2'],
      defaultApiKey: 'ollama',
      hint: '本地运行，无需真实 API Key',
    },
  ];

  let { settings, onClose, onSave }: Props = $props();

  let draft = $state<AppSettings>(untrack(() => JSON.parse(JSON.stringify(settings))));
  let activeTab = $state<'llm' | 'general'>('llm');
  let saving = $state(false);
  let testing = $state(false);
  let testMsg = $state<string | null>(null);
  let testOk = $state(false);

  let matchedPreset = $derived(
    LLM_PRESETS.find(
      (p) =>
        p.protocol === draft.llm.protocol &&
        draft.llm.baseUrl.trim().replace(/\/+$/, '') === p.baseUrl
    ) ?? null
  );

  function applyPreset(preset: LlmPreset) {
    draft.llm.protocol = preset.protocol;
    draft.llm.baseUrl = preset.baseUrl;
    draft.llm.model = preset.model;
    if (preset.defaultApiKey && !draft.llm.apiKey.trim()) {
      draft.llm.apiKey = preset.defaultApiKey;
    }
    testMsg = null;
  }

  function applyProtocolDefaults(protocol: LlmProtocol) {
    draft.llm.protocol = protocol;
    if (protocol === 'anthropic') {
      if (!draft.llm.baseUrl || draft.llm.baseUrl.includes('openai.com')) {
        draft.llm.baseUrl = 'https://api.anthropic.com';
      }
      if (!draft.llm.model || draft.llm.model.startsWith('gpt-')) {
        draft.llm.model = 'claude-sonnet-4-20250514';
      }
    } else {
      if (!draft.llm.baseUrl || draft.llm.baseUrl.includes('anthropic.com')) {
        draft.llm.baseUrl = 'https://api.openai.com/v1';
      }
      if (!draft.llm.model || draft.llm.model.startsWith('claude-')) {
        draft.llm.model = 'gpt-4.1-mini';
      }
    }
  }

  async function handleTestConnection() {
    testing = true;
    testMsg = null;
    try {
      const res = await api.testLlmConnection(draft.llm);
      testOk = true;
      testMsg = res;
    } catch (e) {
      testOk = false;
      testMsg = String(e);
    } finally {
      testing = false;
    }
  }

  async function handleSubmit() {
    saving = true;
    try {
      await onSave(draft);
      onClose();
    } finally {
      saving = false;
    }
  }
</script>

<div class="fixed inset-0 bg-black/50 backdrop-blur-[2px] z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-2xl rounded-2xl border border-[var(--acm-border)] bg-[var(--acm-surface)] shadow-2xl overflow-hidden flex flex-col max-h-[88vh]"
  >
    <div class="px-5 py-3.5 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="flex items-center gap-2 font-semibold">
        <Icon name="settings" size={18} class="text-sky-500" />
        <span>设置</span>
      </div>
      <button
        type="button"
        class="p-1 rounded-lg hover:bg-[var(--acm-surface-2)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={16} />
      </button>
    </div>

    <div class="flex flex-1 min-h-0">
      <!-- 左侧导航 -->
      <nav class="w-40 shrink-0 border-r border-[var(--acm-border)] p-2 space-y-1 text-xs">
        <button
          type="button"
          class="w-full px-3 py-2 rounded-lg text-left font-medium cursor-pointer {activeTab === 'llm'
            ? 'bg-sky-500/15 text-sky-600 dark:text-sky-400'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
          onclick={() => (activeTab = 'llm')}
        >
          LLM API 与模型
        </button>
        <button
          type="button"
          class="w-full px-3 py-2 rounded-lg text-left font-medium cursor-pointer {activeTab === 'general'
            ? 'bg-sky-500/15 text-sky-600 dark:text-sky-400'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
          onclick={() => (activeTab = 'general')}
        >
          其他
        </button>
      </nav>

      <!-- 右侧内容 -->
      <div class="flex-1 overflow-y-auto p-5 space-y-4 text-xs">
        {#if activeTab === 'llm'}
          <div class="space-y-3">
            <!-- 快速模板 -->
            <div>
              <div class="font-medium mb-1.5 flex items-center justify-between">
                <span>服务商快速模板</span>
                {#if matchedPreset?.hint}
                  <span class="text-[11px] font-normal text-[var(--acm-muted)]">{matchedPreset.hint}</span>
                {/if}
              </div>
              <div class="flex flex-wrap gap-1.5">
                {#each LLM_PRESETS as preset}
                  <button
                    type="button"
                    class="px-2.5 py-1 rounded-lg border text-[11px] transition-colors cursor-pointer {matchedPreset?.id === preset.id
                      ? 'border-sky-500 bg-sky-500/15 text-sky-600 dark:text-sky-400 font-medium'
                      : 'border-[var(--acm-border)] bg-[var(--acm-bg)] hover:bg-[var(--acm-surface-2)] text-[var(--acm-text)]'}"
                    onclick={() => applyPreset(preset)}
                  >
                    {preset.name}
                  </button>
                {/each}
              </div>
            </div>

            <div>
              <label for="llm-proto" class="block font-medium mb-1">接口协议</label>
              <select
                id="llm-proto"
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-sky-500"
                value={draft.llm.protocol}
                onchange={(e) =>
                  applyProtocolDefaults((e.currentTarget as HTMLSelectElement).value as LlmProtocol)}
              >
                <option value="openai_chat">OpenAI Chat Completions (/chat/completions)</option>
                <option value="openai_responses">OpenAI Responses API (/responses)</option>
                <option value="anthropic">Anthropic Messages API (/v1/messages)</option>
              </select>
            </div>

            <div>
              <label for="llm-url" class="block font-medium mb-1">API Base URL</label>
              <input
                id="llm-url"
                type="text"
                bind:value={draft.llm.baseUrl}
                placeholder="https://api.deepseek.com/v1"
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
              />
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label for="llm-model" class="block font-medium mb-1">模型名称 (Model)</label>
                <input
                  id="llm-model"
                  type="text"
                  bind:value={draft.llm.model}
                  placeholder="deepseek-chat / gemini-2.5-flash"
                  class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
                />
              </div>
              <div>
                <label for="llm-temp" class="block font-medium mb-1">Temperature ({draft.llm.temperature})</label>
                <input
                  id="llm-temp"
                  type="range"
                  min="0"
                  max="1"
                  step="0.1"
                  bind:value={draft.llm.temperature}
                  class="w-full mt-2 accent-sky-500"
                />
              </div>
            </div>

            {#if matchedPreset && matchedPreset.models.length > 0}
              <div class="flex flex-wrap items-center gap-1.5 text-[11px]">
                <span class="text-[var(--acm-muted)]">常用模型：</span>
                {#each matchedPreset.models as m}
                  <button
                    type="button"
                    class="px-2 py-0.5 rounded-md font-mono border cursor-pointer {draft.llm.model === m
                      ? 'border-sky-500/60 bg-sky-500/15 text-sky-600 dark:text-sky-400'
                      : 'border-[var(--acm-border)] text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
                    onclick={() => (draft.llm.model = m)}
                  >
                    {m}
                  </button>
                {/each}
              </div>
            {/if}

            <div>
              <label for="llm-key" class="block font-medium mb-1">API Key</label>
              <input
                id="llm-key"
                type="password"
                bind:value={draft.llm.apiKey}
                placeholder="sk-...（本地 Ollama 可留空）"
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
              />
            </div>

            <div>
              <label for="llm-sys" class="block font-medium mb-1">附加系统提示词（可选）</label>
              <textarea
                id="llm-sys"
                rows="3"
                bind:value={draft.llm.customSystemPrompt}
                placeholder="例如：优先用中文给出精确的 Windows 环境变量路径与注册表键值..."
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-sky-500"
              ></textarea>
            </div>

            <div class="flex items-center gap-3 pt-1">
              <button
                type="button"
                class="px-3 py-1.5 rounded-lg border border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)] font-medium cursor-pointer"
                onclick={handleTestConnection}
                disabled={testing}
              >
                {testing ? '测试中...' : '测试连接'}
              </button>
              {#if testMsg}
                <span class="text-[11px] break-all {testOk ? 'text-emerald-500' : 'text-rose-500'}">
                  {testMsg}
                </span>
              {/if}
            </div>
          </div>
        {:else}
          <div class="space-y-3">
            <div>
              <label for="rules-dir" class="block font-medium mb-1">规则库目录 (.rule.md)</label>
              <input
                id="rules-dir"
                type="text"
                bind:value={draft.rulesDir}
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
              />
            </div>

            <div>
              <label for="def-note" class="block font-medium mb-1">默认迁出备注（可选）</label>
              <input
                id="def-note"
                type="text"
                bind:value={draft.defaultExportNote}
                placeholder="留空则不附带「备注」"
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-sky-500"
              />
            </div>

            <label class="flex items-center gap-2 pt-1 cursor-pointer">
              <input type="checkbox" bind:checked={draft.autoBackupBeforeImport} />
              <span>迁入对比确认栏默认勾选“写入前自动备份当前配置”</span>
            </label>
          </div>
        {/if}
      </div>
    </div>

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
        onclick={handleSubmit}
        disabled={saving}
      >
        {saving ? '保存中...' : '保存设置'}
      </button>
    </div>
  </div>
</div>
