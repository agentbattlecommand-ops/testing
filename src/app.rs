//! Application state, modes, and business logic.

use crate::storage::{load_tasks, save_tasks};
use crate::task::Task;

/// Represents the current input mode of the application.
#[derive(PartialEq, Eq, Debug, Clone)]
pub enum InputMode {
    /// Normal navigation mode.
    Normal,
    /// Text input mode for adding a new task.
    Editing,
}

/// The central application state struct.
///
/// Holds all mutable state for the TUI: task list, selection cursor,
/// text input buffer, current mode, status messages, and quit flag.
pub struct App {
    /// The list of all tasks.
    pub tasks: Vec<Task>,
    /// Index of the currently selected task.
    pub selected: usize,
    /// The current text input buffer (used when adding a task).
    pub input: String,
    /// The current input mode.
    pub mode: InputMode,
    /// An optional status message to display in the status bar.
    pub status_message: Option<String>,
    /// When `true`, the application will exit on the next loop iteration.
    pub should_quit: bool,
}

impl App {
    /// Create a new `App` with empty state.
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            selected: 0,
            input: String::new(),
            mode: InputMode::Normal,
            status_message: None,
            should_quit: false,
        }
    }

    /// Load application state from `tasks.json`.
    ///
    /// If the file does not exist, an empty app is returned and an empty
    /// `tasks.json` is created. If the file exists but is malformed, an
    /// app with an empty task list is returned and a status message is set.
    pub fn load() -> anyhow::Result<Self> {
        let mut app = Self::new();
        match load_tasks() {
            Ok(tasks) => {
                app.tasks = tasks;
            }
            Err(e) => {
                // Distinguish "file not found" (create empty) from real parse errors.
                let msg = format!("{}", e);
                if msg.contains("Failed to read tasks.json") || is_not_found_error(&e) {
                    // File doesn't exist or empty — start fresh, create the file.
                    save_tasks(&[]).ok();
                } else {
                    app.status_message =
                        Some("Failed to load tasks.json — starting with empty list".to_string());
                }
            }
        }
        Ok(app)
    }

    /// Persist the current task list to `tasks.json`.
    pub fn save(&self) -> anyhow::Result<()> {
        save_tasks(&self.tasks)
    }

    /// Add a task using the current `input` buffer.
    ///
    /// Rejects empty or whitespace-only descriptions by setting a status
    /// message. On success, resets `input` and returns to `Normal` mode.
    pub fn add_task(&mut self) {
        let description = self.input.trim().to_string();
        if description.is_empty() {
            self.status_message = Some("Description cannot be empty".to_string());
            return;
        }
        let next_id = self
            .tasks
            .iter()
            .map(|t| t.id)
            .max()
            .unwrap_or(0)
            + 1;
        let task = Task::new(next_id, description);
        self.tasks.push(task);
        self.input.clear();
        self.mode = InputMode::Normal;
        self.status_message = None;
    }

    /// Toggle the completion state of the currently selected task.
    ///
    /// Does nothing if the task list is empty.
    pub fn toggle_selected(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        if let Some(task) = self.tasks.get_mut(self.selected) {
            task.toggle();
        }
    }

    /// Delete the currently selected task.
    ///
    /// Adjusts `selected` so it stays in bounds after deletion.
    /// Does nothing if the task list is empty.
    pub fn delete_selected(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        if self.selected < self.tasks.len() {
            self.tasks.remove(self.selected);
        }
        // Clamp selected to valid range.
        if !self.tasks.is_empty() && self.selected >= self.tasks.len() {
            self.selected = self.tasks.len() - 1;
        } else if self.tasks.is_empty() {
            self.selected = 0;
        }
    }

    /// Move selection to the next task, wrapping around at the end.
    pub fn next(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.tasks.len();
    }

    /// Move selection to the previous task, wrapping around at the beginning.
    pub fn previous(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        if self.selected == 0 {
            self.selected = self.tasks.len() - 1;
        } else {
            self.selected -= 1;
        }
    }

    /// Set the status message.
    pub fn update_status(&mut self, msg: String) {
        self.status_message = Some(msg);
    }

    /// Clear the current status message.
    pub fn clear_status(&mut self) {
        self.status_message = None;
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if an `anyhow::Error` wraps a `std::io::ErrorKind::NotFound`.
fn is_not_found_error(err: &anyhow::Error) -> bool {
    if let Some(io_err) = err.downcast_ref::<std::io::Error>() {
        return io_err.kind() == std::io::ErrorKind::NotFound;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_task(app: &mut App, desc: &str) {
        app.input = desc.to_string();
        app.add_task();
    }

    #[test]
    fn test_app_new_has_empty_state() {
        let app = App::new();
        assert!(app.tasks.is_empty());
        assert_eq!(app.selected, 0);
        assert!(app.input.is_empty());
        assert_eq!(app.mode, InputMode::Normal);
        assert!(app.status_message.is_none());
        assert!(!app.should_quit);
    }

    #[test]
    fn test_app_add_task_with_valid_description() {
        let mut app = App::new();
        app.input = "Buy milk".to_string();
        app.add_task();
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(app.tasks[0].id, 1);
        assert_eq!(app.tasks[0].description, "Buy milk");
        assert!(!app.tasks[0].completed);
        assert!(app.input.is_empty());
        assert_eq!(app.mode, InputMode::Normal);
    }

    #[test]
    fn test_app_add_task_assigns_incrementing_ids() {
        let mut app = App::new();
        add_task(&mut app, "First");
        add_task(&mut app, "Second");
        add_task(&mut app, "Third");
        assert_eq!(app.tasks[0].id, 1);
        assert_eq!(app.tasks[1].id, 2);
        assert_eq!(app.tasks[2].id, 3);
    }

    #[test]
    fn test_app_add_task_empty_description_rejected() {
        let mut app = App::new();
        app.input = "".to_string();
        app.add_task();
        assert!(app.tasks.is_empty());
        assert_eq!(
            app.status_message,
            Some("Description cannot be empty".to_string())
        );
    }

    #[test]
    fn test_app_add_task_whitespace_only_description_rejected() {
        let mut app = App::new();
        app.input = "   \t  ".to_string();
        app.add_task();
        assert!(app.tasks.is_empty());
        assert_eq!(
            app.status_message,
            Some("Description cannot be empty".to_string())
        );
    }

    #[test]
    fn test_app_add_task_id_continues_after_gap() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        add_task(&mut app, "C");
        // Tasks have ids 1, 2, 3
        app.selected = 1;
        app.delete_selected(); // removes id=2
        add_task(&mut app, "D");
        assert_eq!(app.tasks.last().unwrap().id, 4);
    }

    #[test]
    fn test_app_toggle_selected_task() {
        let mut app = App::new();
        app.input = "Task".to_string();
        app.add_task();
        app.selected = 0;
        app.toggle_selected();
        assert!(app.tasks[0].completed);
    }

    #[test]
    fn test_app_toggle_selected_on_empty_list_no_panic() {
        let mut app = App::new();
        app.toggle_selected();
        assert!(app.tasks.is_empty());
    }

    #[test]
    fn test_app_delete_selected_task() {
        let mut app = App::new();
        app.input = "Delete me".to_string();
        app.add_task();
        app.selected = 0;
        app.delete_selected();
        assert!(app.tasks.is_empty());
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn test_app_delete_selected_on_empty_list_no_panic() {
        let mut app = App::new();
        app.delete_selected();
        assert!(app.tasks.is_empty());
    }

    #[test]
    fn test_app_delete_last_item_adjusts_selected() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        add_task(&mut app, "C");
        app.selected = 2;
        app.delete_selected();
        assert_eq!(app.tasks.len(), 2);
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn test_app_delete_middle_item_keeps_selected() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        add_task(&mut app, "C");
        app.selected = 1;
        app.delete_selected();
        assert_eq!(app.tasks.len(), 2);
        assert_eq!(app.selected, 1);
        assert_eq!(app.tasks[1].description, "C");
    }

    #[test]
    fn test_app_next_increments_selected() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        add_task(&mut app, "C");
        app.selected = 0;
        app.next();
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn test_app_next_wraps_at_end() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        app.selected = 1;
        app.next();
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn test_app_next_on_empty_list_no_panic() {
        let mut app = App::new();
        app.next();
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn test_app_previous_decrements_selected() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        add_task(&mut app, "C");
        app.selected = 2;
        app.previous();
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn test_app_previous_wraps_at_beginning() {
        let mut app = App::new();
        add_task(&mut app, "A");
        add_task(&mut app, "B");
        app.selected = 0;
        app.previous();
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn test_app_previous_on_empty_list_no_panic() {
        let mut app = App::new();
        app.previous();
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn test_app_update_status_sets_message() {
        let mut app = App::new();
        app.update_status("Something happened".to_string());
        assert_eq!(
            app.status_message,
            Some("Something happened".to_string())
        );
    }

    #[test]
    fn test_app_clear_status_removes_message() {
        let mut app = App::new();
        app.update_status("Temporary".to_string());
        app.clear_status();
        assert!(app.status_message.is_none());
    }

    #[test]
    fn test_app_add_task_returns_to_normal_mode() {
        let mut app = App::new();
        app.mode = InputMode::Editing;
        app.input = "Task".to_string();
        app.add_task();
        assert_eq!(app.mode, InputMode::Normal);
    }
}