//! Configuration for the mq-forge broker.

use std::path::PathBuf;

/// Runtime configuration for the [`crate::Broker`].
#[derive(PartialEq, Debug, Clone)]
pub struct Config {
    /// Directory where sled will persist data.
    pub data_dir: PathBuf,

    /// Default message visibility timeout in seconds.
    /// After this duration, an un-acked message becomes eligible for redelivery.
    pub default_visibility_timeout_secs: u64,
}

impl Config {
    /// Create a new [`Config`] with the given data directory and default visibility timeout.
    pub fn new(data_dir: impl Into<PathBuf>, default_visibility_timeout_secs: u64) -> Self {
        Self {
            data_dir: data_dir.into(),
            default_visibility_timeout_secs,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("./data"),
            default_visibility_timeout_secs: 30,
        }
    }
}