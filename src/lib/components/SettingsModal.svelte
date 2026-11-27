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
          class="w-full px-3 py-2 rounded-lg text-left font-medium cursor-pointer {activeTab === 'time'
            ? 'bg-sky-500/15 text-sky-600 dark:text-sky-400'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
          onclick={() => (activeTab = 'time')}
        >
          时间格式与时区
        </button>
        <button
          type="button"
          class="w-full px-3 py-2 rounded-lg text-left font-medium cursor-pointer {activeTab === 'general'
            ? 'bg-sky-500/15 text-sky-600 dark:text-sky-400'
            : 'text-[var(--acm-muted)] hover:bg-[var(--acm-surface-2)]'}"
          onclick={() => (activeTab = 'general')}
        >
          其他与目录
        </button>
      </nav>

      <!-- 右侧内容 -->
      <div class="flex-1 overflow-y-auto p-5 space-y-4 text-xs">
        {#if activeTab === 'llm'}
          <div class="space-y-3">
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
                placeholder="https://api.openai.com/v1"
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
                  placeholder="gpt-4.1-mini / claude-sonnet-4-20250514"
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

            <div>
              <label for="llm-key" class="block font-medium mb-1">API Key</label>
              <input
                id="llm-key"
                type="password"
                bind:value={draft.llm.apiKey}
                placeholder="sk-..."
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
        {:else if activeTab === 'time'}
          <div class="space-y-4">
            <div class="p-3 rounded-xl bg-[var(--acm-surface-2)] border border-[var(--acm-border)] space-y-1">
              <div class="text-[11px] text-[var(--acm-muted)]">
                自动识别当前计算机时区：<span class="font-mono font-semibold text-sky-500">{localTz}</span>（24 小时制）
              </div>
              <div class="text-sm font-mono font-semibold">
                实时预览：{formatTime(nowSample, draft.timeFormat)}
              </div>
            </div>

            <div class="space-y-1.5">
              <div class="font-medium">预设时间格式</div>
              {#each TIME_FORMAT_PRESETS as preset}
                <label
                  class="flex items-center justify-between p-2.5 rounded-lg border cursor-pointer {draft.timeFormat === preset.value
                    ? 'border-sky-500 bg-sky-500/10'
                    : 'border-[var(--acm-border)] hover:bg-[var(--acm-surface-2)]'}"
                >
                  <div class="flex items-center gap-2">
                    <input
                      type="radio"
                      name="timeFormat"
                      value={preset.value}
                      checked={draft.timeFormat === preset.value}
                      onchange={() => (draft.timeFormat = preset.value)}
                    />
                    <div>
                      <div class="font-medium">{preset.label}</div>
                      <div class="text-[11px] font-mono text-[var(--acm-muted)]">{preset.value}</div>
                    </div>
                  </div>
                  <span class="font-mono text-[11px] text-sky-600 dark:text-sky-400">
                    {formatTime(nowSample, preset.value)}
                  </span>
                </label>
              {/each}
            </div>

            <div>
              <label for="custom-time-fmt" class="block font-medium mb-1">自定义格式模板</label>
              <input
                id="custom-time-fmt"
                type="text"
                bind:value={draft.timeFormat}
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
              />
              <div class="text-[11px] text-[var(--acm-muted)] mt-1">
                支持占位符：`YYYY` `MM` `DD` `hh` `mm` `ss` `&#123;timezone&#125;`（自动显示 Z0 / E8 / W8 等）。
              </div>
            </div>
          </div>
        {:else}
          <div class="space-y-3">
            <div>
              <label for="repo-dir" class="block font-medium mb-1">/repo/ 归档仓库目录</label>
              <input
                id="repo-dir"
                type="text"
                bind:value={draft.repoDir}
                class="w-full px-3 py-2 rounded-lg border border-[var(--acm-border)] bg-[var(--acm-bg)] font-mono focus:outline-none focus:border-sky-500"
              />
              <div class="text-[11px] text-[var(--acm-muted)] mt-1">
                支持相对路径（默认 `repo`）或绝对路径。归档包以 UTF-8 ZIP 命名：`&#123;AppName&#125; YYYYMMDD hhmmss &#123;timezone&#125;「备注」.zip`。
              </div>
            </div>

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
              <span>执行普通迁入时提示先备份当前配置</span>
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
