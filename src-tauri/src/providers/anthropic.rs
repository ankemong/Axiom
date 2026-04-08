use std::pin::Pin;

use anyhow::{anyhow, Result};
use futures::stream::{self, StreamExt};
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json;

use crate::providers::provider_trait::{
    ChatRequest, ChatStreamEvent, ModelInfo, ModelProvider, ToolDefinition, UsageStats,
};

const ANTHROPIC_API_BASE: &str = "https://api.anthropic.com/v1";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const DEFAULT_MODEL: &str = "claude-3-5-sonnet-20241022";

fn get_available_models() -> Vec<ModelInfo> {
    vec![
        ModelInfo {
            id: "claude-3-5-sonnet-20241022".to_string(),
            name: "Claude 3.5 Sonnet".to_string(),
            max_tokens: 200000,
        },
        ModelInfo {
            id: "claude-3-opus-20240229".to_string(),
            name: "Claude 3 Opus".to_string(),
            max_tokens: 200000,
        },
        ModelInfo {
            id: "claude-3-haiku-20240307".to_string(),
            name: "Claude 3 Haiku".to_string(),
            max_tokens: 200000,
        },
    ]
}

#[derive(Debug, Serialize, Deserialize)]
struct AnthropicMessage {
    role: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_use_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct AnthropicChatRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<AnthropicToolDef>>,
}

