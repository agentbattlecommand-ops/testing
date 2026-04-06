//! Configuration loading from `MiniClaw.toml`.
//!
//! If the configuration file is missing, sensible defaults are returned.
//! Malformed TOML returns [`MiniClawError::Toml`].

use crate::error::MiniClawError;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tracing::{debug, warn};

/// Top-level configuration for a mini-claw project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MiniClawConfig {
    /// Agent-level configuration.
    #[serde(default)]
    pub agent: AgentConfig,
    /// Planner-level configuration.
    #[serde(default)]
    pub planner: PlannerConfig,
}

impl Default for MiniClawConfig {
    fn default() -> Self {
        Self {
            agent: AgentConfig::default(),
            planner: PlannerConfig::default(),
        }
    }
}

/// Agent section of `MiniClaw.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Which backend to use: `"mock"` (default) or `"template"`.
    #[serde(default = "default_backend")]
    pub backend: String,
}

fn default_backend() -> String {
    "mock".to_string()
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            backend: default_backend(),
        }
    }
}

/// Planner section of `MiniClaw.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerConfig {
    /// Maximum number of steps the planner should produce.
    #[serde(default = "default_max_steps")]
    pub max_steps: u8,
}

fn default_max_steps() -> u8 {
    10
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            max_steps: default_max_steps(),
        }
    }
}

/// Load configuration from `path`.
///
/// - If `path` does not exist, returns [`MiniClawConfig::default()`].
/// - If the file is empty, returns [`MiniClawConfig::default()`].
/// - If the file contains malformed TOML, returns [`MiniClawError::Toml`].
///
/// # Errors
/// Returns [`MiniClawError::Toml`] for parse errors.
/// Returns [`MiniClawError::Io`] for unexpected I/O errors (not `NotFound`).
pub fn load_config(path: impl AsRef<Path>) -> crate::error::Result<MiniClawConfig> {
    let path = path.as_ref();

    match std::fs::read_to_string(path) {
        Ok(contents) => {
            debug!("Loaded config from {:?}", path);
            if contents.trim().is_empty() {
                warn!("Config file {:?} is empty — using defaults", path);
                return Ok(MiniClawConfig::default());
            }
            let config: MiniClawConfig =
                toml::from_str(&contents).map_err(MiniClawError::Toml)?;
            Ok(config)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            warn!(
                "Config file {:?} not found — using defaults",
                path
            );
            Ok(MiniClawConfig::default())
        }
        Err(e) => Err(MiniClawError::Io(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp_toml(contents: &str) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        f.flush().unwrap();
        f
    }

    // UT-23
    #[test]
    fn test_load_config_valid_toml() {
        let f = write_temp_toml(
            r#"
[agent]
backend = "mock"

[planner]
max_steps = 10
"#,
        );
        let result = load_config(f.path());
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        let config = result.unwrap();
        assert_eq!(config.agent.backend, "mock");
    }

    // UT-24
    #[test]
    fn test_load_config_missing_file_returns_defaults() {
        let result = load_config("/tmp/nonexistent_mini_claw_test_config_12345.toml");
        assert!(result.is_ok(), "expected Ok for missing file");
        let config = result.unwrap();
        // Default backend must be "mock" or "template"
        assert!(
            config.agent.backend == "mock" || config.agent.backend == "template",
            "unexpected default backend: {}",
            config.agent.backend
        );
    }

    // UT-25
    #[test]
    fn test_load_config_malformed_toml_returns_error() {
        let f = write_temp_toml("[agent\nbackend = !!!");
        let result = load_config(f.path());
        assert!(result.is_err(), "expected Err for malformed TOML");
        let err = result.unwrap_err();
        assert!(
            matches!(err, MiniClawError::Toml(_)),
            "expected MiniClawError::Toml, got {:?}",
            err
        );
        let display = format!("{}", err);
        assert!(
            display.contains("TOML")
                || display.to_lowercase().contains("parse")
                || display.to_lowercase().contains("expected"),
            "expected TOML/parse/expected in error message: {}",
            display
        );
    }

    // UT-26
    #[test]
    fn test_load_config_empty_file_returns_defaults() {
        let f = write_temp_toml("");
        let result = load_config(f.path());
        assert!(result.is_ok(), "expected Ok for empty file");
        let config = result.unwrap();
        assert_eq!(config.agent.backend, "mock");
        assert_eq!(config.planner.max_steps, 10);
    }
}