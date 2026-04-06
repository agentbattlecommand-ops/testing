**StealthForge V1 — Architect Specification**

**1. Project Name**  
`realtime-task-api` — Axum 0.7 REST API server with real-time task broadcasting over WebSocket using `tokio::sync::broadcast`.

**2. Architecture Overview**

**Modules & Responsibilities**
- `error.rs` — `AppError` definition + `IntoResponse` implementation
- `models.rs` — All data models, enums, and serialization types
- `store.rs` — `AppState` + in-memory task store with broadcast logic
- `handlers.rs` — All REST route handlers
- `websocket.rs` — WebSocket upgrade handler and per-connection message forwarding
- `lib.rs` — Public re-exports and module declarations (single source of truth)
- `main.rs` — Server bootstrap, tracing, router, and binding
- `tests/integration_test.rs` — Integration tests covering broadcast path

**Text Data Flow Diagram**
```
REST Client
   ↓ (POST/PATCH/DELETE/GET)
Axum Router → handlers::* → AppState (RwLock<HashMap> + broadcast::Sender)
                                 ↓
                         TaskEvent sent to broadcast channel
                                 ↓
                   All WebSocket receivers (tokio::sync::broadcast::Receiver)
                                 ↓
                       JSON serialization → WebSocket frame
                                 ↓
                           Connected Clients
```

**Key Abstractions**
- `AppState` (Clone): holds `Arc<tokio::sync::RwLock<HashMap<Uuid, Task>>>` and `broadcast::Sender<TaskEvent>`
- `TaskEvent`: broadcast payload matching the exact JSON shape `{ "event": "...", "task": {...}, "task_id": "..." }`
- Single `broadcast::channel(100)` for fan-out (late joiners get no history)

**3. Tech Stack (Cargo.toml)**

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1.35", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["trace", "cors"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.8", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

**4. Module Structure (exact file paths — non-negotiable)**

```
src/lib.rs
src/main.rs
src/error.rs
src/models.rs
src/store.rs
src/handlers.rs
src/websocket.rs
tests/integration_test.rs
```

`src/lib.rs` MUST contain exactly:

```rust
pub mod error;
pub mod models;
pub mod store;
pub mod handlers;
pub mod websocket;

pub use error::AppError;
pub use models::{CreateTask, Task, TaskEvent, TaskStatus, UpdateTask};
pub use store::AppState;
pub use websocket::websocket_handler;
```

**5. Public API (exact signatures)**

**models.rs**
```rust
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum TaskStatus { Pending, InProgress, Completed }

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub status: TaskStatus,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CreateTask { pub title: String }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub status: Option<TaskStatus>,
}

#[derive(Serialize, Clone, Debug)]
pub struct TaskEvent {
    pub event: String,        // "task_created" | "task_updated" | "task_deleted"
    pub task: Option<Task>,
    pub task_id: Option<Uuid>,
}
```

**store.rs**
```rust
#[derive(Clone)]
pub struct AppState {
    tasks: Arc<tokio::sync::RwLock<HashMap<Uuid, Task>>>,
    tx: broadcast::Sender<TaskEvent>,
}

impl AppState {
    pub fn new() -> Self;
    pub async fn create_task(&self, payload: CreateTask) -> Task;
    pub async fn list_tasks(&self) -> Vec<Task>;
    pub async fn update_task(&self, id: Uuid, payload: UpdateTask) -> Result<Task, AppError>;
    pub async fn delete_task(&self, id: Uuid) -> Result<(), AppError>;
}
```

**handlers.rs**
```rust
pub async fn create_task_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), AppError>;

pub async fn list_tasks_handler(
    State(state): State<AppState>,
) -> Json<Vec<Task>>;

pub async fn update_task_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, AppError>;

pub async fn delete_task_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError>;
```

**6. Error Handling**

**error.rs**
```rust
#[derive(Debug)]
pub enum AppError {
    TaskNotFound(Uuid),
    InvalidInput(String),
    Internal(String),
}

impl IntoResponse for AppError { ... } // 404 for TaskNotFound, 400 for InvalidInput, 500 otherwise
```

All `update_task`, `delete_task`, and their handler wrappers return `Result<_, AppError>`. All other functions are infallible or use `?` with `AppError`.

**7. Success Criteria (must all pass)**

1. `POST /tasks` with `{"title":"Buy milk"}` → `201` + `Task` JSON. Connected WS client receives `{"event":"task_created","task":{...},"task_id":null}` within < 50ms.
2. `GET /tasks` → `200` + array of all current tasks.
3. `PATCH /tasks/{id}` with `{"status":"InProgress"}` → `200` + updated task. WS clients receive `{"event":"task_updated",...}`.
4. `DELETE /tasks/{id}` → `204`. WS clients receive `{"event":"task_deleted","task":null,"task_id":"..."}`.
5. Multiple concurrent WS clients (≥3) all receive identical events for every REST mutation.
6. Integration test in `tests/integration_test.rs` must cover the full broadcast path with 100% coverage of `store.rs` mutation methods and `websocket.rs` forwarding loop.

**8. Edge Cases (must be handled)**

1. `PATCH`/`DELETE` on non-existent UUID → `AppError::TaskNotFound` → 404.
2. Empty title on create → `AppError::InvalidInput` → 400.
3. Malformed JSON in request body → axum default 400 rejection.
4. WS client connects then disconnects abruptly → server must not panic, receiver dropped cleanly.
5. Slow WS client hits broadcast channel limit (100) → messages are dropped for that client only (`recv()` returns `RecvError::Lagged` is logged but ignored).
6. Concurrent `update_task` calls from many Tokio tasks → `RwLock` guarantees consistent state, no data races.
7. Server shutdown with active WS clients → graceful close (tokio broadcast + axum shutdown).

**Compliance Rules for Coder**
- Follow the exact module structure and `lib.rs` declarations above.
- Use only the crates and versions listed.
- All structs used in tests must derive `PartialEq, Eq` where `assert_eq!` is used.
- `TaskEvent` must match the exact JSON shape shown in the success criteria.
- No additional files or suffixed filenames allowed.
- `main.rs` must bind to `0.0.0.0:3000` by default.

This document is the single source of truth. All subsequent agents (Coder, Tester) must follow it exactly.