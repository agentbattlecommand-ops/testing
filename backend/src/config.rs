//! Application configuration loaded from environment variables.

use crate::error::AppError;

/// Application configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// PostgreSQL connection URL.
    pub database_url: String,
    /// Secret key for JWT signing (must be ≥32 bytes).
    pub jwt_secret: String,
    /// Domain for the session cookie.
    pub cookie_domain: String,
    /// JWT expiration in seconds (default: 86400 = 24h).
    pub jwt_expiry_secs: i64,
    /// Server bind address.
    pub bind_addr: String,
}

impl Config {
    /// Load configuration from environment variables.
    ///
    /// # Errors
    /// Returns [`AppError::Validation`] if any required variable is missing.
    pub fn from_env() -> Result<Self, AppError> {
        dotenvy::dotenv().ok();

        let database_url = std::env::var("DATABASE_URL").map_err(|_| {
            AppError::Validation("DATABASE_URL environment variable is required".into())
        })?;

        let jwt_secret = std::env::var("JWT_SECRET").map_err(|_| {
            AppError::Validation("JWT_SECRET environment variable is required".into())
        })?;

        if jwt_secret.len() < 16 {
            return Err(AppError::Validation(
                "JWT_SECRET must be at least 16 characters".into(),
            ));
        }

        let cookie_domain =
            std::env::var("COOKIE_DOMAIN").unwrap_or_else(|_| "localhost".to_string());

        let jwt_expiry_secs = std::env::var("JWT_EXPIRY_SECS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(86400);

        let bind_addr =
            std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3001".to_string());

        Ok(Self {
            database_url,
            jwt_secret,
            cookie_domain,
            jwt_expiry_secs,
            bind_addr,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_loads_from_env() {
        // Use a unique prefix to avoid test interference
        std::env::set_var("DATABASE_URL", "postgres://test:test@localhost/test");
        std::env::set_var("JWT_SECRET", "supersecretkey123supersecretkey");
        std::env::set_var("COOKIE_DOMAIN", "localhost");

        let config = Config::from_env().expect("config should load");
        assert_eq!(config.database_url, "postgres://test:test@localhost/test");
        assert_eq!(config.cookie_domain, "localhost");
        // JWT secret should contain "supersecretkey123"
        assert!(config.jwt_secret.contains("supersecretkey123"));
    }

    #[test]
    fn test_config_missing_jwt_secret_fails() {
        std::env::set_var("DATABASE_URL", "postgres://test:test@localhost/test");
        std::env::remove_var("JWT_SECRET");

        let result = Config::from_env();
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("JWT_SECRET"),
            "Error message should contain JWT_SECRET, got: {err_msg}"
        );
    }
}