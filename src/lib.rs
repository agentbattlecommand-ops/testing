//! `jp` — Pretty-print JSON with syntax highlighting.
//!
//! # Overview
//! This crate provides a library API for parsing and formatting JSON with
//! optional ANSI color output. The binary `jp` reads from a file or stdin
//! and writes colored (or plain) pretty-printed JSON to stdout.

pub mod args;
pub mod formatter;

pub use args::CliArgs;
pub use formatter::{pretty_print_json, should_use_color};