//! Ollama HTTP client, system prompt with tool schema, agent loop, and JSON tool-call parser.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::SecretaryError;
use crate::storage::FileStorage;
use crate::tools::{execute_tool, ToolCall};
use crate::types::Message;

const MODEL: &str = "qwen3:8b";
const OLLAMA_URL: &str = "http://localhost:11434/api/chat";
const MAX_STEPS: usize = 5;

/// System prompt containing the tool schema.
fn system_prompt() -> String {
    r#"You are a helpful personal secretary. You have access to the following tools:

When you need to use a tool, respond with ONLY a JSON object (no other text) in the following format:

{"tool": "GetCurrentTime"}
{"tool": "AddNote", "content": "<note content>"}
{"tool": "ListNotes"}
{"tool": "AddTodo", "title": "<title>", "due": "<YYYY-MM-DD or omit>"}
{"tool": "ListTodos"}
{"tool": "CompleteTodo", "id": <number>}

After receiving tool results, provide a helpful natural language response.
If no tool is needed, respond normally.
"#
    .to_string()
}

/// Request body sent to Ollama `/api/chat`.
#[derive(Debug, Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
}

/// A single message in the Ollama API format.
#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaMessage {
    role: String,
    content: String,
}

/// Response body from Ollama `/api/chat`.
#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: OllamaMessage,
}

/// Parse a tool call from a raw string produced by the LLM.
///
/// - Returns `Ok(Some(ToolCall))` if a valid tool JSON is found.
/// - Returns `Ok(None)` if no JSON tool block is detected.
/// - Returns `Err(SecretaryError::InvalidToolCall)` if JSON is found but malformed/unknown.
pub fn parse_tool_call(raw: &str) -> Result<Option<ToolCall>, SecretaryError> {
    // Try to find a JSON object within the raw string (handles embedded JSON in prose)
    let json_str = extract_json_object(raw);

    let json_str = match json_str {
        Some(s) => s,
        None => return Ok(None),
    };

    // Parse the extracted JSON
    let value: Value = serde_json::from_str(&json_str).map_err(|_| SecretaryError::InvalidToolCall)?;

    // Must have a "tool" field to be a tool call
    let tool_name = match value.get("tool").and_then(|v| v.as_str()) {
        Some(name) => name.to_string(),
        None => return Ok(None),
    };

    let tool_call = match tool_name.as_str() {
        "GetCurrentTime" => ToolCall::GetCurrentTime,

        "AddNote" => {
            let content = value
                .get("content")
                .and_then(|v| v.as_str())
                .ok_or(SecretaryError::InvalidToolCall)?
                .to_string();
            ToolCall::AddNote { content }
        }

        "ListNotes" => ToolCall::ListNotes,

        "AddTodo" => {
            let title = value
                .get("title")
                .and_then(|v| v.as_str())
                .ok_or(SecretaryError::InvalidToolCall)?
                .to_string();
            let due = value
                .get("due")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            ToolCall::AddTodo { title, due }
        }

        "ListTodos" => ToolCall::ListTodos,

        "CompleteTodo" => {
            let id = value
                .get("id")
                .and_then(|v| v.as_u64())
                .ok_or(SecretaryError::InvalidToolCall)? as u32;
            ToolCall::CompleteTodo { id }
        }

        _ => return Err(SecretaryError::InvalidToolCall),
    };

    Ok(Some(tool_call))
}

/// Extract the first JSON object `{...}` from a string, handling nesting.
fn extract_json_object(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut start = None;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escape_next = false;

    for (i, &b) in bytes.iter().enumerate() {
        if escape_next {
            escape_next = false;
            continue;
        }
        if in_string {
            if b == b'\\' {
                escape_next = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => {
                in_string = true;
            }
            b'{' => {
                if depth == 0 {
                    start = Some(i);
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(st) = start {
                        return Some(s[st..=i].to_string());
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// The conversational agent that maintains history and calls the LLM.
pub struct Agent {
    history: Vec<Message>,
    model: String,
    ollama_url: String,
}

impl Agent {
    /// Create a new agent with an empty history.
    pub fn new() -> Self {
        Agent {
            history: Vec::new(),
            model: MODEL.to_string(),
            ollama_url: OLLAMA_URL.to_string(),
        }
    }

    /// Run one user turn through the agent loop (up to `MAX_STEPS` tool calls).
    pub async fn step(
        &mut self,
        user_message: &str,
        storage: &mut FileStorage,
    ) -> Result<String, SecretaryError> {
        // Append the user message to history
        self.history.push(Message {
            role: "user".to_string(),
            content: user_message.to_string(),
        });

        let client = reqwest::Client::new();
        let mut steps = 0;

        loop {
            if steps >= MAX_STEPS {
                return Err(SecretaryError::MaxStepsExceeded);
            }

            // Build the messages list: system + history
            let mut messages: Vec<OllamaMessage> = vec![OllamaMessage {
                role: "system".to_string(),
                content: system_prompt(),
            }];
            for msg in &self.history {
                messages.push(OllamaMessage {
                    role: msg.role.clone(),
                    content: msg.content.clone(),
                });
            }

            let request_body = OllamaChatRequest {
                model: self.model.clone(),
                messages,
                stream: false,
            };

            // Call the Ollama API
            let response = client
                .post(&self.ollama_url)
                .json(&request_body)
                .send()
                .await
                .map_err(|e| {
                    if e.is_connect() {
                        SecretaryError::OllamaUnavailable
                    } else {
                        SecretaryError::Llm(e.to_string())
                    }
                })?;

            if response.status() == reqwest::StatusCode::NOT_FOUND {
                return Err(SecretaryError::OllamaUnavailable);
            }

            if !response.status().is_success() {
                return Err(SecretaryError::Llm(format!(
                    "Ollama returned HTTP {}",
                    response.status()
                )));
            }

            let chat_response: OllamaChatResponse = response.json().await.map_err(|e| {
                SecretaryError::Llm(format!("Failed to parse Ollama response: {}", e))
            })?;

            let assistant_content = chat_response.message.content.clone();

            // Append the assistant message to history
            self.history.push(Message {
                role: "assistant".to_string(),
                content: assistant_content.clone(),
            });

            // Try to parse a tool call
            match parse_tool_call(&assistant_content) {
                Ok(Some(tool_call)) => {
                    // Execute the tool
                    let result = execute_tool(tool_call, storage).await?;
                    // Append the tool result to history as a user message
                    self.history.push(Message {
                        role: "tool".to_string(),
                        content: result.output.clone(),
                    });
                    steps += 1;
                    // Continue loop to get the final response
                }
                Ok(None) => {
                    // No tool call — this is the final response
                    return Ok(assistant_content);
                }
                Err(SecretaryError::InvalidToolCall) => {
                    // Malformed tool call — treat as normal text response
                    return Ok(assistant_content);
                }
                Err(e) => return Err(e),
            }
        }
    }
}

impl Default for Agent {
    fn default() -> Self {
        Self::new()
    }
}