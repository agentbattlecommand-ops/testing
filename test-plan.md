

# StealthForge V1 — Complete Test Specification

## Test Architecture Overview

```
tests/
├── integration/
│   ├── mod.rs
│   ├── health.rs
│   ├── crud.rs
│   ├── auth.rs
│   └── error_responses.rs
src/
├── auth.rs        (unit tests in #[cfg(test)] mod tests)
├── db.rs          (unit tests in #[cfg(test)] mod tests)
├── error.rs       (unit tests in #[cfg(test)] mod tests)
├── models.rs      (unit tests in #[cfg(test)] mod tests)
├── handlers.rs    (unit tests in #[cfg(test)] mod tests)
└── routes.rs      (unit tests in #[cfg(test)] mod tests)
```

### Shared Test Helpers

The Coder MUST create `tests/common/mod.rs` with these exact helpers:

```rust
// tests/common/mod.rs
use axum::http::{HeaderValue, header::AUTHORIZATION};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sqlx::SqlitePool;
use todo_rest_api::{init_pool, run_migrations};
use todo_rest_api::routes::create_router;

/// Spins up an in-memory SQLite pool with migrations applied.
pub async fn setup_test_pool() -> SqlitePool {
    let pool = init_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    pool
}

/// Builds the full Axum router backed by the given pool.
pub async fn setup_test_app() -> (axum::Router, SqlitePool) {
    let pool = setup_test_pool().await;
    let app = create_router(pool.clone());
    (app, pool)
}

/// Returns a valid Basic Auth header value for admin:password123
pub fn valid_auth_header() -> HeaderValue {
    let encoded = STANDARD.encode("admin:password123");
    HeaderValue::from_str(&format!("Basic {}", encoded)).unwrap()
}

/// Returns an invalid Basic Auth header (wrong password)
pub fn wrong_password_header() -> HeaderValue {
    let encoded = STANDARD.encode("admin:wrongpassword");
    HeaderValue::from_str(&format!("Basic {}", encoded)).unwrap()
}

/// Returns an invalid Basic Auth header (wrong username)
pub fn wrong_username_header() -> HeaderValue {
    let encoded = STANDARD.encode("hacker:password123");
    HeaderValue::from_str(&format!("Basic {}", encoded)).unwrap()
}

/// Returns a malformed Basic Auth header (not valid base64)
pub fn malformed_auth_header() -> HeaderValue {
    HeaderValue::from_static("Basic %%%notbase64%%%")
}

/// Returns a Bearer-style header (wrong scheme)
pub fn wrong_scheme_header() -> HeaderValue {
    HeaderValue::from_static("Bearer sometoken")
}
```

---

## UNIT TESTS

---

### Module: `src/error.rs` — 7 tests

#### `test_app_error_database_returns_500`
- **Setup:** Create `AppError::Database(sqlx::Error::RowNotFound)` — note: we use RowNotFound as a convenient sqlx::Error variant to construct; the Database variant wraps any sqlx error as a 500.
- **Action:** Call `.into_response()` on the error.
- **Assertion:** Response status is `500 Internal Server Error`. Body deserializes to `{"error": "..."}` where the `"error"` field is a non-empty string. Body MUST NOT leak raw sqlx error details — verify the string does NOT contain "RowNotFound".

#### `test_app_error_auth_error_returns_401`
- **Setup:** Create `AppError::AuthError("Invalid credentials".to_string())`.
- **Action:** Call `.into_response()` on the error.
- **Assertion:** Response status is `401`. Body is exactly `{"error":"Invalid credentials"}`.

#### `test_app_error_not_found_returns_404`
- **Setup:** Create `AppError::NotFound("Todo not found".to_string())`.
- **Action:** Call `.into_response()` on the error.
- **Assertion:** Response status is `404`. Body is exactly `{"error":"Todo not found"}`.

#### `test_app_error_bad_request_returns_400`
- **Setup:** Create `AppError::BadRequest("Title is required".to_string())`.
- **Action:** Call `.into_response()` on the error.
- **Assertion:** Response status is `400`. Body is exactly `{"error":"Title is required"}`.

#### `test_app_error_internal_returns_500`
- **Setup:** Create `AppError::Internal("Something went wrong".to_string())`.
- **Action:** Call `.into_response()` on the error.
- **Assertion:** Response status is `500`. Body is `{"error":"Something went wrong"}`.

#### `test_app_error_from_sqlx_error`
- **Setup:** Create a `sqlx::Error::RowNotFound`.
- **Action:** Convert via `AppError::from(sqlx_err)`.
- **Assertion:** The result matches `AppError::Database(_)` (pattern match). Then call `.into_response()` and verify status is `500`.

