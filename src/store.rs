//! In-memory task store backed by a `RwLock<HashMap>` with `broadcast` fan-out.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::Utc;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateTask, Task, TaskEvent, TaskStatus, UpdateTask};

/// Capacity of the broadcast channel.  Late-joining receivers will miss events
/// beyond this capacity.
const BROADCAST_CAPACITY: usize = 100;

/// Shared application state threaded through every Axum handler.
///
/// Cheaply cloneable — all clones share the same underlying data.
#[derive(Clone)]
pub struct AppState {
    tasks: Arc<RwLock<HashMap<Uuid, Task>>>,
    tx: broadcast::Sender<TaskEvent>,
}

impl AppState {
    /// Construct a new, empty [`AppState`].
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            tx,
        }
    }

    /// Subscribe to the broadcast channel.
    ///
    /// Late joiners do **not** receive past events.
    pub fn subscribe(&self) -> broadcast::Receiver<TaskEvent> {
        self.tx.subscribe()
    }

    /// Create a new task and broadcast a `"task_created"` event.
    ///
    /// Returns an `AppError::InvalidInput` if the title is empty.
    pub async fn create_task(&self, payload: CreateTask) -> Result<Task, AppError> {
        let title = payload.title.trim().to_string();
        if title.is_empty() {
            return Err(AppError::InvalidInput(
                "Title cannot be empty".into(),
            ));
        }

        let task = Task {
            id: Uuid::new_v4(),
            title,
            status: TaskStatus::Pending,
            updated_at: Utc::now(),
        };

        {
            let mut guard = self.tasks.write().await;
            guard.insert(task.id, task.clone());
        }

        let event = TaskEvent {
            event: "task_created".into(),
            task: Some(task.clone()),
            task_id: None,
        };
        // Ignore send errors — there may be zero subscribers.
        let _ = self.tx.send(event);

        Ok(task)
    }

    /// Return all tasks in an unspecified order.
    pub async fn list_tasks(&self) -> Vec<Task> {
        let guard = self.tasks.read().await;
        guard.values().cloned().collect()
    }

    /// Update fields of an existing task and broadcast a `"task_updated"` event.
    pub async fn update_task(
        &self,
        id: Uuid,
        payload: UpdateTask,
    ) -> Result<Task, AppError> {
        let mut guard = self.tasks.write().await;
        let task = guard
            .get_mut(&id)
            .ok_or(AppError::TaskNotFound(id))?;

        if let Some(title) = payload.title {
            let title = title.trim().to_string();
            if title.is_empty() {
                return Err(AppError::InvalidInput(
                    "Title cannot be empty".into(),
                ));
            }
            task.title = title;
        }
        if let Some(status) = payload.status {
            task.status = status;
        }
        task.updated_at = Utc::now();

        let updated = task.clone();
        drop(guard);

        let event = TaskEvent {
            event: "task_updated".into(),
            task: Some(updated.clone()),
            task_id: None,
        };
        let _ = self.tx.send(event);

        Ok(updated)
    }

    /// Delete a task and broadcast a `"task_deleted"` event carrying only the
    /// task UUID.
    pub async fn delete_task(&self, id: Uuid) -> Result<(), AppError> {
        {
            let mut guard = self.tasks.write().await;
            if guard.remove(&id).is_none() {
                return Err(AppError::TaskNotFound(id));
            }
        }

        let event = TaskEvent {
            event: "task_deleted".into(),
            task: None,
            task_id: Some(id),
        };
        let _ = self.tx.send(event);

        Ok(())
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CreateTask, TaskStatus, UpdateTask};
    use futures::future::join_all;

    #[tokio::test]
    async fn test_app_state_new() {
        let state = AppState::new();
        assert!(state.list_tasks().await.is_empty());
        let s2 = state.clone();
        assert!(s2.list_tasks().await.is_empty());
    }

    #[tokio::test]
    async fn test_create_task_returns_task_with_pending_status() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Buy milk".into() })
            .await
            .unwrap();
        assert_eq!(task.title, "Buy milk");
        assert_eq!(task.status, TaskStatus::Pending);
        assert!(!task.id.is_nil());
        let delta = Utc::now() - task.updated_at;
        assert!(delta.num_seconds() < 2);
    }

    #[tokio::test]
    async fn test_create_task_appears_in_list() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Item".into() })
            .await
            .unwrap();
        let list = state.list_tasks().await;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, task.id);
    }

    #[tokio::test]
    async fn test_create_multiple_tasks_unique_ids() {
        let state = AppState::new();
        let mut ids = std::collections::HashSet::new();
        for i in 0..5 {
            let t = state
                .create_task(CreateTask { title: format!("Task {i}") })
                .await
                .unwrap();
            ids.insert(t.id);
        }
        assert_eq!(ids.len(), 5);
        assert_eq!(state.list_tasks().await.len(), 5);
    }

    #[tokio::test]
    async fn test_update_task_title() {
        let state = AppState::new();
        let original = state
            .create_task(CreateTask { title: "Original".into() })
            .await
            .unwrap();
        let updated = state
            .update_task(
                original.id,
                UpdateTask {
                    title: Some("Updated".into()),
                    status: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.title, "Updated");
        assert_eq!(updated.status, TaskStatus::Pending);
        assert!(updated.updated_at >= original.updated_at);
    }

    #[tokio::test]
    async fn test_update_task_status() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Task".into() })
            .await
            .unwrap();
        let updated = state
            .update_task(
                task.id,
                UpdateTask {
                    title: None,
                    status: Some(TaskStatus::InProgress),
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.status, TaskStatus::InProgress);
        assert_eq!(updated.title, task.title);
    }

    #[tokio::test]
    async fn test_update_task_both_fields() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Old".into() })
            .await
            .unwrap();
        let updated = state
            .update_task(
                task.id,
                UpdateTask {
                    title: Some("New".into()),
                    status: Some(TaskStatus::Completed),
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.title, "New");
        assert_eq!(updated.status, TaskStatus::Completed);
    }

    #[tokio::test]
    async fn test_update_task_empty_payload_no_change() {
        let state = AppState::new();
        let original = state
            .create_task(CreateTask { title: "Keep".into() })
            .await
            .unwrap();
        let updated = state
            .update_task(original.id, UpdateTask::default())
            .await
            .unwrap();
        assert_eq!(updated.title, original.title);
        assert_eq!(updated.status, original.status);
        assert!(updated.updated_at >= original.updated_at);
    }

    #[tokio::test]
    async fn test_update_nonexistent_task_returns_not_found() {
        let state = AppState::new();
        let random_id = Uuid::new_v4();
        let result = state
            .update_task(
                random_id,
                UpdateTask {
                    title: Some("X".into()),
                    status: None,
                },
            )
            .await;
        match result {
            Err(AppError::TaskNotFound(id)) => assert_eq!(id, random_id),
            other => panic!("Expected TaskNotFound, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_delete_task_success() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Delete me".into() })
            .await
            .unwrap();
        state.delete_task(task.id).await.unwrap();
        assert!(state.list_tasks().await.is_empty());
    }

    #[tokio::test]
    async fn test_delete_nonexistent_task_returns_not_found() {
        let state = AppState::new();
        let random_id = Uuid::new_v4();
        let result = state.delete_task(random_id).await;
        match result {
            Err(AppError::TaskNotFound(id)) => assert_eq!(id, random_id),
            other => panic!("Expected TaskNotFound, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_delete_task_idempotency_check() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Once".into() })
            .await
            .unwrap();
        state.delete_task(task.id).await.unwrap();
        let result = state.delete_task(task.id).await;
        match result {
            Err(AppError::TaskNotFound(id)) => assert_eq!(id, task.id),
            other => panic!("Expected TaskNotFound, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_create_task_broadcasts_event() {
        let state = AppState::new();
        let mut rx = state.subscribe();
        state
            .create_task(CreateTask { title: "Broadcast test".into() })
            .await
            .unwrap();
        let event = rx.recv().await.unwrap();
        assert_eq!(event.event, "task_created");
        assert!(event.task.is_some());
        assert_eq!(event.task.unwrap().title, "Broadcast test");
        assert!(event.task_id.is_none());
    }

    #[tokio::test]
    async fn test_update_task_broadcasts_event() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Watch me".into() })
            .await
            .unwrap();
        let mut rx = state.subscribe();
        state
            .update_task(
                task.id,
                UpdateTask {
                    status: Some(TaskStatus::Completed),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let event = rx.recv().await.unwrap();
        assert_eq!(event.event, "task_updated");
        assert_eq!(event.task.unwrap().status, TaskStatus::Completed);
    }

    #[tokio::test]
    async fn test_delete_task_broadcasts_event() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Bye".into() })
            .await
            .unwrap();
        let id = task.id;
        let mut rx = state.subscribe();
        state.delete_task(id).await.unwrap();
        let event = rx.recv().await.unwrap();
        assert_eq!(event.event, "task_deleted");
        assert!(event.task.is_none());
        assert_eq!(event.task_id, Some(id));
    }

    #[tokio::test]
    async fn test_broadcast_fan_out_multiple_receivers() {
        let state = AppState::new();
        let mut rx1 = state.subscribe();
        let mut rx2 = state.subscribe();
        let mut rx3 = state.subscribe();
        state
            .create_task(CreateTask { title: "Fan".into() })
            .await
            .unwrap();
        let e1 = rx1.recv().await.unwrap();
        let e2 = rx2.recv().await.unwrap();
        let e3 = rx3.recv().await.unwrap();
        assert_eq!(e1.event, "task_created");
        assert_eq!(e2.event, "task_created");
        assert_eq!(e3.event, "task_created");
        let id1 = e1.task.unwrap().id;
        let id2 = e2.task.unwrap().id;
        let id3 = e3.task.unwrap().id;
        assert_eq!(id1, id2);
        assert_eq!(id2, id3);
    }

    #[tokio::test]
    async fn test_broadcast_no_receivers_does_not_panic() {
        let state = AppState::new();
        let task = state
            .create_task(CreateTask { title: "Nobody listening".into() })
            .await;
        assert!(task.is_ok());
    }

    #[tokio::test]
    async fn test_concurrent_creates() {
        let state = AppState::new();
        let handles: Vec<_> = (0..50)
            .map(|i| {
                let s = state.clone();
                tokio::spawn(async move {
                    s.create_task(CreateTask { title: format!("Task {i}") })
                        .await
                        .unwrap()
                })
            })
            .collect();
        let tasks: Vec<Task> = join_all(handles)
            .await
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(tasks.len(), 50);
        let ids: std::collections::HashSet<_> = tasks.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), 50);
        assert_eq!(state.list_tasks().await.len(), 50);
    }
}