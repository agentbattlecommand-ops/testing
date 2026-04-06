//! WebSocket upgrade handler and per-connection event forwarding loop.

use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::Response,
};
use tokio::sync::broadcast;
use tracing::{debug, warn};

use crate::{models::TaskEvent, store::AppState};

/// Axum handler that upgrades an HTTP connection to WebSocket and spawns a
/// task that forwards [`TaskEvent`]s to the client as JSON text frames.
///
/// Late-joining clients receive no message history.  Slow clients that fall
/// behind the broadcast channel capacity will have their lagged events logged
/// and skipped.
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> Response {
    let rx = state.subscribe();
    ws.on_upgrade(move |socket| handle_socket(socket, rx))
}

/// Forward broadcast events to a single WebSocket client until the socket
/// closes or an unrecoverable error occurs.
async fn handle_socket(
    mut socket: WebSocket,
    mut rx: broadcast::Receiver<TaskEvent>,
) {
    loop {
        match rx.recv().await {
            Ok(event) => {
                let json = match serde_json::to_string(&event) {
                    Ok(s) => s,
                    Err(e) => {
                        warn!("Failed to serialize TaskEvent: {e}");
                        continue;
                    }
                };
                if socket.send(Message::Text(json.into())).await.is_err() {
                    // Client disconnected — exit cleanly.
                    debug!("WebSocket client disconnected");
                    break;
                }
            }
            Err(broadcast::error::RecvError::Lagged(n)) => {
                // The client is too slow; skip missed events.
                warn!("WebSocket client lagged by {n} messages — skipping");
            }
            Err(broadcast::error::RecvError::Closed) => {
                // The broadcast channel was closed (server shutting down).
                debug!("Broadcast channel closed, closing WebSocket");
                break;
            }
        }
    }
}