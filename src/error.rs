//! Error types for the `datetime-utils` library.

/// All errors that can occur in `datetime-utils` operations.
#[derive(Debug, thiserror::Error)]
pub enum DateTimeError {
    /// Wraps a `chrono::ParseError` from a failed parse attempt.
    #[error("Failed to parse date/time: {0}")]
    Parse(#[from] chrono::ParseError),

    /// The input string was structurally parseable but represents an invalid
    /// calendar date or time (e.g. February 30, hour 25).
    #[error("Invalid date or time: {0}")]
    InvalidDate(String),

    /// The supplied format string is not supported or recognised.
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    /// An unexpected internal condition occurred.
    #[error("Internal error: {0}")]
    Internal(String),
}