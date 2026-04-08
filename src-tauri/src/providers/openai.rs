use std::pin::Pin;

use anyhow::{anyhow, Result};
use futures::stream::{self, StreamExt};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json;

use crate::providers::provider_trait::{
    ChatRequest, ChatStreamEvent, ModelInfo, ModelProvider, ToolDefinition, UsageStats,
};

const OPENAI_API_BASE: &str = "https://api.openai.com/v1";
const DEFAULT_MODEL: &str = "gpt-4o";

fn get_available_models() -> Vec<ModelInfo> {
    vec![
        ModelInfo { id: "gpt-4o".to_string(), name: "GPT-4o".to_string(), max_tokens: 128000 },
        ModelInfo { id: "gpt-4o-mini".to_string(), name: "GPT-4o Mini".to_string(), max_tokens: 128000 },
        ModelInfo { id: "gpt-4-turbo".to_string(), name: "GPT-4 Turbo".to_string(), max_tokens: 128000 },
    ]
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIChatMessage {
    role: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

#[derive(Debug, Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<OpenAIToolDef>>,
}

#[derive(Debug, Serialize)]
struct OpenAIToolDef {
    #[serde(rename = "type")]
    tool_type: String,
    function: OpenAIFunctionDef,
}

#[derive(Debug, Serialize)]
struct OpenAIFunctionDef {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct OpenAIStreamChunk {
    id: Option<String>,
    choices: Vec<OpenAIChoice>,
    usage: Option<OpenAIUsage>,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    delta: Option<OpenAIDelta>,
    finish_reason: Option<String>,
    index: usize,
}

#[derive(Debug, Deserialize)]
struct OpenAIDelta {
    role: Option<String>,
    content: Option<String>,
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OpenAIToolCall {
    id: Option<String>,
    index: Option<usize>,
    function: Option<OpenAIFunction>,
    #[serde(rename = "type")]
    call_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIFunction {
    name: Option<String>,
    arguments: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

pub struct OpenAIProvider {
    api_key: String,
    model: String,
    client: reqwest::Client,
}

impl OpenAIProvider {
    pub fn new(api_key: String, model: Option<String>) -> Self {
        Self { api_key, model: model.unwrap_or_else(|| DEFAULT_MODEL.to_string()), client: reqwest::Client::new() }
    }
}

#[async_trait::async_trait]
impl ModelProvider for OpenAIProvider {
    fn name(&self) -> &str { "openai" }
    fn models(&self) -> &[ModelInfo] {
        static MODELS: once_cell::sync::Lazy<Vec<ModelInfo>> = once_cell::sync::Lazy::new(get_available_models);
        &MODELS
    }
    fn clone_box(&self) -> Box<dyn ModelProvider> {
        Box::new(Self { api_key: self.api_key.clone(), model: self.model.clone(), client: self.client.clone() })
    }

    async fn chat(&self, request: ChatRequest) -> Result<Pin<Box<dyn futures::Stream<Item = Result<ChatStreamEvent>> + Send>>> {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", self.api_key))?);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let openai_messages: Vec<OpenAIChatMessage> = request.messages.iter()
            .map(|m| OpenAIChatMessage {
                role: m.role.clone(),
                content: m.content.clone(),
                tool_call_id: m.tool_call_id.clone(),
                name: m.name.clone(),
            }).collect();

        // Convert tool definitions to OpenAI format
        let tools = request.tools.map(|tools| {
            tools.iter().map(|t| OpenAIToolDef {
                tool_type: t.tool_type.clone(),
                function: OpenAIFunctionDef {
                    name: t.function.name.clone(),
                    description: t.function.description.clone(),
                    parameters: t.function.parameters.clone(),
                },
            }).collect()
        });

        let chat_request = OpenAIChatRequest {
            model: self.model.clone(),
            messages: openai_messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
            stream: true,
            tools,
        };

        let response = self.client.post(format!("{}/chat/completions", OPENAI_API_BASE))
            .headers(headers).json(&chat_request).send().await
            .map_err(|e| anyhow!("OpenAI request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("OpenAI API error ({}): {}", status, body));
        }

        // Use unfold to maintain state across chunks
        let event_stream = stream::unfold(
            (response.bytes_stream(), String::new(), 0u32, 0u32, None::<(String, String, String)>),
            |(mut byte_stream, mut buffer, mut input_tokens, mut output_tokens, mut tool_acc)| async move {
                // Collect all events from this chunk
                loop {
                    let chunk = match byte_stream.next().await {
                        Some(Ok(b)) => b,
                        Some(Err(e)) => return Some((vec![Err(anyhow!("Stream error: {}", e))], (byte_stream, buffer, input_tokens, output_tokens, tool_acc))),
                        None => {
                            let events = vec![Ok(ChatStreamEvent::Done {
                                usage: UsageStats { input_tokens, output_tokens },
                            })];
                            return Some((events, (byte_stream, buffer, input_tokens, output_tokens, tool_acc)));
                        }
                    };

                    let chunk_str = String::from_utf8_lossy(&chunk).to_string();
                    buffer.push_str(&chunk_str);

                    let mut events = Vec::new();
                    let lines: Vec<&str> = buffer.lines().collect();
                    let mut consumed = 0;

                    for (i, line) in lines.iter().enumerate() {
                        let trimmed = line.trim();
                        if trimmed.is_empty() { consumed = i + 1; continue; }
                        if !trimmed.starts_with("data: ") { consumed = i + 1; continue; }
                        let data = &trimmed[6..];
                        if data == "[DONE]" {
                            events.push(Ok(ChatStreamEvent::Done {
                                usage: UsageStats { input_tokens, output_tokens },
                            }));
                            consumed = i + 1;
                            continue;
                        }
                        if let Ok(parsed) = serde_json::from_str::<OpenAIStreamChunk>(data) {
                            if let Some(u) = &parsed.usage {
                                input_tokens = u.prompt_tokens;
                                output_tokens = u.completion_tokens;
                            }
                            for choice in &parsed.choices {
                                if let Some(delta) = &choice.delta {
                                    if let Some(tcs) = &delta.tool_calls {
                                        for tc in tcs {
                                            if let Some(idx) = tc.index {
                                                if idx == 0 && tool_acc.is_none() {
                                                    let id = tc.id.clone().unwrap_or_default();
                                                    let name = tc.function.as_ref().and_then(|f| f.name.clone()).unwrap_or_default();
                                                    tool_acc = Some((id, name, String::new()));
                                                }
                                                if let Some(ref mut acc) = tool_acc {
                                                    if let Some(args) = tc.function.as_ref().and_then(|f| f.arguments.clone()) {
                                                        acc.2.push_str(&args);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if let Some(content) = &delta.content {
                                        if !content.is_empty() {
                                            events.push(Ok(ChatStreamEvent::ContentDelta { delta: content.clone() }));
                                        }
                                    }
                                }
                                if let Some(ref reason) = choice.finish_reason {
                                    if reason == "tool_calls" {
                                        if let Some((id, name, args_str)) = tool_acc.take() {
                                            let input: serde_json::Value = serde_json::from_str(&args_str).unwrap_or(serde_json::json!({}));
                                            events.push(Ok(ChatStreamEvent::ToolUse {
                                                tool: serde_json::json!({ "id": id, "name": name, "input": input }),
                                            }));
                                        }
                                    }
                                }
                            }
                        }
                        consumed = i + 1;
                    }

                    if consumed > 0 && consumed <= lines.len() {
                        let remaining_start = lines.get(consumed).map(|l| buffer.find(l).unwrap_or(buffer.len())).unwrap_or(buffer.len());
                        buffer = buffer[remaining_start..].to_string();
                    }

                    if !events.is_empty() {
                        return Some((events, (byte_stream, buffer, input_tokens, output_tokens, tool_acc)));
                    }
                }
            }
        ).flat_map(|events| stream::iter(events));

        Ok(Box::pin(event_stream))
    }

    async fn validate_config(&self) -> Result<bool> {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", self.api_key))?);
        let response = self.client.get(format!("{}/models", OPENAI_API_BASE)).headers(headers).send().await;
        Ok(response.is_ok_and(|r| r.status().is_success()))
    }
}
