//! # mini-claw
//!
//! A minimal, trait-based autonomous coding agent framework in Rust implementing
//! a plan → generate → verify loop with mock/template backends and a CLI.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use mini_claw::{ClawAgent};
//! use mini_claw::backends::{MockPlanner, TemplateGenerator, RustVerifier};
//!
//! let agent = ClawAgent::new(
//!     MockPlanner,
//!     TemplateGenerator::new().unwrap(),
//!     RustVerifier,
//! );
//! let code = agent.run("Create a function that adds two numbers").unwrap();
//! println!("{}", code);
//! ```

pub mod agent;
pub mod backends;
pub mod config;
pub mod core;
pub mod error;

pub use crate::agent::ClawAgent;
pub use crate::config::load_config;
pub use crate::core::{Generator, Plan, Planner, VerificationResult, Verifier};
pub use crate::error::MiniClawError;