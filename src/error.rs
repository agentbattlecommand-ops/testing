//! Unified error type for p2psync.

/// All errors that can occur within p2psync.
#[derive(thiserror::Error, Debug)]
pub enum P2pSyncError {
    /// Wraps [`std::io::Error`].
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Cryptographic failure (key exchange, AEAD, etc.).
    #[error("Crypto error: {0}")]
    Crypto(String),

    /// Serialization or deserialization failure.
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// UDP/TCP discovery failure.
    #[error("Discovery error: {0}")]
    Discovery(String),

    /// Conflicting file detected (will be renamed).
    #[error("Conflict detected for file: {0}")]
    Conflict(String),

    /// File watcher failure.
    #[error("Watcher error: {0}")]
    Watcher(String),

    /// Configuration error.
    #[error("Config error: {0}")]
    Config(String),

    /// Wire protocol violation.
    #[error("Protocol error: {0}")]
    Protocol(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_io_variant_from_std_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");
        let err: P2pSyncError = io_err.into();
        assert!(matches!(err, P2pSyncError::Io(_)));
        let msg = err.to_string();
        assert!(msg.contains("IO error") || msg.contains("file gone"));
    }

    #[test]
    fn test_error_crypto_variant_message() {
        let err = P2pSyncError::Crypto("PSK mismatch".to_string());
        let s = err.to_string();
        assert!(s.contains("PSK mismatch") || s.contains("Crypto"));
    }

    #[test]
    fn test_error_conflict_variant() {
        let err = P2pSyncError::Conflict("file.txt".to_string());
        assert!(err.to_string().contains("file.txt"));
    }

    #[test]
    fn test_error_serialization_variant() {
        let err = P2pSyncError::Serialization("bad bytes".to_string());
        assert!(err.to_string().contains("Serialization") || err.to_string().contains("bad bytes"));
    }

    #[test]
    fn test_error_config_variant() {
        let err = P2pSyncError::Config("missing field".to_string());
        assert!(err.to_string().contains("Config") || err.to_string().contains("missing field"));
    }

    #[test]
    fn test_error_discovery_variant() {
        let err = P2pSyncError::Discovery("timeout".to_string());
        assert!(err.to_string().contains("Discovery") || err.to_string().contains("timeout"));
    }

    #[test]
    fn test_error_watcher_variant() {
        let err = P2pSyncError::Watcher("inotify fail".to_string());
        assert!(err.to_string().contains("Watcher") || err.to_string().contains("inotify fail"));
    }

    #[test]
    fn test_error_protocol_variant() {
        let err = P2pSyncError::Protocol("unexpected EOF".to_string());
        assert!(err.to_string().contains("Protocol") || err.to_string().contains("unexpected EOF"));
    }
}