//! Realtime Task API — library root.
//!
//! Exposes all public modules and re-exports the primary types used by the
//! binary and integration tests.

pub mod error;
pub mod handlers;
pub mod models;
pub mod store;
pub mod websocket;

pub use error::AppError;
pub use models::{CreateTask, Task, TaskEvent, TaskStatus, UpdateTask};
pub use store::AppState;
pub use websocket::websocket_handler;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};

/// Build the full Axum router for the application.
///
/// This function is exposed so that integration tests can construct the router
/// without starting a TCP listener.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/tasks", post(handlers::create_task_handler))
        .route("/tasks", get(handlers::list_tasks_handler))
        .route("/tasks/:id", patch(handlers::update_task_handler))
        .route("/tasks/:id", delete(handlers::delete_task_handler))
        .route("/ws/tasks", get(websocket_handler))
        .with_state(state)
}