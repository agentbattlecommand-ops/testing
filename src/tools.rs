//! Concrete tool implementations and the `execute_tool` dispatcher.

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::error::SecretaryError;
use crate::storage::FileStorage;
use crate::types::ToolResult;

/// All tool variants the LLM agent can invoke.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool")]
pub enum ToolCall {
    /// Return the current local date and time.
    GetCurrentTime,
    /// Add a plain-text note.
    AddNote { content: String },
    /// List all stored notes.
    ListNotes,
    /// Add a new TODO item with an optional due date (ISO 8601 string).
    AddTodo {
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        due: Option<String>,
    },
    /// List all stored TODO items.
    ListTodos,
    /// Mark the TODO with the given ID as completed.
    CompleteTodo { id: u32 },
}

/// Execute a [`ToolCall`] against the provided storage and return a [`ToolResult`].
pub async fn execute_tool(
    call: ToolCall,
    storage: &mut FileStorage,
) -> Result<ToolResult, SecretaryError> {
    match call {
        ToolCall::GetCurrentTime => {
            let now = Local::now();
            let formatted = now.format("%Y-%m-%d %H:%M:%S").to_string();
            Ok(ToolResult {
                output: format!("Current time: {}", formatted),
            })
        }

        ToolCall::AddNote { content } => {
            storage.add_note(content)?;
            Ok(ToolResult {
                output: "Note added successfully.".to_string(),
            })
        }

        ToolCall::ListNotes => {
            let notes = storage.list_notes()?;
            if notes.is_empty() {
                Ok(ToolResult {
                    output: "You have no notes yet.".to_string(),
                })
            } else {
                let mut lines = vec![format!("You have {} note(s):", notes.len())];
                for (i, note) in notes.iter().enumerate() {
                    lines.push(format!(
                        "{}. [{}] {}",
                        i + 1,
                        note.timestamp.format("%Y-%m-%d"),
                        note.content
                    ));
                }
                Ok(ToolResult {
                    output: lines.join("\n"),
                })
            }
        }

        ToolCall::AddTodo { title, due } => {
            let due_date = match due {
                Some(ref s) => {
                    let d = chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
                        SecretaryError::Llm(format!("Invalid date format: {}", s))
                    })?;
                    Some(d)
                }
                None => None,
            };
            let id = storage.add_todo(title, due_date)?;
            Ok(ToolResult {
                output: format!("Todo added with ID {}.", id),
            })
        }

        ToolCall::ListTodos => {
            let todos = storage.list_todos()?;
            if todos.is_empty() {
                Ok(ToolResult {
                    output: "You have no todos yet.".to_string(),
                })
            } else {
                let mut lines = vec![format!("You have {} todo(s):", todos.len())];
                for todo in &todos {
                    let status = if todo.completed { "✓" } else { "○" };
                    let due_str = todo
                        .due
                        .map(|d| format!(" (due: {})", d))
                        .unwrap_or_default();
                    lines.push(format!("{} [{}] {}{}", status, todo.id, todo.title, due_str));
                }
                Ok(ToolResult {
                    output: lines.join("\n"),
                })
            }
        }

        ToolCall::CompleteTodo { id } => {
            storage.complete_todo(id)?;
            Ok(ToolResult {
                output: format!("Todo {} marked as completed.", id),
            })
        }
    }
}