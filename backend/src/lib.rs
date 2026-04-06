//! SaaS Forge — Rust Axum backend library.
//!
//! This crate provides all backend modules for the SaaS starter kit:
//! authentication, multi-tenancy, project management, billing stubs,
//! middleware, configuration, error handling, and shared models.

pub mod auth;
pub mod billing;
pub mod config;
pub mod error;
pub mod middleware;
pub mod models;
pub mod project;
pub mod state;
pub mod tenant;

pub use config::Config;
pub use error::AppError;
pub use models::{Claims, Project, Tenant, TenantContext, User};
pub use state::AppState;