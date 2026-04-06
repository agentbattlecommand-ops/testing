//! Sled-backed persistent storage layer.
//!
//! Uses three sled trees:
//! - `msgs`     : `queue_name\0msg_id_bytes` → serialized [`Message`]
//! - `idx`      : `queue_name\0idempotency_key` → `msg_id_bytes` (16 bytes)
//! - `inflight` : `queue_name\0msg_id_bytes` → `expiry_ts` (u64 big-endian)

use std::time::{SystemTime, UNIX_EPOCH};

use bincode::config::standard;
use sled::Tree;
use tracing::warn;
use uuid::Uuid;

use crate::error::Error;
use crate::types::{Message, MessageId};

/// Sled-backed storage engine.
pub struct Storage {
    /// Raw sled database handle.
    pub(crate) db: sled::Db,
    /// Tree storing serialized messages, keyed by `queue\0msg_id`.
    msgs: Tree,
    /// Tree storing idempotency index, keyed by `queue\0idem_key`.
    idx: Tree,
    /// Tree storing inflight metadata, keyed by `queue\0msg_id`.
    inflight: Tree,
}

// ── key helpers ─────────────────────────────────────────────────────────────

fn msg_key(queue: &str, id: MessageId) -> Vec<u8> {
    let mut k = queue.as_bytes().to_vec();
    k.push(0);
    k.extend_from_slice(id.as_bytes());
    k
}

fn idx_key(queue: &str, idem_key: &str) -> Vec<u8> {
    let mut k = queue.as_bytes().to_vec();
    k.push(0);
    k.extend_from_slice(idem_key.as_bytes());
    k
}

fn inflight_key(queue: &str, id: MessageId) -> Vec<u8> {
    msg_key(queue, id)
}

/// Scan prefix for a queue: `queue_name\0`.
fn queue_prefix(queue: &str) -> Vec<u8> {
    let mut p = queue.as_bytes().to_vec();
    p.push(0);
    p
}

// ── Storage impl ─────────────────────────────────────────────────────────────

impl Storage {
    /// Open (or create) a sled database at `config.data_dir` and return a [`Storage`].
    pub fn open(config: &crate::config::Config) -> Result<Self, Error> {
        let db = sled::open(&config.data_dir)?;
        let msgs = db.open_tree(b"msgs")?;
        let idx = db.open_tree(b"idx")?;
        let inflight = db.open_tree(b"inflight")?;
        Ok(Self {
            db,
            msgs,
            idx,
            inflight,
        })
    }

    /// Persist a [`Message`] to the `msgs` tree.
    pub fn write_message(&self, msg: &Message) -> Result<(), Error> {
        let key = msg_key(&msg.queue, msg.id);
        let value = bincode::serde::encode_to_vec(msg, standard())?;
        self.msgs.insert(key, value)?;
        Ok(())
    }

    /// Read a [`Message`] back from storage, returning `None` if not found.
    ///
    /// # Errors
    /// Returns [`Error::Serialization`] if the stored bytes are corrupt.
    pub fn read_message(&self, queue: &str, id: MessageId) -> Result<Option<Message>, Error> {
        let key = msg_key(queue, id);
        match self.msgs.get(&key)? {
            None => Ok(None),
            Some(bytes) => {
                let (msg, _) =
                    bincode::serde::decode_from_slice::<Message, _>(&bytes, standard())
                        .map_err(|e| Error::Serialization(e.to_string()))?;
                Ok(Some(msg))
            }
        }
    }

    /// Check whether an idempotency key has been registered for the given queue.
    /// Returns `Ok(Some(MessageId))` if the key exists.
    pub fn check_idempotency(
        &self,
        queue: &str,
        idem_key: &str,
    ) -> Result<Option<MessageId>, Error> {
        let key = idx_key(queue, idem_key);
        match self.idx.get(&key)? {
            None => Ok(None),
            Some(bytes) => {
                if bytes.len() != 16 {
                    return Err(Error::Internal(
                        "corrupt idempotency index entry".to_string(),
                    ));
                }
                let mut arr = [0u8; 16];
                arr.copy_from_slice(&bytes);
                Ok(Some(Uuid::from_bytes(arr)))
            }
        }
    }

