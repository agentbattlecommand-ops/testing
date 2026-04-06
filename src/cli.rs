//! CLI definition for `mq-forged`.

use std::path::PathBuf;

use clap::Parser;

/// Lightweight persistent message queue broker.
#[derive(Parser, Debug)]
#[command(name = "mq-forged", version, about)]
pub struct Cli {
    /// Directory where queue data is persisted.
    #[arg(long, default_value = "./data")]
    pub data_dir: PathBuf,

    /// TCP port to listen on.
    #[arg(long, default_value_t = 8080)]
    pub port: u16,

    /// Default message visibility timeout in seconds.
    #[arg(long, default_value_t = 30)]
    pub visibility_timeout_secs: u64,
}