**1. Project Name**
**mq-forge** — A lightweight single-node persistent message queue with exactly-once producer semantics and at-least-once consumer semantics using sled.

**2. Architecture Overview**

**Modules & Responsibilities**
- `lib.rs` — Public API re-exports and library prelude
- `error.rs` — `MqForgeError` definition
- `config.rs` — `Config` struct and defaults
- `types.rs` — `Message`, `ConsumedMessage`, `MessageId`
- `storage.rs` — Sled-backed persistent storage (single source of truth)
- `queue.rs` — Per-queue business logic (produce/consume/ack/redelivery)
- `broker.rs` — Top-level `Broker` that manages multiple named queues via `dashmap`
- `handlers.rs` — Axum route handlers (REST API)
- `server.rs` — Axum router + server startup
- `cli.rs` — Clap CLI definition
- `main.rs` — Binary entrypoint (`mq-forged`)
- `tests/integration_test.rs` — End-to-end acceptance tests

**Text Data Flow Diagram**
```
Producer (HTTP) 
    → handlers::produce 
    → Broker::produce(queue, payload, idempotency_key) 
    → Queue::produce 
    → Storage::write_message + Storage::check_idempotency 
    → persist to sled trees ("msgs", "idx", "inflight")
    → return MessageId

Consumer (HTTP GET)
    → handlers::consume 
    → Broker::consume(queue, visibility_timeout)
    → Queue::consume 
    → Storage::get_next_visible 
    → mark as inflight (with expiry timestamp)
    → return ConsumedMessage

Consumer (HTTP POST /acks)
    → handlers::ack 
    → Broker::ack(queue, msg_id)
    → Queue::ack 
    → Storage::mark_acked (remove from inflight)
```

**Key Abstractions**
- `Message`: immutable persisted record
- `Queue`: logical FIFO with visibility timeout logic
- `Storage`: sled abstraction using three trees (`msgs`, `idx:idempotency→msg_id`, `inflight:queue+msg_id→expiry_ts`)
- `Broker`: owns `Arc<Storage>` + `DashMap<String, Queue>`

**3. Tech Stack (exact versions)**
```toml
[dependencies]
tokio = { version = "1.38", features = ["full"] }
axum = "0.7"
tower = "0.4"
sled = "0.34"
serde = { version = "1.0", features = ["derive"] }
bincode = { version = "2.0", features = ["serde"] }
uuid = { version = "1.8", features = ["v7", "serde"] }
dashmap = "6.0"
tracing = "0.1"
tracing-subscriber = "0.3"
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"
thiserror = "1.0"
```

**4. Module Structure (exact file paths)**
```
src/lib.rs
src/main.rs
src/error.rs
src/config.rs
src/types.rs
src/storage.rs
src/queue.rs
src/broker.rs
src/handlers.rs
src/server.rs
src/cli.rs
tests/integration_test.rs
```

**5. Public API (exact signatures)**

**`src/lib.rs`**
```rust
pub use crate::broker::Broker;
pub use crate::config::Config;
pub use crate::error::Error;
pub use crate::types::{MessageId, Message, ConsumedMessage};

pub mod error;
pub mod config;
pub mod types;
pub mod storage;
pub mod queue;
pub mod broker;
pub mod handlers;
pub mod server;
pub mod cli;
```

**`src/types.rs`**
```rust
pub type MessageId = uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone)]
pub struct Message {
    pub id: MessageId,
    pub queue: String,
    pub payload: Vec<u8>,
    pub idempotency_key: Option<String>,
    pub created_at: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ConsumedMessage {
    pub id: MessageId,
    pub payload: Vec<u8>,
}
```

**`src/broker.rs`**
```rust
impl Broker {
    pub fn new(config: Config) -> Result<Self, Error>;
    pub async fn produce(
        &self,
        queue_name: String,
        payload: Vec<u8>,
        idempotency_key: Option<String>,
    ) -> Result<MessageId, Error>;

    pub async fn consume(
        &self,
        queue_name: String,
        visibility_timeout_secs: u64,
    ) -> Result<Option<ConsumedMessage>, Error>;

    pub async fn ack(
        &self,
        queue_name: String,
        message_id: MessageId,
    ) -> Result<bool, Error>;

    pub async fn run_server(self, port: u16) -> Result<(), Error>;
}
```

**6. Error Handling**
```rust
// src/error.rs
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("storage error: {0}")]
    Storage(#[from] sled::Error),
    #[error("serialization error: {0}")]
    Serialization(#[from] bincode::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("queue not found: {0}")]
    QueueNotFound(String),
    #[error("idempotency key already used: {0}")]
    DuplicateIdempotency(String),
    #[error("invalid message id")]
    InvalidMessageId,
    #[error("configuration error: {0}")]
    Config(String),
    #[error("internal error: {0}")]
    Internal(String),
}
```
All public `Broker` methods and `Storage` methods return `Result<T, Error>`. `main.rs` uses `anyhow` only at the top-level binary entrypoint.

**7. Success Criteria (concrete acceptance tests)**

1. **Idempotent Produce**: Calling `produce` twice with the same `idempotency_key` returns the exact same `MessageId` and only one message exists in storage.
2. **Persistence Across Restart**: After `kill -9` and restart, all un-acked messages are still deliverable.
3. **Exactly-Once Consumption**: 1000 unique messages are consumed and successfully acked exactly once (verified via test counter).
4. **Visibility Timeout**: A consumed but un-acked message is redelivered after the visibility timeout (default 30s, configurable).
5. **Ack Removes Message**: After successful `ack`, the same message is never delivered again (even after restart).
6. **Empty Queue**: `consume` on an empty queue returns `Ok(None)` immediately.

**8. Edge Cases to Handle**

1. Consuming from a non-existent queue automatically creates it.
2. Concurrent `produce` calls with the same idempotency key (only one message written).
3. Very large payloads (sled handles up to several MB).
4. Broker startup with existing corrupted sled data directory (should return clear `Error::Storage`).
5. `ack` called with a non-existent or already-acked message ID returns `Ok(false)`.
6. Visibility timeout exactly at the boundary (use `std::time::SystemTime` + monotonic check on startup).
7. Queue name containing special characters (`/`, `\0`, etc.) — must be sanitized or rejected.

This specification is the single source of truth. The Coder MUST implement the module structure, function signatures, error variants, and acceptance criteria exactly as written. No additional modules or renamed files are permitted.