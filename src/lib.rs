//! ImgForge — High-performance parallel batch image processing CLI.
//!
//! Supports JPEG, PNG, and WebP input formats with resize, thumbnail,
//! and JPEG compression operations executed in parallel via Rayon.

pub mod cli;
pub mod operations;
pub mod processor;
pub mod types;

pub use crate::processor::process_directory;
pub use crate::types::{Config, ForgeError, Operation, ProcessingStats, ThumbnailMode};