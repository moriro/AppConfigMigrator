<script lang="ts">
  import { untrack } from 'svelte';
  import type { AppSettings, LlmProtocol } from '../types';
  import { api } from '../api';
  import { formatTime, getLocalTimezoneCode, TIME_FORMAT_PRESETS } from '../time';
  import Icon from './Icon.svelte';

  interface Props {
    settings: AppSettings;
    onClose: () => void;
    onSave: (updated: AppSettings) => Promise<void>;
  }

  let { settings, onClose, onSave }: Props = $props();

  let draft = $state<AppSettings>(untrack(() => JSON.parse(JSON.stringify(settings))));
  let activeTab = $state<'llm' | 'time' | 'general'>('llm');
  let saving = $state(false);
  let testing = $state(false);
  let testMsg = $state<string | null>(null);
  let testOk = $state(false);

  const nowSample = Date.now();
  const localTz = getLocalTimezoneCode();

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

<div class="fixed inset-0 bg-black/45 z-50 flex items-center justify-center p-4">
  <div
    class="w-full max-w-2xl rounded-lg border border-[var(--acm-border-strong)] bg-[var(--acm-surface)] shadow-xl overflow-hidden flex flex-col max-h-[86vh]"
  >
    <div class="h-10 px-4 border-b border-[var(--acm-border)] flex items-center justify-between">
      <div class="flex items-center gap-2 font-semibold text-xs">
        <Icon name="settings" size={14} class="text-[var(--acm-muted)]" />
        <span>设置</span>
      </div>
      <button
        type="button"
        class="w-6 h-6 rounded flex items-center justify-center hover:bg-[var(--acm-hover)] text-[var(--acm-muted)] cursor-pointer"
        onclick={onClose}
      >
        <Icon name="x" size={14} />
      </button>
    </div>

    <div class="flex flex-1 min-h-0">
      <nav class="w-38 shrink-0 border-r border-[var(--acm-border)] p-2 space-y-0.5 text-xs bg-[var(--acm-surface-2)]/50">
        <button
          type="button"
          class="w-full px-2.5 py-1.5 rounded text-left cursor-pointer {activeTab === 'llm'
            ? 'bg-[var(--acm-hover)] text-[var(--acm-text)] font-medium'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]/60'}"
          onclick={() => (activeTab = 'llm')}
        >
          LLM API 与模型
        </button>
        <button
          type="button"
          class="w-full px-2.5 py-1.5 rounded text-left cursor-pointer {activeTab === 'time'
            ? 'bg-[var(--acm-hover)] text-[var(--acm-text)] font-medium'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]/60'}"
          onclick={() => (activeTab = 'time')}
        >
          时间格式
        </button>
        <button
          type="button"
          class="w-full px-2.5 py-1.5 rounded text-left cursor-pointer {activeTab === 'general'
            ? 'bg-[var(--acm-hover)] text-[var(--acm-text)] font-medium'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-hover)]/60'}"
          onclick={() => (activeTab = 'general')}
        >
          其他与目录
        </button>
      </nav>

      <div class="flex-1 overflow-y-auto p-4 space-y-3.5 text-xs">
        {#if activeTab === 'llm'}
          <div class="space-y-3">
            <div>
              <label for="llm-proto" class="block font-medium mb-1">接口协议</label>
              <select
                id="llm-proto"
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-[var(--acm-accent)]"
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
              <label for="llm-url" class="block font-medium mb-1">Base URL</label>
              <input
                id="llm-url"
                type="text"
                bind:value={draft.llm.baseUrl}
                placeholder="https://api.openai.com/v1"
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
              />
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label for="llm-model" class="block font-medium mb-1">模型 (Model)</label>
                <input
                  id="llm-model"
                  type="text"
                  bind:value={draft.llm.model}
                  placeholder="gpt-4.1-mini"
                  class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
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
                  class="w-full mt-2 accent-[var(--acm-accent)]"
                />
              </div>
            </div>

            <div>
              <label for="llm-key" class="block font-medium mb-1">API Key</label>
              <input
                id="llm-key"
                type="password"
                bind:value={draft.llm.apiKey}
                placeholder="sk-..."
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
              />
            </div>

            <div>
              <label for="llm-sys" class="block font-medium mb-1">附加系统提示词（可选）</label>
              <textarea
                id="llm-sys"
                rows="3"
                bind:value={draft.llm.customSystemPrompt}
                class="w-full p-2 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-[var(--acm-accent)]"
              ></textarea>
            </div>

            <div class="flex items-center gap-3 pt-1">
              <button
                type="button"
                class="h-7 px-3 rounded border border-[var(--acm-border-strong)] hover:bg-[var(--acm-hover)] cursor-pointer"
                onclick={handleTestConnection}
                disabled={testing}
              >
                {testing ? '测试中...' : '测试连接'}
              </button>
              {#if testMsg}
                <span class="text-[11px] break-all {testOk ? 'text-emerald-600 dark:text-emerald-400' : 'text-rose-600 dark:text-rose-400'}">
                  {testMsg}
                </span>
              {/if}
            </div>
          </div>
        {:else if activeTab === 'time'}
          <div class="space-y-3.5">
            <div class="p-3 rounded border border-[var(--acm-border)] bg-[var(--acm-surface-2)] space-y-1">
              <div class="text-[11px] text-[var(--acm-muted)]">
                本机时区识别：<span class="font-mono font-semibold text-[var(--acm-text)]">{localTz}</span>（24 小时制）
              </div>
              <div class="text-sm font-mono tabular-nums">
                {formatTime(nowSample, draft.timeFormat)}
              </div>
            </div>

            <div class="space-y-1">
              <div class="font-medium mb-1">预设格式</div>
              {#each TIME_FORMAT_PRESETS as preset}
                <label
                  class="flex items-center justify-between px-2.5 py-2 rounded border cursor-pointer {draft.timeFormat === preset.value
                    ? 'border-[var(--acm-accent)] bg-[var(--acm-accent-soft)]'
                    : 'border-[var(--acm-border)] hover:bg-[var(--acm-hover)]/60'}"
                >
                  <div class="flex items-center gap-2">
                    <input
                      type="radio"
                      name="timeFormat"
                      value={preset.value}
                      checked={draft.timeFormat === preset.value}
                      onchange={() => (draft.timeFormat = preset.value)}
                      class="accent-[var(--acm-accent)]"
                    />
                    <div>
                      <div class="font-medium">{preset.label}</div>
                      <div class="text-[11px] font-mono text-[var(--acm-muted)]">{preset.value}</div>
                    </div>
                  </div>
                  <span class="font-mono text-[11px] tabular-nums text-[var(--acm-muted)]">
                    {formatTime(nowSample, preset.value)}
                  </span>
                </label>
              {/each}
            </div>

            <div>
              <label for="custom-time-fmt" class="block font-medium mb-1">自定义格式</label>
              <input
                id="custom-time-fmt"
                type="text"
                bind:value={draft.timeFormat}
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
              />
              <div class="text-[11px] text-[var(--acm-muted)] mt-1">
                占位符：`YYYY` `MM` `DD` `hh` `mm` `ss` `&#123;timezone&#125;`（显示 Z0 / E8 / W8 等）。
              </div>
            </div>
          </div>
        {:else}
          <div class="space-y-3">
            <div>
              <label for="repo-dir" class="block font-medium mb-1">/repo/ 备份归档目录</label>
              <input
                id="repo-dir"
                type="text"
                bind:value={draft.repoDir}
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
              />
              <div class="text-[11px] text-[var(--acm-muted)] mt-1">
                默认 `repo`，归档包命名：`&#123;AppName&#125; YYYYMMDD hhmmss &#123;timezone&#125;「备注」.zip`。
              </div>
            </div>

            <div>
              <label for="rules-dir" class="block font-medium mb-1">规则库目录 (.rule.md)</label>
              <input
                id="rules-dir"
                type="text"
                bind:value={draft.rulesDir}
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-[var(--acm-accent)]"
              />
            </div>

            <div>
              <label for="def-note" class="block font-medium mb-1">默认迁出备注</label>
              <input
                id="def-note"
                type="text"
                bind:value={draft.defaultExportNote}
                placeholder="留空则不附带「备注」"
                class="w-full h-8 px-2.5 rounded border border-[var(--acm-border)] bg-[var(--acm-bg)] focus:outline-none focus:border-[var(--acm-accent)]"
              />
            </div>

            <label class="flex items-center gap-2 pt-1 cursor-pointer">
              <input type="checkbox" bind:checked={draft.autoBackupBeforeImport} class="accent-[var(--acm-accent)]" />
              <span>迁入对比确认栏默认勾选“写入前自动备份当前配置”</span>
            </label>
          </div>
        {/if}
      </div>
    </div>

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
        onclick={handleSubmit}
        disabled={saving}
      >
        {saving ? '保存中...' : '保存'}
      </button>
    </div>
  </div>
</div>