#### `test_app_error_json_content_type`
- **Setup:** Create any `AppError` variant (e.g., `NotFound`).
- **Action:** Call `.into_response()`.
- **Assertion:** Response `Content-Type` header is `application/json`.

---

### Module: `src/models.rs` — 6 tests

#### `test_todo_serialization`
- **Setup:** Create a `Todo` struct with known values: `id: Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap()`, `title: "Test".to_string()`, `description: Some("Desc".to_string())`, `completed: false`, `created_at: "2024-01-01T00:00:00Z".to_string()`, `updated_at: "2024-01-01T00:00:00Z".to_string()`.
- **Action:** `serde_json::to_value(&todo)`.
- **Assertion:** Resulting JSON contains keys `"id"`, `"title"`, `"description"`, `"completed"`, `"created_at"`, `"updated_at"` with correct values. `completed` is `false`. `description` is `"Desc"`.

#### `test_todo_deserialization`
- **Setup:** JSON string: `{"id":"550e8400-e29b-41d4-a716-446655440000","title":"Test","description":null,"completed":true,"created_at":"2024-01-01T00:00:00Z","updated_at":"2024-01-01T00:00:00Z"}`.
- **Action:** `serde_json::from_str::<Todo>(&json)`.
- **Assertion:** `todo.completed == true`, `todo.description.is_none()`, `todo.title == "Test"`.

#### `test_create_todo_deserialization_with_description`
- **Setup:** JSON string: `{"title":"Buy milk","description":"2% milk"}`.
- **Action:** `serde_json::from_str::<CreateTodo>(&json)`.
- **Assertion:** `payload.title == "Buy milk"`, `payload.description == Some("2% milk".to_string())`.

#### `test_create_todo_deserialization_without_description`
- **Setup:** JSON string: `{"title":"Buy milk"}`.
- **Action:** `serde_json::from_str::<CreateTodo>(&json)`.
- **Assertion:** `payload.title == "Buy milk"`, `payload.description.is_none()`.

#### `test_update_todo_deserialization_partial`
- **Setup:** JSON string: `{"completed":true}`.
- **Action:** `serde_json::from_str::<UpdateTodo>(&json)`.
- **Assertion:** `payload.completed == Some(true)`, `payload.title.is_none()`, `payload.description.is_none()`.

#### `test_update_todo_deserialization_full`
- **Setup:** JSON string: `{"title":"Updated","description":"New desc","completed":false}`.
- **Action:** `serde_json::from_str::<UpdateTodo>(&json)`.
- **Assertion:** All three fields are `Some(...)` with correct values.

---

### Module: `src/auth.rs` — 6 tests

#### `test_verify_valid_credentials`
- **Setup:** None (uses the hardcoded bcrypt hash in auth module).
- **Action:** Call the internal credential verification function (the Coder must expose a `pub(crate) fn verify_credentials(username: &str, password: &str) -> Result<(), AppError>` or equivalent testable function).
- **Assertion:** Returns `Ok(())`.

#### `test_verify_wrong_password`
- **Setup:** None.
- **Action:** Call credential verification with `("admin", "wrongpassword")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_verify_wrong_username`
- **Setup:** None.
- **Action:** Call credential verification with `("notadmin", "password123")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_verify_empty_username`
- **Setup:** None.
- **Action:** Call credential verification with `("", "password123")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_verify_empty_password`
- **Setup:** None.
- **Action:** Call credential verification with `("admin", "")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_decode_basic_auth_header`
- **Setup:** None.
- **Action:** The Coder must expose a `pub(crate) fn decode_basic_auth(header_value: &str) -> Result<(String, String), AppError>` function. Call it with `"Basic YWRtaW46cGFzc3dvcmQxMjM="`.
- **Assertion:** Returns `Ok(("admin".to_string(), "password123".to_string()))`.

---

### Module: `src/db.rs` — 10 tests

All db tests use `setup_test_pool()` with `sqlite::memory:`.

#### `test_db_create_todo_happy_path`
- **Setup:** `setup_test_pool().await`. Create `CreateTodo { title: "Test Todo".to_string(), description: Some("A description".to_string()) }`.
- **Action:** `db::create_todo(&pool, payload).await`.
- **Assertion:** Returns `Ok(todo)` where `todo.title == "Test Todo"`, `todo.description == Some("A description".to_string())`, `todo.completed == false`, `todo.id` is a valid UUID, `todo.created_at` is non-empty, `todo.updated_at` is non-empty.

