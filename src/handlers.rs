//! Axum route handlers for the REST API.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::broker::Broker;
use crate::error::Error;

// ── Shared state ─────────────────────────────────────────────────────────────

/// Axum application state wrapping the [`Broker`].
pub type AppState = Arc<Broker>;

// ── Request / Response types ─────────────────────────────────────────────────

/// Request body for the produce endpoint.
#[derive(PartialEq, Debug, Deserialize)]
pub struct ProduceRequest {
    /// Base64-encoded payload bytes.
    pub payload: String,
    /// Optional producer-supplied idempotency key.
    pub idempotency_key: Option<String>,
}

/// Response body for the produce endpoint.
#[derive(PartialEq, Debug, Serialize)]
pub struct ProduceResponse {
    /// The assigned (or deduplicated) message ID.
    pub message_id: String,
}

/// Response body for the consume endpoint.
#[derive(PartialEq, Debug, Serialize)]
pub struct ConsumeResponse {
    /// Message ID — must be used in the ACK call.
    pub message_id: String,
    /// Base64-encoded payload.
    pub payload: String,
}

/// Request body for the ACK endpoint.
#[derive(PartialEq, Debug, Deserialize)]
pub struct AckRequest {
    /// Name of the queue the message belongs to.
    pub queue_name: String,
    /// Message ID to acknowledge.
    pub message_id: String,
}

/// Response body for the ACK endpoint.
#[derive(PartialEq, Debug, Serialize)]
pub struct AckResponse {
    /// `true` if the message was successfully acked.
    pub acked: bool,
}

// ── Error response helper ─────────────────────────────────────────────────────

/// Convert a library [`Error`] to an appropriate HTTP response.
fn error_response(err: Error) -> Response {
    let (status, message) = match &err {
        Error::QueueNotFound(name) => (
            StatusCode::NOT_FOUND,
            format!("queue not found: {name}"),
        ),
        Error::DuplicateIdempotency(key) => (
            StatusCode::CONFLICT,
            format!("idempotency key already used: {key}"),
        ),
        Error::Config(msg) => (StatusCode::BAD_REQUEST, format!("configuration error: {msg}")),
        Error::InvalidMessageId => (StatusCode::BAD_REQUEST, "invalid message id".to_string()),
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("internal error: {err}"),
        ),
    };
    (status, Json(json!({ "error": message }))).into_response()
}

// ── Handlers ──────────────────────────────────────────────────────────────────

/// `POST /queues/{name}/produce`
///
/// Produce a message onto a named queue.
pub async fn produce(
    State(broker): State<AppState>,
    Path(queue_name): Path<String>,
    Json(req): Json<ProduceRequest>,
) -> Response {
    let payload = match base64_decode(&req.payload) {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("invalid base64 payload: {e}") })),
            )
                .into_response()
        }
    };

    match broker
        .produce(queue_name, payload, req.idempotency_key)
        .await
    {
        Ok(msg_id) => (
            StatusCode::CREATED,
            Json(ProduceResponse {
                message_id: msg_id.to_string(),
            }),
        )
            .into_response(),
        Err(e) => error_response(e),
    }
}

/// `GET /queues/{name}/consume`
///
/// Consume the next available message from a named queue.
/// Returns 204 No Content when the queue is empty.
pub async fn consume(
    State(broker): State<AppState>,
    Path(queue_name): Path<String>,
) -> Response {
    let timeout = broker.config().default_visibility_timeout_secs;
    match broker.consume(queue_name, timeout).await {
        Ok(None) => StatusCode::NO_CONTENT.into_response(),
        Ok(Some(msg)) => (
            StatusCode::OK,
            Json(ConsumeResponse {
                message_id: msg.id.to_string(),
                payload: base64_encode(&msg.payload),
            }),
        )
            .into_response(),
        Err(e) => error_response(e),
    }
}

/// `POST /acks`
///
/// Acknowledge a previously consumed message.
pub async fn ack(
    State(broker): State<AppState>,
    Json(req): Json<AckRequest>,
) -> Response {
    let msg_id = match Uuid::parse_str(&req.message_id) {
        Ok(id) => id,
        Err(_) => return error_response(Error::InvalidMessageId),
    };

    match broker.ack(req.queue_name, msg_id).await {
        Ok(acked) => (StatusCode::OK, Json(AckResponse { acked })).into_response(),
        Err(e) => error_response(e),
    }
}

// ── Base64 helpers (no external dep needed — use std) ────────────────────────

fn base64_encode(data: &[u8]) -> String {
    use std::fmt::Write;
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let chunks = data.chunks(3);
    for chunk in chunks {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        let _ = write!(out, "{}", TABLE[(b0 >> 2) as usize] as char);
        let _ = write!(out, "{}", TABLE[((b0 & 3) << 4 | b1 >> 4) as usize] as char);
        if chunk.len() > 1 {
            let _ = write!(out, "{}", TABLE[((b1 & 0xf) << 2 | b2 >> 6) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            let _ = write!(out, "{}", TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    const TABLE: [i8; 256] = {
        let mut t = [-1i8; 256];
        let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut i = 0usize;
        while i < chars.len() {
            t[chars[i] as usize] = i as i8;
            i += 1;
        }
        t
    };

    let bytes = s.as_bytes();
    if bytes.len() % 4 != 0 {
        return Err("invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut i = 0;
    while i < bytes.len() {
        let v0 = TABLE[bytes[i] as usize];
        let v1 = TABLE[bytes[i + 1] as usize];
        let v2 = if bytes[i + 2] == b'=' {
            0i8
        } else {
            TABLE[bytes[i + 2] as usize]
        };
        let v3 = if bytes[i + 3] == b'=' {
            0i8
        } else {
            TABLE[bytes[i + 3] as usize]
        };

        if v0 < 0 || v1 < 0 || v2 < 0 || v3 < 0 {
            return Err(format!("invalid base64 character at position {i}"));
        }

        out.push((v0 as u8) << 2 | (v1 as u8) >> 4);
        if bytes[i + 2] != b'=' {
            out.push((v1 as u8) << 4 | (v2 as u8) >> 2);
        }
        if bytes[i + 3] != b'=' {
            out.push((v2 as u8) << 6 | v3 as u8);
        }
        i += 4;
    }
    Ok(out)
}