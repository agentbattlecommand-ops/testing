//! Top-level broker that manages multiple named queues.

use std::sync::Arc;

use dashmap::DashMap;
use tracing::instrument;

use crate::config::Config;
use crate::error::Error;
use crate::queue::Queue;
use crate::storage::Storage;
use crate::types::{ConsumedMessage, MessageId};

/// The central broker owning shared storage and a map of named queues.
pub struct Broker {
    /// Shared sled-backed storage engine.
    storage: Arc<Storage>,
    /// Map of queue name → [`Queue`] handle.
    queues: DashMap<String, Queue>,
    /// Broker configuration.
    config: Config,
}

impl Broker {
    /// Create a new [`Broker`] from the given [`Config`].
    ///
    /// # Errors
    /// - [`Error::Config`] if `data_dir` is empty or otherwise invalid before opening sled.
    /// - [`Error::Storage`] if sled fails to open the database.
    pub fn new(config: Config) -> Result<Self, Error> {
        // Validate data_dir
        let dir_str = config.data_dir.to_string_lossy();
        if dir_str.trim().is_empty() {
            return Err(Error::Config(
                "data_dir must not be empty".to_string(),
            ));
        }

        let storage = Arc::new(Storage::open(&config)?);
        Ok(Self {
            storage,
            queues: DashMap::new(),
            config,
        })
    }

    /// Obtain (or lazily create) a [`Queue`] by name.
    ///
    /// Queue names containing `\0` are rejected to prevent key-collision attacks.
    fn get_or_create_queue(&self, queue_name: &str) -> Result<(), Error> {
        if queue_name.contains('\0') {
            return Err(Error::Config(format!(
                "queue name must not contain null bytes: {:?}",
                queue_name
            )));
        }
        if queue_name.is_empty() {
            return Err(Error::Config("queue name must not be empty".to_string()));
        }
        if !self.queues.contains_key(queue_name) {
            let q = Queue::new(queue_name, Arc::clone(&self.storage));
            self.queues.insert(queue_name.to_string(), q);
        }
        Ok(())
    }

    /// Produce a message onto the named queue, respecting idempotency.
    ///
    /// If `idempotency_key` was previously used for this queue, the same [`MessageId`]
    /// is returned and no duplicate message is stored.
    #[instrument(skip(self, payload), fields(queue = %queue_name))]
    pub async fn produce(
        &self,
        queue_name: String,
        payload: Vec<u8>,
        idempotency_key: Option<String>,
    ) -> Result<MessageId, Error> {
        self.get_or_create_queue(&queue_name)?;
        let id = self
            .queues
            .get(&queue_name)
            .ok_or_else(|| Error::Internal("queue disappeared after creation".to_string()))?
            .produce(payload, idempotency_key)?;
        Ok(id)
    }

    /// Consume the next visible message from the named queue.
    ///
    /// Returns `Ok(None)` if the queue is empty or all messages are inflight.
    /// Auto-creates the queue if it does not yet exist.
    #[instrument(skip(self), fields(queue = %queue_name))]
    pub async fn consume(
        &self,
        queue_name: String,
        visibility_timeout_secs: u64,
    ) -> Result<Option<ConsumedMessage>, Error> {
        self.get_or_create_queue(&queue_name)?;
        let msg = self
            .queues
            .get(&queue_name)
            .ok_or_else(|| Error::Internal("queue disappeared after creation".to_string()))?
            .consume(visibility_timeout_secs)?;
        Ok(msg)
    }

    /// Acknowledge a message by its ID, removing it permanently from the queue.
    ///
    /// Returns `Ok(true)` on success, `Ok(false)` if the ID is unknown or already acked.
    #[instrument(skip(self), fields(queue = %queue_name))]
    pub async fn ack(
        &self,
        queue_name: String,
        message_id: MessageId,
    ) -> Result<bool, Error> {
        self.get_or_create_queue(&queue_name)?;
        let result = self
            .queues
            .get(&queue_name)
            .ok_or_else(|| Error::Internal("queue disappeared after creation".to_string()))?
            .ack(message_id)?;
        Ok(result)
    }

    /// Start the HTTP server on the given port, consuming `self`.
    pub async fn run_server(self, port: u16) -> Result<(), Error> {
        crate::server::run(self, port).await
    }

    /// Expose a reference to the broker's config (used by handlers).
    pub fn config(&self) -> &Config {
        &self.config
    }
}