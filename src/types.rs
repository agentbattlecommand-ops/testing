//! Domain types for the qwen-secretary crate.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// A persistent text note with a creation timestamp.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// The text content of the note.
    pub content: String,
    /// UTC timestamp of when the note was created.
    pub timestamp: DateTime<Utc>,
}

/// A TODO list item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Todo {
    /// Unique sequential ID (starts at 1).
    pub id: u32,
    /// Short title / description of the task.
    pub title: String,
    /// Optional due date.
    pub due: Option<NaiveDate>,
    /// Whether the task has been completed.
    pub completed: bool,
}

/// A single message in the conversation history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// `"user"`, `"assistant"`, or `"tool"`.
    pub role: String,
    /// Text content of the message.
    pub content: String,
}

/// The result returned by a tool execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    /// Human-readable output string.
    pub output: String,
}