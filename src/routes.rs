//! Axum router construction.

use axum::{
    extract::Extension,
    routing::{delete, get, post, put},
    Router,
};
use sqlx::SqlitePool;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};

use crate::handlers;

/// Build the complete Axum [`Router`] with all routes and middleware.
///
/// The `pool` is shared via [`Extension`] so every handler can access it.
pub fn create_router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/health", get(handlers::health_check))
        .route("/todos", post(handlers::create_todo))
        .route("/todos", get(handlers::list_todos))
        .route("/todos/:id", get(handlers::get_todo))
        .route("/todos/:id", put(handlers::update_todo))
        .route("/todos/:id", delete(handlers::delete_todo))
        .layer(Extension(pool))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_router_builds_without_panic() {
        let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
        let _router = create_router(pool);
    }
}