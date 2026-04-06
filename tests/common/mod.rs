//! Shared test helpers used across all integration test modules.

use axum::http::{header::AUTHORIZATION, HeaderValue};
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use sqlx::SqlitePool;
use todo_rest_api::routes::create_router;
use todo_rest_api::{init_pool, run_migrations};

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