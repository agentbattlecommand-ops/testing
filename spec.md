**StealthForge V1 — Architect Specification**

**1. Project Name and one-line description**
**Project Name:** `todo-rest-api`  
**Description:** Production-ready Todo REST API built with Axum + SQLite, implementing full CRUD, HTTP Basic Auth, and consistent JSON error responses.

**2. Architecture Overview**
**Modules & Responsibilities:**
- `config` — Application configuration (port, db path)
- `error` — Unified error type + `IntoResponse` implementation
- `models` — Domain models and DTOs
- `db` — Database pool initialization, embedded migrations, and repository functions
- `auth` — Basic Auth extractor and credential verification
- `handlers` — All HTTP handlers
- `routes` — Axum router construction
- `lib` — Public re-exports and crate root
- `main` — Server bootstrap and graceful shutdown

**Text Data Flow Diagram:**
```
Client
  ↓ (HTTP + Basic Auth header)
tower-http (cors, trace)
  ↓
Auth Extractor (auth::AuthUser) → 401 on failure
  ↓
Router (routes::create_router)
  ↓
Handler (handlers::*) → models::* → db::* functions
  ↓
SqlitePool (sqlx)
  ↓
todos.db (with embedded migrations)
  ↓
Response (JSON + proper HTTP status)
```

**Key Abstractions:**
- `AppError` as single source of truth for all errors
- `SqlitePool` shared via `Extension`
- `AuthUser` extractor that fails fast on missing/invalid credentials
- Repository functions in `db` (no trait, simple functions as per scope)
- Consistent error shape: `{"error": "human readable message"}`

**3. Tech Stack (exact versions)**
```toml
[package]
name = "todo-rest-api"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[dependencies]
axum = "0.7"
tower-http = { version = "0.5", features = ["cors", "trace"] }
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite", "macros", "migrate"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
base64 = "0.22"
bcrypt = "0.15"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
uuid = { version = "1.0", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
```

**4. Module Structure (exact file paths — SINGLE SOURCE OF TRUTH)**
```
src/
├── lib.rs              — public API + re-exports (must contain ALL pub mod declarations)
├── main.rs             — application entrypoint and server startup
├── config.rs           — configuration struct and loading
├── error.rs            — AppError enum and IntoResponse
├── models.rs           — Todo, CreateTodo, UpdateTodo
├── db.rs               — pool init, migrations, repository functions
├── auth.rs             — AuthUser extractor and credential check
├── handlers.rs         — all HTTP handlers
└── routes.rs           — router construction
```

**Coder MUST:**
- Create exactly these files (no `_1.rs`, no extra modules).
- In `src/lib.rs` have `pub mod X;` for every module above.
- Re-export `pub use error::AppError;`, `pub use models::*;`, `pub use db::init_pool;`

**5. Public API — exact function signatures**
```rust
// src/lib.rs
pub use error::AppError;
pub use models::{Todo, CreateTodo, UpdateTodo};
pub use db::{init_pool, run_migrations};

// src/handlers.rs
pub async fn health_check() -> Json<serde_json::Value>;
pub async fn create_todo(
    auth: auth::AuthUser,
    Json(payload): Json<CreateTodo>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<(StatusCode, Json<Todo>), AppError>;

pub async fn list_todos(
    auth: auth::AuthUser,
    Extension(pool): Extension<SqlitePool>,
) -> Result<Json<Vec<Todo>>, AppError>;

pub async fn get_todo(
    auth: auth::AuthUser,
    Path(id): Path<Uuid>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<Json<Todo>, AppError>;

pub async fn update_todo(
    auth: auth::AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTodo>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<Json<Todo>, AppError>;

pub async fn delete_todo(
    auth::AuthUser,
    Path(id): Path<Uuid>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<StatusCode, AppError>;

// src/routes.rs
pub fn create_router(pool: SqlitePool) -> Router;

// src/db.rs
pub async fn init_pool(db_url: &str) -> Result<SqlitePool, sqlx::Error>;
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error>;
pub async fn create_todo(pool: &SqlitePool, payload: CreateTodo) -> Result<Todo, AppError>;
pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<Todo>, AppError>;
pub async fn get_todo_by_id(pool: &SqlitePool, id: Uuid) -> Result<Option<Todo>, AppError>;
pub async fn update_todo(pool: &SqlitePool, id: Uuid, payload: UpdateTodo) -> Result<Todo, AppError>;
pub async fn delete_todo(pool: &SqlitePool, id: Uuid) -> Result<(), AppError>;
```

**6. Error Handling**
```rust
// src/error.rs
#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    AuthError(String),
    NotFound(String),
    BadRequest(String),
    Internal(String),
}

impl From<sqlx::Error> for AppError { ... }
impl IntoResponse for AppError { ... } // returns consistent {"error": "..."} with correct status
```

All repository and handler functions return `Result<_, AppError>`.  
`AuthError` and `NotFound` must map to 401 and 404 respectively. All other errors map to 500 or 400 as appropriate.

**7. Success Criteria (Concrete Acceptance Tests)**
1. `POST /todos` with `Authorization: Basic YWRtaW46cGFzc3dvcmQxMjM=` and valid body returns `201 Created` + Todo JSON.
2. `GET /todos` with valid auth returns `200 OK` + JSON array (even if empty).
3. `GET /todos/{valid-uuid}` returns `200` with the todo or `404` with `{"error":"Todo not found"}`.
4. `PUT /todos/{id}` with valid auth updates fields and returns updated Todo.
5. `DELETE /todos/{id}` returns `204 No Content`.
6. `GET /health` returns `200 {"status":"healthy"}` (no auth required).
7. Invalid/missing credentials on any `/todos*` route returns `401 Unauthorized` with `{"error":"Invalid credentials"}`.

**8. Edge Cases to Handle**
1. Missing `Authorization` header on protected route → 401.
2. Invalid Base64 or malformed `Basic` header → 401.
3. Wrong username or password → 401.
4. Non-UUID in `:id` path parameter → 400 Bad Request.
5. Todo ID does not exist → 404 with correct error shape.
6. Empty `title` on create → 400 "Title is required".
7. Database is unavailable → 500 (graceful error, not panic).

**Migration Schema (must be in embedded migrations)**
```sql
CREATE TABLE IF NOT EXISTS todos (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    completed INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
```

**Hardcoded Credentials**
- Username: `admin`
- Password: `password123`
- Store the **bcrypt hash** (cost 12) as a const in `auth.rs`. Use `bcrypt::verify()`.

This specification is the **single source of truth**. The Coder must implement **exactly** the modules, function signatures, error variants, and behavior described. No deviations.

**Confirmation:** Specification is complete, unambiguous, and ready for implementation.