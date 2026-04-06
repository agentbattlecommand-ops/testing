//! Domain models, request/response types, and broadcast payload types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The lifecycle status of a [`Task`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}

/// A task managed by the API.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Task {
    /// Unique identifier.
    pub id: Uuid,
    /// Human-readable title.
    pub title: String,
    /// Current status.
    pub status: TaskStatus,
    /// Timestamp of the last modification (UTC).
    pub updated_at: DateTime<Utc>,
}

/// Payload for creating a new task.
#[derive(PartialEq, Serialize, Deserialize, Clone, Debug)]
pub struct CreateTask {
    /// Task title (must be non-empty).
    pub title: String,
}

/// Payload for updating an existing task.
///
/// All fields are optional; absent fields are left unchanged.
#[derive(PartialEq, Serialize, Deserialize, Clone, Default, Debug)]
pub struct UpdateTask {
    /// New title, if provided.
    pub title: Option<String>,
    /// New status, if provided.
    pub status: Option<TaskStatus>,
}

/// Broadcast payload emitted for every task mutation.
///
/// JSON shape:
/// ```json
/// { "event": "task_created", "task": { ... }, "task_id": null }
/// ```
#[derive(PartialEq, Serialize, Clone, Debug)]
pub struct TaskEvent {
    /// One of `"task_created"`, `"task_updated"`, or `"task_deleted"`.
    pub event: String,
    /// The full task object (present for create/update, absent for delete).
    pub task: Option<Task>,
    /// The task UUID (present for delete events, absent otherwise).
    pub task_id: Option<Uuid>,
}

// ─── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn test_task_status_serialize_pending() {
        let status = TaskStatus::Pending;
        let s = serde_json::to_string(&status).unwrap();
        assert_eq!(s, "\"Pending\"");
        let rt: TaskStatus = serde_json::from_str(&s).unwrap();
        assert_eq!(rt, TaskStatus::Pending);
    }

    #[test]
    fn test_task_status_serialize_in_progress() {
        let status = TaskStatus::InProgress;
        let s = serde_json::to_string(&status).unwrap();
        assert_eq!(s, "\"InProgress\"");
        let rt: TaskStatus = serde_json::from_str(&s).unwrap();
        assert_eq!(rt, TaskStatus::InProgress);
    }

    #[test]
    fn test_task_status_serialize_completed() {
        let status = TaskStatus::Completed;
        let s = serde_json::to_string(&status).unwrap();
        assert_eq!(s, "\"Completed\"");
        let rt: TaskStatus = serde_json::from_str(&s).unwrap();
        assert_eq!(rt, TaskStatus::Completed);
    }

    #[test]
    fn test_task_status_deserialize_invalid() {
        let result = serde_json::from_str::<TaskStatus>("\"Unknown\"");
        assert!(result.is_err(), "Expected Err for unknown variant");
    }

    #[test]
    fn test_create_task_deserialize() {
        let json = r#"{"title": "Buy milk"}"#;
        let result: CreateTask = serde_json::from_str(json).unwrap();
        assert_eq!(result.title, "Buy milk");
    }

    #[test]
    fn test_create_task_missing_title() {
        let json = "{}";
        let result = serde_json::from_str::<CreateTask>(json);
        assert!(result.is_err(), "Expected Err for missing title");
    }

    #[test]
    fn test_update_task_partial_status_only() {
        let json = r#"{"status": "InProgress"}"#;
        let result: UpdateTask = serde_json::from_str(json).unwrap();
        assert_eq!(result.title, None);
        assert_eq!(result.status, Some(TaskStatus::InProgress));
    }

    #[test]
    fn test_update_task_partial_title_only() {
        let json = r#"{"title": "New title"}"#;
        let result: UpdateTask = serde_json::from_str(json).unwrap();
        assert_eq!(result.title, Some("New title".to_string()));
        assert_eq!(result.status, None);
    }

    #[test]
    fn test_update_task_empty_object() {
        let json = "{}";
        let result: UpdateTask = serde_json::from_str(json).unwrap();
        assert_eq!(result.title, None);
        assert_eq!(result.status, None);
    }

    #[test]
    fn test_task_event_serialize_created() {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let task = Task {
            id,
            title: "Test".into(),
            status: TaskStatus::Pending,
            updated_at: now,
        };
        let event = TaskEvent {
            event: "task_created".into(),
            task: Some(task.clone()),
            task_id: None,
        };
        let val = serde_json::to_value(&event).unwrap();
        assert_eq!(val["event"], "task_created");
        assert_eq!(val["task"]["id"], id.to_string());
        assert_eq!(val["task"]["title"], "Test");
        assert_eq!(val["task"]["status"], "Pending");
        assert!(val["task"]["updated_at"].is_string());
        assert!(val["task_id"].is_null());
    }

    #[test]
    fn test_task_event_serialize_deleted() {
        let id = Uuid::new_v4();
        let event = TaskEvent {
            event: "task_deleted".into(),
            task: None,
            task_id: Some(id),
        };
        let val = serde_json::to_value(&event).unwrap();
        assert_eq!(val["event"], "task_deleted");
        assert!(val["task"].is_null());
        assert_eq!(val["task_id"], id.to_string());
    }

    #[test]
    fn test_task_equality() {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let t1 = Task {
            id,
            title: "Same".into(),
            status: TaskStatus::Pending,
            updated_at: now,
        };
        let t2 = t1.clone();
        assert_eq!(t1, t2);

        let t3 = Task {
            title: "Different".into(),
            ..t1.clone()
        };
        assert_ne!(t1, t3);
    }
}