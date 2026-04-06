//! Todo REST API — public crate root and re-exports.

pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod handlers;
pub mod models;
pub mod routes;

pub use db::{init_pool, run_migrations};
pub use error::AppError;
pub use models::{CreateTodo, Todo, UpdateTodo};