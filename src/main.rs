//! Application entry point — bootstraps server with graceful shutdown.

use std::net::SocketAddr;

use todo_rest_api::{
    config::Config,
    db::{init_pool, run_migrations},
    routes::create_router,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialise structured logging
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    info!("Connecting to database: {}", config.db_url);

    let pool = init_pool(&config.db_url).await?;
    run_migrations(&pool).await?;

    let app = create_router(pool);
    let addr: SocketAddr = format!("0.0.0.0:{}", config.port).parse()?;

    info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Waits for CTRL+C to trigger graceful shutdown.
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C signal handler");
    tracing::info!("Shutdown signal received");
}