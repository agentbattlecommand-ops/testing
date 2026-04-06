//! Integration tests for TaskTUI.
//!
//! These tests exercise the public API across module boundaries, verifying
//! end-to-end flows: persistence round-trips, edge-case navigation, and the
//! full add → complete → delete lifecycle.

use tasktui::{
    app::InputMode,
    storage::{load_tasks_from, save_tasks_to},
    App, Task,
};
use tempfile::tempdir;

// ---------------------------------------------------------------------------
// Helper
// ---------------------------------------------------------------------------

fn add_task(app: &mut App, desc: &str) {
    app.input = desc.to_string();
    app.add_task();
}

// ---------------------------------------------------------------------------
// Acceptance criterion 1: No file on startup → empty app
// ---------------------------------------------------------------------------

#[test]
fn test_integration_no_file_app_new_is_empty() {
    let app = App::new();
    assert!(app.tasks.is_empty());
    assert_eq!(app.selected, 0);
    assert_eq!(app.mode, InputMode::Normal);
}

// ---------------------------------------------------------------------------
// Acceptance criterion 2: Add task flow
// ---------------------------------------------------------------------------

#[test]
fn test_integration_add_task_full_flow() {
    let mut app = App::new();
    // Simulate entering editing mode
    app.mode = InputMode::Editing;
    app.input = "Buy milk".to_string();
    app.add_task();

    assert_eq!(app.tasks.len(), 1);
    assert_eq!(app.tasks[0].id, 1);
    assert_eq!(app.tasks[0].description, "Buy milk");
    assert!(!app.tasks[0].completed);
    assert_eq!(app.mode, InputMode::Normal);
    assert!(app.input.is_empty());
}

// ---------------------------------------------------------------------------
// Acceptance criterion 3: Complete task
// ---------------------------------------------------------------------------

#[test]
fn test_integration_complete_task() {
    let mut app = App::new();
    add_task(&mut app, "Exercise");
    app.selected = 0;
    app.toggle_selected();
    assert!(app.tasks[0].completed);

    // Toggle back
    app.toggle_selected();
    assert!(!app.tasks[0].completed);
}

// ---------------------------------------------------------------------------
// Acceptance criterion 4: Delete task
// ---------------------------------------------------------------------------

#[test]
fn test_integration_delete_task() {
    let mut app = App::new();
    add_task(&mut app, "Task A");
    add_task(&mut app, "Task B");
    app.selected = 0;
    app.delete_selected();

    assert_eq!(app.tasks.len(), 1);
    assert_eq!(app.tasks[0].description, "Task B");
}

// ---------------------------------------------------------------------------
// Acceptance criterion 5: Graceful quit
// ---------------------------------------------------------------------------

#[test]
fn test_integration_quit_flag() {
    let mut app = App::new();
    assert!(!app.should_quit);
    app.should_quit = true;
    assert!(app.should_quit);
}

// ---------------------------------------------------------------------------
// Acceptance criterion 6: Persistence round-trip
// ---------------------------------------------------------------------------

#[test]
fn test_integration_persistence_roundtrip() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("tasks.json");

    // Build state, save, reload and compare.
    let mut app = App::new();
    add_task(&mut app, "Alpha");
    add_task(&mut app, "Beta");
    app.selected = 1;
    app.toggle_selected(); // complete "Beta"

    save_tasks_to(&app.tasks, &path).unwrap();
    let loaded = load_tasks_from(&path).unwrap();

    assert_eq!(loaded, app.tasks);
    assert!(!loaded[0].completed);
    assert!(loaded[1].completed);
}

// ---------------------------------------------------------------------------
// Edge case: Empty list navigation
// ---------------------------------------------------------------------------

#[test]
fn test_integration_empty_list_navigation_no_panic() {
    let mut app = App::new();
    app.next();
    app.previous();
    app.toggle_selected();
    app.delete_selected();
    assert_eq!(app.selected, 0);
    assert!(app.tasks.is_empty());
}

// ---------------------------------------------------------------------------
// Edge case: Empty / whitespace description
// ---------------------------------------------------------------------------

