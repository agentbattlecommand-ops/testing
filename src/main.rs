//! Binary entry-point: initialises tracing, builds the router, and binds the
//! TCP listener.

use realtime_task_api::{build_router, store::AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() {
    // Initialise structured tracing.  RUST_LOG controls the filter.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new("realtime_task_api=debug,tower_http=debug,info")
        }))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let state = AppState::new();
    let app = build_router(state);

    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!("Listening on {addr}");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}