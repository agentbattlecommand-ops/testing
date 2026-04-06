//! Domain models and Data Transfer Objects for the Todo resource.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A persisted Todo item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Todo {
    /// Unique identifier (UUIDv4).
    pub id: Uuid,
    /// Short title of the task.
    pub title: String,
    /// Optional extended description.
    pub description: Option<String>,
    /// Whether the task has been completed.
    pub completed: bool,
    /// ISO-8601 creation timestamp.
    pub created_at: String,
    /// ISO-8601 last-update timestamp.
    pub updated_at: String,
}

/// Payload for creating a new Todo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateTodo {
    /// Title of the todo (must not be empty).
    pub title: String,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
}

/// Payload for updating an existing Todo (all fields optional).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateTodo {
    /// New title, if provided.
    pub title: Option<String>,
    /// New description, if provided.
    pub description: Option<String>,
    /// New completion state, if provided.
    pub completed: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_todo_serialization() {
        let todo = Todo {
            id: Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap(),
            title: "Test".to_string(),
            description: Some("Desc".to_string()),
            completed: false,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        let val = serde_json::to_value(&todo).unwrap();
        assert_eq!(val["id"], "550e8400-e29b-41d4-a716-446655440000");
        assert_eq!(val["title"], "Test");
        assert_eq!(val["description"], "Desc");
        assert_eq!(val["completed"], false);
        assert_eq!(val["created_at"], "2024-01-01T00:00:00Z");
        assert_eq!(val["updated_at"], "2024-01-01T00:00:00Z");
    }

    #[test]
    fn test_todo_deserialization() {
        let json = r#"{"id":"550e8400-e29b-41d4-a716-446655440000","title":"Test","description":null,"completed":true,"created_at":"2024-01-01T00:00:00Z","updated_at":"2024-01-01T00:00:00Z"}"#;
        let todo: Todo = serde_json::from_str(json).unwrap();
        assert!(todo.completed);
        assert!(todo.description.is_none());
        assert_eq!(todo.title, "Test");
    }

    #[test]
    fn test_create_todo_deserialization_with_description() {
        let json = r#"{"title":"Buy milk","description":"2% milk"}"#;
        let payload: CreateTodo = serde_json::from_str(json).unwrap();
        assert_eq!(payload.title, "Buy milk");
        assert_eq!(payload.description, Some("2% milk".to_string()));
    }

    #[test]
    fn test_create_todo_deserialization_without_description() {
        let json = r#"{"title":"Buy milk"}"#;
        let payload: CreateTodo = serde_json::from_str(json).unwrap();
        assert_eq!(payload.title, "Buy milk");
        assert!(payload.description.is_none());
    }

    #[test]
    fn test_update_todo_deserialization_partial() {
        let json = r#"{"completed":true}"#;
        let payload: UpdateTodo = serde_json::from_str(json).unwrap();
        assert_eq!(payload.completed, Some(true));
        assert!(payload.title.is_none());
        assert!(payload.description.is_none());
    }

    #[test]
    fn test_update_todo_deserialization_full() {
        let json = r#"{"title":"Updated","description":"New desc","completed":false}"#;
        let payload: UpdateTodo = serde_json::from_str(json).unwrap();
        assert_eq!(payload.title, Some("Updated".to_string()));
        assert_eq!(payload.description, Some("New desc".to_string()));
        assert_eq!(payload.completed, Some(false));
    }
}