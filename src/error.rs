//! Error types for the qwen-secretary crate.

use thiserror::Error;

/// All error variants used by the secretary crate.
#[derive(Debug, Error)]
pub enum SecretaryError {
    /// An error from the LLM backend.
    #[error("LLM error: {0}")]
    Llm(String),

    /// An I/O error from storage operations.
    #[error("Storage I/O error: {0}")]
    Storage(#[from] std::io::Error),

    /// A JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// The tool call from the LLM was malformed or unrecognized.
    #[error("Invalid tool call format")]
    InvalidToolCall,

    /// The requested todo ID does not exist.
    #[error("Todo with id {0} not found")]
    TodoNotFound(u32),

    /// Ollama is not reachable or the model is not available.
    #[error("Ollama is not running or model 'qwen3:8b' is not pulled")]
    OllamaUnavailable,

    /// The agent loop exceeded the maximum number of tool steps.
    #[error("Maximum tool steps (5) exceeded")]
    MaxStepsExceeded,
}