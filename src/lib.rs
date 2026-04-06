//! # p2psync
//!
//! A minimal LAN-only peer-to-peer file sync tool with UDP discovery,
//! X25519+ChaCha20Poly1305 E2E encryption, and vector clocks.

pub mod cli;
pub mod config;
pub mod error;
pub mod types;
pub mod crypto;
pub mod discovery;
pub mod protocol;
pub mod vector_clock;
pub mod watcher;
pub mod sync;

pub use error::P2pSyncError;
pub use types::*;
pub use config::Config;
pub use crypto::EncryptedChannel;
pub use vector_clock::VectorClock;

use std::path::PathBuf;

/// Initialize a sync directory, creating the config file and generating keys.
///
/// Creates `<dir>/.p2psync/config.toml` with a fresh PSK and X25519 keypair.
pub async fn initialize(dir: PathBuf) -> Result<(), P2pSyncError> {
    Config::initialize(&dir)?;
    println!("Initialized p2psync in {:?}", dir);
    Ok(())
}

/// Start the daemon: UDP discovery + continuous sync + file watcher.
///
/// Loads config from `config_path`, then runs discovery and sync in a loop.
pub async fn start_daemon(config_path: PathBuf) -> Result<(), P2pSyncError> {
    let config = Config::load(&config_path)?;
    tracing::info!("Starting daemon with sync dir: {:?}", config.sync_dir);

    let config = std::sync::Arc::new(config);

    // Start the sync engine
    let sync_engine = sync::SyncEngine::new(config.clone()).await?;

    // Run discovery and sync concurrently
    let discovery_config = config.clone();
    let discovery_handle = tokio::spawn(async move {
        if let Err(e) = discovery::run_discovery(discovery_config).await {
            tracing::error!("Discovery error: {}", e);
        }
    });

    let sync_handle = tokio::spawn(async move {
        if let Err(e) = sync_engine.run().await {
            tracing::error!("Sync engine error: {}", e);
        }
    });

    tokio::select! {
        _ = discovery_handle => {},
        _ = sync_handle => {},
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Shutting down daemon...");
        }
    }

    Ok(())
}

/// Perform a one-shot sync without starting a long-running watcher or broadcaster.
///
/// Loads config, performs a single manifest exchange with all known peers, then exits.
pub async fn run_oneshot_sync(config_path: PathBuf) -> Result<(), P2pSyncError> {
    let config = Config::load(&config_path)?;
    tracing::info!("Running one-shot sync with sync dir: {:?}", config.sync_dir);

    let config = std::sync::Arc::new(config);
    let engine = sync::SyncEngine::new(config).await?;
    engine.oneshot_sync().await?;

    Ok(())
}