#[test]
fn test_integration_empty_description_rejected() {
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
fn test_integration_whitespace_description_rejected() {
    let mut app = App::new();
    app.input = "    ".to_string();
    app.add_task();
    assert!(app.tasks.is_empty());
    assert_eq!(
        app.status_message,
        Some("Description cannot be empty".to_string())
    );
}

// ---------------------------------------------------------------------------
// Edge case: Selected index adjustment after delete
// ---------------------------------------------------------------------------

#[test]
fn test_integration_delete_adjusts_selected_to_last() {
    let mut app = App::new();
    add_task(&mut app, "A");
    add_task(&mut app, "B");
    add_task(&mut app, "C");
    app.selected = 2; // last item
    app.delete_selected();
    assert_eq!(app.tasks.len(), 2);
    assert_eq!(app.selected, 1); // clamped
}

// ---------------------------------------------------------------------------
// Edge case: ID gap after delete
// ---------------------------------------------------------------------------

#[test]
fn test_integration_id_does_not_reuse_after_delete() {
    let mut app = App::new();
    add_task(&mut app, "First");
    add_task(&mut app, "Second");
    add_task(&mut app, "Third");
    // Delete second (id=2)
    app.selected = 1;
    app.delete_selected();
    // Add new task
    add_task(&mut app, "Fourth");
    let ids: Vec<u32> = app.tasks.iter().map(|t| t.id).collect();
    // ID 2 must NOT be reused
    assert!(!ids.contains(&2));
    // New task has id = max(1,3) + 1 = 4
    assert_eq!(app.tasks.last().unwrap().id, 4);
}

// ---------------------------------------------------------------------------
// Edge case: Multiple toggles are idempotent over two operations
// ---------------------------------------------------------------------------

#[test]
fn test_integration_double_toggle_is_identity() {
    let mut app = App::new();
    add_task(&mut app, "Idempotent");
    app.selected = 0;
    let original_completed = app.tasks[0].completed;
    app.toggle_selected();
    app.toggle_selected();
    assert_eq!(app.tasks[0].completed, original_completed);
}

// ---------------------------------------------------------------------------
// Edge case: Status message lifecycle
// ---------------------------------------------------------------------------

#[test]
fn test_integration_status_message_lifecycle() {
    let mut app = App::new();
    assert!(app.status_message.is_none());
    app.update_status("Hello".to_string());
    assert_eq!(app.status_message, Some("Hello".to_string()));
    app.clear_status();
    assert!(app.status_message.is_none());
}

// ---------------------------------------------------------------------------
// Storage: save overwrites
// ---------------------------------------------------------------------------

#[test]
fn test_integration_save_overwrites_previous() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("tasks.json");

    let original = vec![Task::new(1, "Original".into())];
    save_tasks_to(&original, &path).unwrap();

    let replacement = vec![Task::new(2, "Replacement".into())];
    save_tasks_to(&replacement, &path).unwrap();

    let loaded = load_tasks_from(&path).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, 2);
    assert_eq!(loaded[0].description, "Replacement");
}

// ---------------------------------------------------------------------------
// Storage: malformed JSON
// ---------------------------------------------------------------------------

#[test]
fn test_integration_malformed_json_returns_error() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("bad.json");
    std::fs::write(&path, b"not valid json").unwrap();
    let result = load_tasks_from(&path);
    assert!(result.is_err());
}

// ---------------------------------------------------------------------------
// Storage: nonexistent file
// ---------------------------------------------------------------------------

#[test]
fn test_integration_nonexistent_file_returns_empty() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("does_not_exist.json");
    let result = load_tasks_from(&path).unwrap();
    assert!(result.is_empty());
}

// ---------------------------------------------------------------------------
// Navigation: wrapping
// ---------------------------------------------------------------------------

#[test]
fn test_integration_navigation_wraps_forward() {
    let mut app = App::new();
    add_task(&mut app, "A");
    add_task(&mut app, "B");
    app.selected = 1; // last
    app.next();
    assert_eq!(app.selected, 0); // wrapped
}

#[test]
fn test_integration_navigation_wraps_backward() {
    let mut app = App::new();
    add_task(&mut app, "A");
    add_task(&mut app, "B");
    app.selected = 0; // first
    app.previous();
    assert_eq!(app.selected, 1); // wrapped to end
}

// ---------------------------------------------------------------------------
// Task: PartialEq and Clone
// ---------------------------------------------------------------------------

#[test]
fn test_integration_task_eq_and_clone() {
    let t1 = Task::new(1, "Test".into());
    let t2 = t1.clone();
    assert_eq!(t1, t2);
}

#[test]
fn test_integration_task_ne_after_toggle() {
    let mut t1 = Task::new(1, "Test".into());
    let t2 = t1.clone();
    t1.toggle();
    assert_ne!(t1, t2);
}