#[derive(Debug, Serialize)]
struct AnthropicToolDef {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

// SSE stream events from Anthropic
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnthropicEvent {
    MessageStart {
        message: AnthropicMessageStart,
    },
    ContentBlockStart {
        index: usize,
        content_block: AnthropicContentBlock,
    },
    ContentBlockDelta {
        index: usize,
        delta: AnthropicDelta,
    },
    ContentBlockStop {
        index: usize,
    },
    MessageDelta {
        delta: AnthropicMessageDelta,
        usage: AnthropicUsage,
    },
    MessageStop,
    Ping,
}

#[derive(Debug, Deserialize)]
struct AnthropicMessageStart {
    usage: AnthropicUsage,
}

#[derive(Debug, Deserialize)]
struct AnthropicContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
    name: Option<String>,
    input: Option<serde_json::Value>,
    id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicDelta {
    #[serde(rename = "type")]
    delta_type: Option<String>,
    text: Option<String>,
    partial_json: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicMessageDelta {
    stop_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicUsage {
    input_tokens: Option<u32>,
    output_tokens: Option<u32>,
}

pub struct AnthropicProvider {
    api_key: String,
    model: String,
    client: reqwest::Client,
}

impl AnthropicProvider {
    pub fn new(api_key: String, model: Option<String>) -> Self {
        let client = reqwest::Client::new();
        Self {
            api_key,
            model: model.unwrap_or_else(|| DEFAULT_MODEL.to_string()),
            client,
        }
    }
}

#[async_trait::async_trait]
impl ModelProvider for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }

    fn models(&self) -> &[ModelInfo] {
        static MODELS: once_cell::sync::Lazy<Vec<ModelInfo>> = once_cell::sync::Lazy::new(get_available_models);
        &MODELS
    }

    fn clone_box(&self) -> Box<dyn ModelProvider> {
        Box::new(Self {
            api_key: self.api_key.clone(),
            model: self.model.clone(),
            client: self.client.clone(),
        })
    }

    async fn chat(
        &self,
        request: ChatRequest,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<ChatStreamEvent>> + Send>>> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-api-key",
            HeaderValue::from_str(&self.api_key)?,
        );
        headers.insert(
            "anthropic-version",
            HeaderValue::from_static(ANTHROPIC_VERSION),
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let anthropic_messages: Vec<AnthropicMessage> = request
            .messages
            .iter()
            .filter(|m| m.role != "system")
            .map(|m| AnthropicMessage {
                role: m.role.clone(),
                content: m.content.clone(),
                tool_use_id: m.tool_call_id.clone(),
            })
            .collect();

        if anthropic_messages.is_empty() {
            return Err(anyhow!("No valid messages for Anthropic API"));
        }

        // Convert tool definitions to Anthropic format
        let tools = request.tools.map(|tools| {
            tools.iter().map(|t| AnthropicToolDef {
                name: t.function.name.clone(),
                description: t.function.description.clone(),
                input_schema: t.function.parameters.clone(),
            }).collect()
        });

        let chat_request = AnthropicChatRequest {
            model: self.model.clone(),
            messages: anthropic_messages,
            system: request.system.clone(),
            temperature: request.temperature,
            max_tokens: request.max_tokens.or(Some(4096)),
            stream: true,
            tools,
        };

        let response = self
            .client
            .post(format!("{}/messages", ANTHROPIC_API_BASE))
            .headers(headers)
            .json(&chat_request)
            .send()
            .await
            .map_err(|e| anyhow!("Anthropic request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("Anthropic API error ({}): {}", status, body));
        }

        let event_stream = stream::unfold(
            (response.bytes_stream(), String::new(), 0u32, 0u32, None::<(String, String, String)>),
            |(mut byte_stream, mut buffer, mut input_tokens, mut output_tokens, mut tool_acc)| async move {
                loop {
                    let chunk = match byte_stream.next().await {
                        Some(Ok(b)) => b,
                        Some(Err(e)) => return Some((vec![Err(anyhow!("Stream error: {}", e))], (byte_stream, buffer, input_tokens, output_tokens, tool_acc))),
                        None => {
                            let events = vec![
                                Ok(ChatStreamEvent::ContentEnd),
                                Ok(ChatStreamEvent::Done { usage: UsageStats { input_tokens, output_tokens } }),
                            ];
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

                        if let Ok(event) = serde_json::from_str::<AnthropicEvent>(data) {
                            match event {
                                AnthropicEvent::MessageStart { message } => {
                                    if let Some(tokens) = message.usage.input_tokens { input_tokens = tokens; }
                                    events.push(Ok(ChatStreamEvent::ContentStart));
                                }
                                AnthropicEvent::ContentBlockStart { content_block, .. } => {
                                    if content_block.block_type == "tool_use" {
                                        let id = content_block.id.unwrap_or_default();
                                        let name = content_block.name.unwrap_or_default();
                                        let input = content_block.input.unwrap_or(serde_json::json!({}));
                                        tool_acc = Some((id.clone(), name.clone(), String::new()));
                                        events.push(Ok(ChatStreamEvent::ToolUse {
                                            tool: serde_json::json!({ "id": id, "name": name, "input": input }),
                                        }));
                                    }
                                }
                                AnthropicEvent::ContentBlockDelta { delta, .. } => {
                                    if let Some(text) = delta.text {
                                        events.push(Ok(ChatStreamEvent::ContentDelta { delta: text }));
                                    }
                                    if let Some(partial_json) = delta.partial_json {
                                        if let Some(ref mut acc) = tool_acc { acc.2.push_str(&partial_json); }
                                    }
                                }
                                AnthropicEvent::ContentBlockStop { .. } => {
                                    if let Some((id, name, args_str)) = tool_acc.take() {
                                        let input: serde_json::Value = serde_json::from_str(&args_str).unwrap_or(serde_json::json!({}));
                                        events.push(Ok(ChatStreamEvent::ToolUse {
                                            tool: serde_json::json!({ "id": id, "name": name, "input": input }),
                                        }));
                                    }
                                }
                                AnthropicEvent::MessageDelta { delta: msg_delta, usage } => {
                                    if let Some(tokens) = usage.output_tokens { output_tokens = tokens; }
                                    let _ = msg_delta.stop_reason;
                                }
                                AnthropicEvent::MessageStop => {
                                    events.push(Ok(ChatStreamEvent::ContentEnd));
                                    events.push(Ok(ChatStreamEvent::Done {
                                        usage: UsageStats { input_tokens, output_tokens },
                                    }));
                                }
                                AnthropicEvent::Ping => {}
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
        headers.insert(
            "x-api-key",
            HeaderValue::from_str(&self.api_key)?,
        );
        headers.insert(
            "anthropic-version",
            HeaderValue::from_static(ANTHROPIC_VERSION),
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let request = AnthropicChatRequest {
            model: self.model.clone(),
            messages: vec![AnthropicMessage {
                role: "user".to_string(),
                content: "Hi".to_string(),
                tool_use_id: None,
            }],
            system: None,
            temperature: None,
            max_tokens: Some(10),
            stream: false,
            tools: None,
        };

        let response = self
            .client
            .post(format!("{}/messages", ANTHROPIC_API_BASE))
            .headers(headers)
            .json(&request)
            .send()
            .await;

        Ok(response.is_ok_and(|r| r.status().is_success()))
    }
}
