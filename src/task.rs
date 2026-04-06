//! Task model and domain logic.

use serde::{Deserialize, Serialize};

/// A single task in the task manager.
///
/// Tasks are identified by a unique auto-incrementing `id`, have a textual
/// `description`, and track whether they have been `completed`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Task {
    /// Unique identifier, auto-incrementing from 1.
    pub id: u32,
    /// Human-readable description of the task.
    pub description: String,
    /// Whether this task has been completed.
    pub completed: bool,
}

impl Task {
    /// Create a new incomplete task with the given id and description.
    ///
    /// # Examples
    /// ```
    /// use tasktui::Task;
    /// let task = Task::new(1, "Buy milk".to_string());
    /// assert_eq!(task.id, 1);
    /// assert!(!task.completed);
    /// ```
    pub fn new(id: u32, description: String) -> Self {
        Self {
            id,
            description,
            completed: false,
        }
    }

    /// Toggle the completion state of this task.
    ///
    /// If the task is completed, it becomes incomplete, and vice versa.
    pub fn toggle(&mut self) {
        self.completed = !self.completed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_new_creates_uncompleted_task() {
        let task = Task::new(1, "Buy milk".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.description, "Buy milk");
        assert!(!task.completed);
    }

    #[test]
    fn test_task_toggle_from_false_to_true() {
        let mut task = Task::new(1, "Test".to_string());
        task.toggle();
        assert!(task.completed);
    }

    #[test]
    fn test_task_toggle_from_true_to_false() {
        let mut task = Task::new(1, "Test".to_string());
        task.toggle();
        task.toggle();
        assert!(!task.completed);
    }

    #[test]
    fn test_task_double_toggle_returns_to_original() {
        let mut task = Task::new(5, "Round trip".to_string());
        task.toggle();
        task.toggle();
        assert!(!task.completed);
    }

    #[test]
    fn test_task_serialize_json() {
        let task = Task::new(1, "Serialize me".to_string());
        let json = serde_json::to_string(&task).unwrap();
        let deserialized: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, task);
    }

    #[test]
    fn test_task_deserialize_json() {
        let json = r#"{"id":42,"description":"From JSON","completed":true}"#;
        let task: Task = serde_json::from_str(json).unwrap();
        assert_eq!(task.id, 42);
        assert_eq!(task.description, "From JSON");
        assert!(task.completed);
    }

    #[test]
    fn test_task_deserialize_missing_field_errors() {
        let json = r#"{"id":1,"description":"Incomplete"}"#;
        let result = serde_json::from_str::<Task>(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_task_clone_is_independent() {
        let mut original = Task::new(1, "Original".to_string());
        let cloned = original.clone();
        original.toggle();
        assert!(original.completed);
        assert!(!cloned.completed);
    }
}