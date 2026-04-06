//! Core domain types for mq-forge.

use serde::{Deserialize, Serialize};

/// Unique identifier for a [`Message`]. Uses UUIDv7 for time-ordered sorting.
pub type MessageId = uuid::Uuid;

/// An immutable persisted message record.
#[derive(Serialize, Deserialize, PartialEq, Eq, Clone, Debug)]
pub struct Message {
    /// Unique message identifier (UUIDv7).
    pub id: MessageId,

    /// Name of the queue this message belongs to.
    pub queue: String,

    /// Raw message payload bytes.
    pub payload: Vec<u8>,

    /// Optional producer-supplied idempotency key.
    pub idempotency_key: Option<String>,

    /// Unix timestamp (seconds) when the message was created.
    pub created_at: u64,
}

/// A message returned to a consumer, containing only the fields needed for processing.
#[derive(Serialize, Deserialize, PartialEq, Eq, Clone, Debug)]
pub struct ConsumedMessage {
    /// The message identifier, required for ACK.
    pub id: MessageId,

    /// Raw message payload bytes.
    pub payload: Vec<u8>,
}