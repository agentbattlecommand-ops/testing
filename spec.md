**Project Name:** qwen-secretary

**One-line description:**  
A deterministic Rust CLI personal secretary powered by Qwen3-8B (via Ollama) that provides current time, persistent note-taking, and full TODO list management through a tool-calling agent loop.

### 2. Architecture Overview

**Modules & Responsibilities**
- `cli` – Clap argument parsing, subcommand dispatch, and interactive REPL
- `error` – All error variants used by the crate
- `types` – Domain types (`Note`, `Todo`, `Message`, `ToolCall`, `ToolResult`)
- `storage` – JSON-based persistence for notes and todos under `~/.local/share/qwen-secretary/`
- `tools` – Concrete tool implementations and the `execute_tool` dispatcher
- `llm` – Ollama HTTP client, system prompt with tool schema, agent loop, and JSON tool-call parser
- `lib` – Public re-exports and `Secretary` facade

**Text Data Flow Diagram**
```
CLI (main.rs + cli.rs)
    ↓ (user input)
Secretary::process_input() [lib.rs]
    ↓
llm::Agent::step() → construct prompt with tool schema + history
    ↓ (POST /api/chat to Ollama)
LLM raw response
    ↓
llm::parse_tool_call() → Option<ToolCall>
    ├── None → final assistant message → return to user
    └── Some(tool) → tools::execute_tool() → ToolResult
                    ↓
               append ToolResult to history
               repeat (max 5 turns) or return final answer
```

**Key Abstractions**
- `ToolCall` enum (exactly mirrors the JSON schema given to the LLM)
- `Storage` trait (only `FileStorage` impl in this spec)
- `Message` (role + content) for conversation history
- Agent loop limited to 5 tool steps to prevent infinite loops

### 3. Tech Stack (exact versions)

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
chrono = { version = "0.4", features = ["serde"] }
reqwest = { version = "0.12", features = ["json"] }
tokio = { version = "1", features = ["full"] }
dirs = "5.0"
thiserror = "1.0"

[dev-dependencies]
tempfile = "3.10"
```

**Cargo.toml features note:** `bincode` is NOT used. All serialization uses `serde_json`.

### 4. Module Structure (exact file paths – this is the SINGLE source of truth)

```
Cargo.toml
src/lib.rs
src/main.rs
src/cli.rs
src/error.rs
src/types.rs
src/storage.rs
src/tools.rs
src/llm.rs
tests/integration_test.rs
```

`src/lib.rs` MUST contain:
```rust
pub mod cli;
pub mod error;
pub mod types;
pub mod storage;
pub mod tools;
pub mod llm;

pub use error::SecretaryError;
pub use types::{Note, Todo, Message};
pub use storage::Storage;
pub use llm::Agent;
pub use tools::execute_tool;
```

### 5. Public API (exact signatures the Coder must implement)

```rust
// src/lib.rs
pub struct Secretary {
    pub storage: FileStorage,
    pub agent: Agent,
}

impl Secretary {
    pub fn new() -> Result<Self, SecretaryError>;
    pub async fn process_input(&mut self, input: &str) -> Result<String, SecretaryError>;
}

// src/llm.rs
pub struct Agent { /* history, model = "qwen3:8b", ollama_url */ }

impl Agent {
    pub fn new() -> Self;
    pub async fn step(&mut self, user_message: &str, storage: &mut FileStorage) -> Result<String, SecretaryError>;
}

// src/tools.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolCall {
    GetCurrentTime,
    AddNote { content: String },
    ListNotes,
    AddTodo { title: String, due: Option<String> },
    ListTodos,
    CompleteTodo { id: u32 },
}

pub async fn execute_tool(
    call: ToolCall,
    storage: &mut FileStorage,
) -> Result<ToolResult, SecretaryError>;

// src/storage.rs
pub struct FileStorage { /* base_path */ }

impl FileStorage {
    pub fn new() -> Result<Self, SecretaryError>;
    pub fn add_note(&mut self, content: String) -> Result<(), SecretaryError>;
    pub fn list_notes(&self) -> Result<Vec<Note>, SecretaryError>;
    pub fn add_todo(&mut self, title: String, due: Option<NaiveDate>) -> Result<u32, SecretaryError>;
    pub fn list_todos(&self) -> Result<Vec<Todo>, SecretaryError>;
    pub fn complete_todo(&mut self, id: u32) -> Result<bool, SecretaryError>;
    pub fn save(&self) -> Result<(), SecretaryError>;
    pub fn load() -> Result<Self, SecretaryError>;
}
```

All structs used in tests (`Note`, `Todo`, `ToolCall`, `ToolResult`) MUST derive `PartialEq, Eq, Debug, Clone, Serialize, Deserialize`.

### 6. Error Handling

```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum SecretaryError {
    #[error("LLM error: {0}")]
    Llm(String),

    #[error("Storage I/O error: {0}")]
    Storage(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid tool call format")]
    InvalidToolCall,

    #[error("Todo with id {0} not found")]
    TodoNotFound(u32),

    #[error("Ollama is not running or model 'qwen3:8b' is not pulled")]
    OllamaUnavailable,

    #[error("Maximum tool steps (5) exceeded")]
    MaxStepsExceeded,
}
```

Every public function that can fail returns `Result<T, SecretaryError>`.

### 7. Success Criteria (Concrete Acceptance Tests)

The Coder must make these pass (Tester will verify):

1. `secretary time` → prints current time in format `"Current time: 2025-04-05 14:32:10"` (uses `GetCurrentTime` tool).
2. `secretary note "Buy milk and eggs"` → returns `"Note added successfully"` and `list_notes()` contains a `Note` with that exact content and a timestamp from today.
3. After adding two todos, `secretary todo list` returns a formatted list containing both titles and their IDs.
4. `secretary todo complete 1` on an existing todo marks it completed and returns `"Todo 1 marked as completed"`.
5. After adding a note and restarting the program, `list_notes()` still returns the note (persistence test).
6. In chat mode, input `"What time is it right now?"` eventually produces a response containing the current time (agent must call `GetCurrentTime`).
7. `integration_test.rs` must contain a round-trip test: serialize/deserialize `ToolCall::AddNote { content: "test".into() }` and assert equality.

### 8. Edge Cases (Coder MUST handle all)

1. Empty notes list → `list_notes()` returns `Ok(vec![])` and LLM response must say "You have no notes yet."
2. Empty todos list → similar graceful message.
3. Malformed JSON from LLM → return `SecretaryError::InvalidToolCall` and fallback to normal chat response.
4. Non-existent todo ID on `CompleteTodo` → return `SecretaryError::TodoNotFound(id)`.
5. Ollama not running or 404 on `/api/chat` → clear `OllamaUnavailable` error with instructions.
6. Note content > 10,000 characters → still accepted and persisted (no artificial truncation).
7. Due date given as "tomorrow" → LLM should emit ISO date string; storage parses with `chrono::NaiveDate::parse_from_str`.
8. Concurrent CLI invocations → storage uses simple `save()` after every mutation (last write wins – sufficient for this scope).

**Non-functional requirements**
- All code must compile with `cargo check` and pass `cargo clippy -- -D warnings`.
- `lib.rs` must re-export exactly the items listed above.
- No additional modules or files may be created.
- Model name is hard-coded to `"qwen3:8b"`.
- Data directory is obtained via `dirs::data_dir().unwrap().join("qwen-secretary")`.

This specification is the single source of truth. The Coder must implement it literally. The Tester will write tests exclusively against the public API and success criteria defined here.