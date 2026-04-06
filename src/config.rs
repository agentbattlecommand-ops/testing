//! Application configuration.

/// Central configuration loaded at startup.
#[derive(PartialEq, Debug, Clone)]
pub struct Config {
    /// TCP port to listen on.
    pub port: u16,
    /// SQLite database URL (e.g. `sqlite:todos.db` or `sqlite::memory:`).
    pub db_url: String,
}

impl Config {
    /// Build a `Config` from environment variables with sensible defaults.
    ///
    /// | Variable | Default |
    /// |----------|---------|
    /// | `PORT`   | `3000`  |
    /// | `DATABASE_URL` | `sqlite:todos.db` |
    pub fn from_env() -> Self {
        let port = std::env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(3000);

        let db_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite:todos.db".to_string());

        Self { port, db_url }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 3000,
            db_url: "sqlite:todos.db".to_string(),
        }
    }
}