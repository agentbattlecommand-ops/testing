//! Binary entry point for p2psync.

use clap::Parser;
use p2psync::cli::{Cli, Commands};
use std::process;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::filter::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { dir } => p2psync::initialize(dir).await,
        Commands::Daemon { config } => {
            let config_path = Cli::resolve_config_path(config);
            p2psync::start_daemon(config_path).await
        }
        Commands::Sync { config } => {
            let config_path = Cli::resolve_config_path(config);
            p2psync::run_oneshot_sync(config_path).await
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}