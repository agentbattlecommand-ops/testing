//! `tempconv` — A CLI temperature converter between Celsius, Fahrenheit, and Kelvin.
//!
//! # Modules
//! - [`cli`] — Argument parsing via Clap
//! - [`converter`] — Conversion logic and output formatting
//! - [`error`] — Custom error types

pub mod cli;
pub mod converter;
pub mod error;

pub use cli::Cli;
pub use converter::{convert_temperature, format_output, parse_unit, Unit};
pub use error::Error;