//! Shared application state passed to all Axum handlers via `State<AppState>`.

use crate::config::Config;
use sqlx::PgPool;

/// Shared application state.
///
/// Stored in Axum's state and cloned cheaply per-request.
#[derive(Clone)]
pub struct AppState {
    /// SQLx PostgreSQL connection pool.
    pub pool: PgPool,
    /// Application configuration.
    pub config: Config,
}

impl AppState {
    /// Create a new [`AppState`].
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self { pool, config }
    }
}