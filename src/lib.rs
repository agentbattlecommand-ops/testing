//! qwen-secretary — A personal AI secretary powered by Qwen3-8B.
//!
//! Provides persistent note-taking, TODO management, and current time
//! via an Ollama-backed tool-calling agent loop.

pub mod cli;
pub mod error;
pub mod llm;
pub mod storage;
pub mod tools;
pub mod types;

pub use error::SecretaryError;
pub use llm::Agent;
pub use storage::{FileStorage, Storage};
pub use tools::execute_tool;
pub use types::{Message, Note, Todo};

/// High-level facade that combines storage and the LLM agent.
pub struct Secretary {
    /// The backing file storage.
    pub storage: FileStorage,
    /// The conversational agent.
    pub agent: Agent,
}

impl Secretary {
    /// Create a new `Secretary`, loading persisted data from disk.
    pub fn new() -> Result<Self, SecretaryError> {
        let storage = FileStorage::new()?;
        let agent = Agent::new();
        Ok(Secretary { storage, agent })
    }

    /// Process a user input string through the agent loop and return the response.
    pub async fn process_input(&mut self, input: &str) -> Result<String, SecretaryError> {
        self.agent.step(input, &mut self.storage).await
    }
}

impl Default for Secretary {
    fn default() -> Self {
        Self::new().expect("Failed to initialize Secretary")
    }
}