//! Axum router construction and server startup.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};
use tracing::info;

use crate::broker::Broker;
use crate::error::Error;
use crate::handlers::{ack, consume, produce};

/// Build the Axum [`Router`] for the message queue REST API.
pub fn build_router(broker: Arc<Broker>) -> Router {
    Router::new()
        .route("/queues/{name}/produce", post(produce))
        .route("/queues/{name}/consume", get(consume))
        .route("/acks", post(ack))
        .with_state(broker)
}

/// Start the HTTP server, binding to `0.0.0.0:{port}`.
///
/// Consumes the [`Broker`] and wraps it in an [`Arc`] for shared handler access.
pub async fn run(broker: Broker, port: u16) -> Result<(), Error> {
    let broker = Arc::new(broker);
    let router = build_router(broker);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("mq-forged listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(Error::Io)?;

    axum::serve(listener, router).await.map_err(Error::Io)?;
    Ok(())
}