    /// Register an idempotency key → message-id mapping.
    pub fn set_idempotency(
        &self,
        queue: &str,
        idem_key: &str,
        msg_id: MessageId,
    ) -> Result<(), Error> {
        let key = idx_key(queue, idem_key);
        self.idx.insert(key, msg_id.as_bytes().as_ref())?;
        Ok(())
    }

    /// Mark a message as inflight with the given expiry Unix timestamp (seconds).
    pub fn mark_inflight(
        &self,
        queue: &str,
        msg_id: MessageId,
        expiry_ts: u64,
    ) -> Result<(), Error> {
        let key = inflight_key(queue, msg_id);
        let value = expiry_ts.to_be_bytes();
        self.inflight.insert(key, value.as_ref())?;
        Ok(())
    }

    /// Retrieve the expiry timestamp for an inflight message, if any.
    pub fn get_inflight(&self, queue: &str, msg_id: MessageId) -> Result<Option<u64>, Error> {
        let key = inflight_key(queue, msg_id);
        match self.inflight.get(&key)? {
            None => Ok(None),
            Some(bytes) => {
                if bytes.len() != 8 {
                    return Err(Error::Internal("corrupt inflight entry".to_string()));
                }
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&bytes);
                Ok(Some(u64::from_be_bytes(arr)))
            }
        }
    }

    /// Remove an inflight entry, effectively making the message visible again
    /// (used after ACK or manual removal).
    pub fn remove_inflight(&self, queue: &str, msg_id: MessageId) -> Result<(), Error> {
        let key = inflight_key(queue, msg_id);
        self.inflight.remove(key)?;
        Ok(())
    }

    /// Mark a message as permanently acked by removing it from the msgs tree.
    pub fn mark_acked(&self, queue: &str, msg_id: MessageId) -> Result<(), Error> {
        let key = msg_key(queue, msg_id);
        self.msgs.remove(key)?;
        self.remove_inflight(queue, msg_id)?;
        Ok(())
    }

    /// Return the oldest visible (non-inflight or expired-inflight) message in a queue.
    ///
    /// "Visible" means either:
    /// - not currently inflight, **or**
    /// - inflight but the visibility window has expired (`expiry_ts <= now_ts`).
    pub fn get_next_visible(
        &self,
        queue: &str,
        now_ts: u64,
    ) -> Result<Option<Message>, Error> {
        let prefix = queue_prefix(queue);
        for result in self.msgs.scan_prefix(&prefix) {
            let (key, value) = result?;
            // Extract msg_id from key (last 16 bytes after the null separator)
            if key.len() < prefix.len() + 16 {
                warn!("Skipping malformed msgs key (too short)");
                continue;
            }
            let id_bytes = &key[prefix.len()..prefix.len() + 16];
            let mut arr = [0u8; 16];
            arr.copy_from_slice(id_bytes);
            let msg_id = Uuid::from_bytes(arr);

            // Check inflight status
            if let Some(expiry_ts) = self.get_inflight(queue, msg_id)? {
                if expiry_ts > now_ts {
                    // Still inflight — skip
                    continue;
                }
                // Expired inflight — clear the stale entry so it becomes visible
                self.remove_inflight(queue, msg_id)?;
            }

            // Deserialize and return this message
            let (msg, _) =
                bincode::serde::decode_from_slice::<Message, _>(&value, standard())
                    .map_err(|e| Error::Serialization(e.to_string()))?;
            return Ok(Some(msg));
        }
        Ok(None)
    }

    /// Return the current Unix timestamp in seconds.
    pub fn now_ts() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
}