//! Filesystem watcher using the `notify` crate.

use crate::error::P2pSyncError;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Debounce window: events within this window for the same path are deduplicated.
const DEBOUNCE_WINDOW: Duration = Duration::from_millis(200);

/// A watched file change event.
#[derive(PartialEq, Debug, Clone)]
pub struct FileChange {
    /// The absolute path of the changed file.
    pub path: PathBuf,
}

/// Watches a directory for file creation and modification events.
///
/// Deduplicates rapid successive events for the same path.
pub struct FileWatcher {
    _watcher: RecommendedWatcher,
    receiver: mpsc::Receiver<FileChange>,
}

impl FileWatcher {
    /// Create a new `FileWatcher` for the given directory.
    ///
    /// Returns a `FileWatcher` whose `recv` method yields deduplicated change events.
    ///
    /// # Errors
    /// Returns `P2pSyncError::Watcher` if the watcher cannot be created.
    pub fn new(dir: &Path) -> Result<Self, P2pSyncError> {
        let (tx, rx) = mpsc::channel::<FileChange>(256);

        // Shared debounce state: path -> last event time
        let debounce_state: Arc<Mutex<HashMap<PathBuf, Instant>>> =
            Arc::new(Mutex::new(HashMap::new()));

        let debounce_state_clone = debounce_state.clone();
        let tx_clone = tx.clone();

        let mut watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
            let event = match result {
                Ok(e) => e,
                Err(e) => {
                    tracing::warn!("Watcher error: {}", e);
                    return;
                }
            };

            // Only react to create/modify events
            match &event.kind {
                EventKind::Create(_) | EventKind::Modify(_) => {}
                _ => return,
            }

            let now = Instant::now();

            if let Ok(mut state) = debounce_state_clone.lock() {
                for path in &event.paths {
                    // Skip directories and hidden config dir
                    if path.is_dir() {
                        continue;
                    }
                    if path
                        .components()
                        .any(|c| c.as_os_str() == ".p2psync")
                    {
                        continue;
                    }

                    // Check debounce window
                    let last = state.get(path).copied();
                    if let Some(last_time) = last {
                        if now.duration_since(last_time) < DEBOUNCE_WINDOW {
                            // Update time but don't resend
                            state.insert(path.clone(), now);
                            continue;
                        }
                    }
                    state.insert(path.clone(), now);

                    if let Err(e) = tx_clone.blocking_send(FileChange { path: path.clone() }) {
                        tracing::warn!("Watcher channel send failed: {}", e);
                    }
                }
            }
        })
        .map_err(|e| P2pSyncError::Watcher(format!("Failed to create watcher: {e}")))?;

        watcher
            .watch(dir, RecursiveMode::Recursive)
            .map_err(|e| P2pSyncError::Watcher(format!("Failed to watch directory: {e}")))?;

        Ok(Self {
            _watcher: watcher,
            receiver: rx,
        })
    }

    /// Receive the next file change event, waiting until one is available.
    pub async fn recv(&mut self) -> Option<FileChange> {
        self.receiver.recv().await
    }
}