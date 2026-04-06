//! CLI argument parsing and subcommand definitions using Clap.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// p2psync: Minimal LAN peer-to-peer file sync tool.
#[derive(Parser, Debug)]
#[command(name = "p2psync", version, about = "Minimal LAN P2P file sync")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize a directory for p2psync (generates keys and PSK).
    Init {
        /// The directory to initialize.
        #[arg(default_value = ".")]
        dir: PathBuf,
    },

    /// Start the daemon: UDP discovery + continuous sync + file watcher.
    Daemon {
        /// Path to the config file (defaults to .p2psync/config.toml in current dir).
        #[arg(short, long)]
        config: Option<PathBuf>,
    },

    /// Perform a one-shot manual sync without starting a watcher.
    Sync {
        /// Path to the config file (defaults to .p2psync/config.toml in current dir).
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
}

impl Cli {
    /// Parse CLI arguments from the environment.
    pub fn parse_args() -> Self {
        Self::parse()
    }

    /// Resolve the config path from an optional override.
    ///
    /// Falls back to `./.p2psync/config.toml` if `None`.
    pub fn resolve_config_path(config: Option<PathBuf>) -> PathBuf {
        config.unwrap_or_else(|| {
            PathBuf::from(".")
                .join(crate::config::CONFIG_SUBDIR)
                .join(crate::config::CONFIG_FILE)
        })
    }
}