#### `test_db_create_todo_without_description`
- **Setup:** Pool. `CreateTodo { title: "No desc".to_string(), description: None }`.
- **Action:** `db::create_todo(&pool, payload).await`.
- **Assertion:** Returns `Ok(todo)` where `todo.description.is_none()`.

#### `test_db_list_todos_empty`
- **Setup:** Pool (fresh, no todos inserted).
- **Action:** `db::list_todos(&pool).await`.
- **Assertion:** Returns `Ok(vec)` where `vec.is_empty()`.

#### `test_db_list_todos_multiple`
- **Setup:** Pool. Insert 3 todos via `db::create_todo`.
- **Action:** `db::list_todos(&pool).await`.
- **Assertion:** Returns `Ok(vec)` where `vec.len() == 3`.

#### `test_db_get_todo_by_id_exists`
- **Setup:** Pool. Create a todo, capture its `id`.
- **Action:** `db::get_todo_by_id(&pool, id).await`.
- **Assertion:** Returns `Ok(Some(todo))` where `todo.id == id`.

#### `test_db_get_todo_by_id_not_found`
- **Setup:** Pool. Generate a random `Uuid::new_v4()`.
- **Action:** `db::get_todo_by_id(&pool, random_id).await`.
- **Assertion:** Returns `Ok(None)`.

#### `test_db_update_todo_all_fields`
- **Setup:** Pool. Create a todo. Build `UpdateTodo { title: Some("Updated".to_string()), description: Some("New desc".to_string()), completed: Some(true) }`.
- **Action:** `db::update_todo(&pool, todo.id, payload).await`.
- **Assertion:** Returns `Ok(updated)` where `updated.title == "Updated"`, `updated.description == Some("New desc".to_string())`, `updated.completed == true`, `updated.updated_at != todo.created_at` (i.e., `updated_at` changed or is at least different from the original `updated_at` captured before the update).

#### `test_db_update_todo_partial_only_completed`
- **Setup:** Pool. Create a todo with title "Original". Build `UpdateTodo { title: None, description: None, completed: Some(true) }`.
- **Action:** `db::update_todo(&pool, todo.id, payload).await`.
- **Assertion:** Returns `Ok(updated)` where `updated.title == "Original"` (unchanged), `updated.completed == true`.

#### `test_db_update_todo_not_found`
- **Setup:** Pool. Random UUID. Any `UpdateTodo`.
- **Action:** `db::update_todo(&pool, random_id, payload).await`.
- **Assertion:** Returns `Err(AppError::NotFound(_))`.

#### `test_db_delete_todo_success`
- **Setup:** Pool. Create a todo, capture `id`.
- **Action:** `db::delete_todo(&pool, id).await`.
- **Assertion:** Returns `Ok(())`. Then `db::get_todo_by_id(&pool, id).await` returns `Ok(None)`.

---

## ERROR HANDLING TESTS — 6 tests

(These are unit tests in `src/error.rs` or `src/db.rs` or `src/auth.rs` — grouped conceptually here)

#### `test_error_database_variant_triggered`
- **Setup:** Pool. Drop the pool or close it. (Or: use a pool pointing to an invalid path like `"sqlite:///nonexistent/path/db.sqlite"` — the `init_pool` call itself should fail.)
- **Action:** `init_pool("sqlite:///nonexistent/path/that/does/not/exist/db.sqlite").await`.
- **Assertion:** Returns `Err(sqlx::Error)`. (This tests the raw sqlx error; the `From<sqlx::Error>` conversion to `AppError::Database` is tested separately.)

#### `test_error_auth_missing_header_variant`
- **Setup:** None (tested via decode function).
- **Action:** `auth::decode_basic_auth("")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_error_auth_malformed_base64`
- **Setup:** None.
- **Action:** `auth::decode_basic_auth("Basic %%%invalid%%%")`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_error_auth_no_colon_separator`
- **Setup:** None.
- **Action:** `auth::decode_basic_auth(&format!("Basic {}", base64::engine::general_purpose::STANDARD.encode("nocolonhere")))`.
- **Assertion:** Returns `Err(AppError::AuthError(_))`.

#### `test_error_not_found_variant_from_db_delete`
- **Setup:** Pool. Random UUID that doesn't exist.
- **Action:** `db::delete_todo(&pool, random_id).await`.
- **Assertion:** Returns `Err(AppError::NotFound(_))`.

#### `test_error_bad_request_empty_title`
- **Setup:** Pool. `CreateTodo { title: "".to_