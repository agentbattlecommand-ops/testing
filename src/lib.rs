//! `rwc` — a minimal Rust clone of `wc`.
//!
//! Provides line, word, and Unicode character counting for files and stdin,
//! with classic tabular output and an optional JSON output mode.

pub mod cli;
pub mod counter;
pub mod output;
pub mod stats;

pub use cli::Args;
pub use counter::{count_from_path, count_from_reader};
pub use output::{print_results, OutputMode};
pub use stats::Stats;

/// Application-level errors produced by `rwc`.
#[derive(Debug)]
pub enum AppError {
    /// Wraps any underlying I/O error.
    Io(std::io::Error),
    /// The named file (or stream) contained invalid UTF-8 bytes.
    InvalidUtf8(String),
    /// The specified path does not exist or could not be opened.
    FileNotFound(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O error: {e}"),
            AppError::InvalidUtf8(name) => {
                write!(f, "rwc: '{name}': invalid UTF-8 encoding")
            }
            AppError::FileNotFound(name) => {
                write!(
                    f,
                    "rwc: cannot open '{name}': No such file or directory"
                )
            }
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            _ => None,
        }
    }
}