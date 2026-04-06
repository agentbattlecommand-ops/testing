//! Custom error types for mini-claw.

/// The unified error type for all mini-claw operations.
#[derive(Debug, thiserror::Error)]
pub enum MiniClawError {
    /// Wraps standard I/O errors.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Wraps TOML deserialization errors.
    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),

    /// Wraps Tera template engine errors.
    #[error("Template error: {0}")]
    Template(#[from] tera::Error),

    /// Returned when the verification phase fails (non-zero exit code, test failure, etc.).
    #[error("Verification failed: {0}")]
    VerificationFailed(String),

    /// Returned when generated code has syntax errors detected before verification.
    #[error("Syntax error: {0}")]
    SyntaxError(String),

    /// Generic backend error.
    #[error("Backend error: {0}")]
    Backend(String),

    /// Returned when an empty or whitespace-only task is provided.
    #[error("Empty task provided")]
    EmptyTask,
}

/// Convenience alias.
pub type Result<T> = std::result::Result<T, MiniClawError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_empty_task_display() {
        let err = MiniClawError::EmptyTask;
        assert_eq!(format!("{}", err), "Empty task provided");
    }

    #[test]
    fn test_error_io_variant_from_std_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");
        let err: MiniClawError = io_err.into();
        let display = format!("{}", err);
        assert!(display.contains("IO error"), "expected 'IO error' in '{}'", display);
        assert!(display.contains("file gone"), "expected 'file gone' in '{}'", display);
        assert!(matches!(err, MiniClawError::Io(_)));
    }

    #[test]
    fn test_error_verification_failed_display() {
        let err = MiniClawError::VerificationFailed("cargo test returned exit code 101".into());
        let display = format!("{}", err);
        assert!(display.contains("Verification failed"));
        assert!(display.contains("cargo test returned exit code 101"));
    }

    #[test]
    fn test_error_syntax_error_display() {
        let err = MiniClawError::SyntaxError("unexpected token `{`".into());
        let display = format!("{}", err);
        assert!(display.contains("Syntax error"));
        assert!(display.contains("unexpected token"));
    }

    #[test]
    fn test_error_backend_display() {
        let err = MiniClawError::Backend("template engine crashed".into());
        let display = format!("{}", err);
        assert!(display.contains("Backend error"));
        assert!(display.contains("template engine crashed"));
    }

    #[test]
    fn test_error_toml_from_deserialization() {
        let result = toml::from_str::<std::collections::HashMap<String, String>>("invalid = [[[");
        assert!(result.is_err());
        let e = result.unwrap_err();
        let err: MiniClawError = e.into();
        assert!(matches!(err, MiniClawError::Toml(_)));
        let display = format!("{}", err);
        assert!(display.contains("TOML error"), "expected 'TOML error' in '{}'", display);
    }

    #[test]
    fn test_error_template_variant_exists() {
        // Create a tera error by rendering with an undefined variable
        let mut tera = tera::Tera::default();
        tera.add_raw_template("t", "{{ undefined_var | required }}").unwrap();
        let ctx = tera::Context::new();
        let tera_err = tera.render("t", &ctx).unwrap_err();
        let err: MiniClawError = tera_err.into();
        assert!(matches!(err, MiniClawError::Template(_)));
        let display = format!("{}", err);
        assert!(display.contains("Template error"));
    }
}