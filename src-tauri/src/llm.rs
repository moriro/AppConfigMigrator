use crate::models::{AiChatRequest, AiChatResponse, LlmSettings};
use serde_json::{json, Value};
use std::time::Duration;

fn build_system_prompt(settings: &LlmSettings, req: &AiChatRequest) -> String {
    let mut parts = vec![
        "你是 App Config Migrator (ACM) 内置的桌面配置迁移 AI 助手。".to_string(),
        "你的职责：协助用户识别软件配置文件与 Windows 注册表路径、解读 Diff 差异、评估跨版本迁移风险，并在需要时直接输出符合 ACM 规范的完整 `AppName.rule.md`（包含 YAML Frontmatter、`## 说明`、`## AI 提示词` 和 `## 规则` 中的 ```yaml 代码块）。".to_string(),
        "当输出可供一键应用的完整规则时，请将完整规则包裹在 ```markdown 规则块中，方便前端一键识别并保存。".to_string(),
    ];

    if !settings.custom_system_prompt.trim().is_empty() {
        parts.push(settings.custom_system_prompt.trim().to_string());
    }

    if let Some(ref rule_md) = req.app_context_markdown {
        if !rule_md.trim().is_empty() {
            parts.push(format!("### 当前选中应用的规则上下文 (`AppName.rule.md`)\n{}", rule_md));
        }
    }

    if let Some(ref extra) = req.extra_context {
        if !extra.trim().is_empty() {
            parts.push(format!("### 本地扫描 / 差异状态摘要\n{}", extra));
        }
    }

    parts.join("\n\n")
}

pub async fn send_ai_chat(
    settings: &LlmSettings,
    req: &AiChatRequest,
) -> Result<AiChatResponse, String> {
    let is_local = settings.base_url.contains("127.0.0.1") || settings.base_url.contains("localhost");
    if settings.api_key.trim().is_empty() && !is_local {
        return Err("请先在「设置 -> LLM API」中填写 API Key".to_string());
    }
    if settings.base_url.trim().is_empty() || settings.model.trim().is_empty() {
        return Err("请先在「设置 -> LLM API」中填写 Base URL 与模型名称".to_string());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {}", e))?;

    let system_prompt = build_system_prompt(settings, req);
    let base = settings.base_url.trim().trim_end_matches('/');

    match settings.protocol.as_str() {
        "anthropic" => call_anthropic(&client, base, settings, &system_prompt, req).await,
        "openai_responses" => {
            call_openai_responses(&client, base, settings, &system_prompt, req).await
        }
        _ => call_openai_chat(&client, base, settings, &system_prompt, req).await,
    }
}

async fn call_openai_chat(
    client: &reqwest::Client,
    base: &str,
    settings: &LlmSettings,
    system_prompt: &str,
    req: &AiChatRequest,
) -> Result<AiChatResponse, String> {
    let url = if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{}/chat/completions", base)
    };

    let mut msgs = vec![json!({ "role": "system", "content": system_prompt })];
    for m in &req.messages {
        msgs.push(json!({ "role": m.role, "content": m.content }));
    }

    let body = json!({
        "model": settings.model,
        "temperature": settings.temperature,
        "messages": msgs
    });

    let resp = client
        .post(&url)
        .bearer_auth(&settings.api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("请求 OpenAI Chat 接口失败: {}", e))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("LLM 接口返回错误 ({}): {}", status, text));
    }

    let v: Value = serde_json::from_str(&text)
        .map_err(|e| format!("解析响应 JSON 失败: {} | 原始响应: {}", e, text))?;
    let reply = v["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    Ok(AiChatResponse {
        reply,
        model: settings.model.clone(),
        protocol: "openai_chat".to_string(),
    })
}

async fn call_openai_responses(
    client: &reqwest::Client,
    base: &str,
    settings: &LlmSettings,
    system_prompt: &str,
    req: &AiChatRequest,
) -> Result<AiChatResponse, String> {
    let url = if base.ends_with("/responses") {
        base.to_string()
    } else {
        format!("{}/responses", base)
    };

    let input: Vec<Value> = req
        .messages
        .iter()
        .map(|m| {
            json!({
                "role": m.role,
                "content": [{ "type": "input_text", "text": m.content }]
            })
        })
        .collect();

    let body = json!({
        "model": settings.model,
        "instructions": system_prompt,
        "input": input,
        "temperature": settings.temperature
    });

    let resp = client
        .post(&url)
        .bearer_auth(&settings.api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("请求 OpenAI Responses 接口失败: {}", e))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Responses 接口返回错误 ({}): {}", status, text));
    }

    let v: Value = serde_json::from_str(&text)
        .map_err(|e| format!("解析 Responses JSON 失败: {} | 原始响应: {}", e, text))?;

    let reply = if let Some(ot) = v["output_text"].as_str() {
        ot.to_string()
    } else if let Some(arr) = v["output"].as_array() {
        let mut collected = Vec::new();
        for item in arr {
            if let Some(contents) = item["content"].as_array() {
                for c in contents {
                    if let Some(t) = c["text"].as_str() {
                        collected.push(t.to_string());
                    }
                }
            }
        }
        collected.join("\n")
    } else {
        String::new()
    };

    Ok(AiChatResponse {
        reply,
        model: settings.model.clone(),
        protocol: "openai_responses".to_string(),
    })
}

async fn call_anthropic(
    client: &reqwest::Client,
    base: &str,
    settings: &LlmSettings,
    system_prompt: &str,
    req: &AiChatRequest,
) -> Result<AiChatResponse, String> {
    let url = if base.ends_with("/messages") {
        base.to_string()
    } else if base.ends_with("/v1") {
        format!("{}/messages", base)
    } else {
        format!("{}/v1/messages", base)
    };

    let msgs: Vec<Value> = req
        .messages
        .iter()
        .map(|m| {
            let role = if m.role == "assistant" {
                "assistant"
            } else {
                "user"
            };
            json!({ "role": role, "content": m.content })
        })
        .collect();

    let body = json!({
        "model": settings.model,
        "max_tokens": 4096,
        "temperature": settings.temperature,
        "system": system_prompt,
        "messages": msgs
    });

    let resp = client
        .post(&url)
        .header("x-api-key", &settings.api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("请求 Anthropic 接口失败: {}", e))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Anthropic 接口返回错误 ({}): {}", status, text));
    }

    let v: Value = serde_json::from_str(&text)
        .map_err(|e| format!("解析 Anthropic JSON 失败: {} | 原始响应: {}", e, text))?;

    let mut out = Vec::new();
    if let Some(arr) = v["content"].as_array() {
        for block in arr {
            if let Some(t) = block["text"].as_str() {
                out.push(t.to_string());
            }
        }
    }

    Ok(AiChatResponse {
        reply: out.join("\n"),
        model: settings.model.clone(),
        protocol: "anthropic".to_string(),
    })
}
