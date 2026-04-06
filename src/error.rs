//! Custom error types for `tempconv`.

/// All errors that can occur in `tempconv`.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The provided unit string is not one of C, F, or K.
    #[error("Invalid unit: '{0}'. Use C, F, or K (case insensitive)")]
    InvalidUnit(String),

    /// The provided value string cannot be parsed as a number.
    #[error("Invalid numeric value: '{0}'")]
    InvalidValue(String),

    /// A Clap argument parsing error (e.g., missing required arguments).
    #[error("Failed to parse arguments: {0}")]
    Clap(#[from] clap::Error),

    /// A catch-all for other errors.
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}