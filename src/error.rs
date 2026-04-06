//! Error types for mq-forge.

/// All errors that can occur within the mq-forge library.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// A sled storage-level error.
    #[error("storage error: {0}")]
    Storage(#[from] sled::Error),

    /// A serialization or deserialization error.
    #[error("serialization error: {0}")]
    Serialization(String),

    /// An I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The requested queue was not found.
    #[error("queue not found: {0}")]
    QueueNotFound(String),

    /// An idempotency key has already been used.
    #[error("idempotency key already used: {0}")]
    DuplicateIdempotency(String),

    /// The provided message ID is invalid.
    #[error("invalid message id")]
    InvalidMessageId,

    /// A configuration error.
    #[error("configuration error: {0}")]
    Config(String),

    /// An internal error.
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<bincode::error::EncodeError> for Error {
    fn from(e: bincode::error::EncodeError) -> Self {
        Error::Serialization(e.to_string())
    }
}

impl From<bincode::error::DecodeError> for Error {
    fn from(e: bincode::error::DecodeError) -> Self {
        Error::Serialization(e.to_string())
    }
}