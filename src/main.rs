//! `mq-forged` — lightweight persistent message queue broker.

use anyhow::Context;
use clap::Parser;
use tracing::info;

use mq_forge::{Broker, Config};
use mq_forge::cli::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    info!(
        data_dir = %cli.data_dir.display(),
        port = cli.port,
        visibility_timeout_secs = cli.visibility_timeout_secs,
        "Starting mq-forged"
    );

    let config = Config::new(cli.data_dir, cli.visibility_timeout_secs);

    let broker = Broker::new(config).context("Failed to initialise broker")?;

    broker
        .run_server(cli.port)
        .await
        .context("Server error")?;

    Ok(())
}