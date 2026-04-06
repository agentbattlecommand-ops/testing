//! Per-queue business logic: produce, consume, and ack.

use std::sync::Arc;

use tracing::{debug, instrument};
use uuid::Uuid;

use crate::error::Error;
use crate::storage::Storage;
use crate::types::{ConsumedMessage, MessageId};
use crate::types::Message;

/// A logical FIFO queue backed by [`Storage`].
///
/// Multiple [`Queue`] instances may share the same [`Storage`] (different queue names).
pub struct Queue {
    /// Logical name of this queue.
    name: String,
    /// Shared storage engine.
    storage: Arc<Storage>,
}

impl Queue {
    /// Create a new [`Queue`] handle.
    pub fn new(name: impl Into<String>, storage: Arc<Storage>) -> Self {
        Self {
            name: name.into(),
            storage,
        }
    }

    /// Produce a message onto this queue.
    ///
    /// If `idempotency_key` is `Some(k)` and `k` was previously used for this queue,
    /// returns the original [`MessageId`] without writing a new message.
    #[instrument(skip(self, payload), fields(queue = %self.name))]
    pub fn produce(
        &self,
        payload: Vec<u8>,
        idempotency_key: Option<String>,
    ) -> Result<MessageId, Error> {
        // Deduplication check
        if let Some(ref key) = idempotency_key {
            if let Some(existing_id) = self.storage.check_idempotency(&self.name, key)? {
                debug!(msg_id = %existing_id, "Idempotency hit — returning existing message id");
                return Ok(existing_id);
            }
        }

        let now = Storage::now_ts();
        let id = Uuid::now_v7();
        let msg = Message {
            id,
            queue: self.name.clone(),
            payload,
            idempotency_key: idempotency_key.clone(),
            created_at: now,
        };

        self.storage.write_message(&msg)?;

        if let Some(ref key) = idempotency_key {
            self.storage.set_idempotency(&self.name, key, id)?;
        }

        debug!(msg_id = %id, "Produced message");
        Ok(id)
    }

    /// Consume the next visible message from this queue.
    ///
    /// Returns `Ok(None)` if no message is currently available.
    /// Marks the returned message as inflight with the given visibility timeout.
    #[instrument(skip(self), fields(queue = %self.name))]
    pub fn consume(&self, visibility_timeout_secs: u64) -> Result<Option<ConsumedMessage>, Error> {
        let now = Storage::now_ts();
        match self.storage.get_next_visible(&self.name, now)? {
            None => Ok(None),
            Some(msg) => {
                let expiry = now + visibility_timeout_secs;
                self.storage.mark_inflight(&self.name, msg.id, expiry)?;
                debug!(msg_id = %msg.id, expiry, "Consumed message, marked inflight");
                Ok(Some(ConsumedMessage {
                    id: msg.id,
                    payload: msg.payload,
                }))
            }
        }
    }

    /// Acknowledge a message, permanently removing it from the queue.
    ///
    /// Returns `Ok(true)` if the message was inflight and successfully acked.
    /// Returns `Ok(false)` if the message ID is not currently inflight
    /// (not found, already acked, or expired and requeued).
    #[instrument(skip(self), fields(queue = %self.name))]
    pub fn ack(&self, message_id: MessageId) -> Result<bool, Error> {
        match self.storage.get_inflight(&self.name, message_id)? {
            None => {
                debug!(msg_id = %message_id, "ACK rejected — message not inflight");
                Ok(false)
            }
            Some(_expiry) => {
                self.storage.mark_acked(&self.name, message_id)?;
                debug!(msg_id = %message_id, "ACK accepted — message removed");
                Ok(true)
            }
        }
    }
}