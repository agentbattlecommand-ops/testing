

# TaskTUI — Complete Test Specification

## File: `src/task.rs` — Unit Tests

### Test 1: `test_task_new_creates_uncompleted_task`
- **Setup:** None
- **Action:** `Task::new(1, "Buy milk".to_string())`
- **Assertion:** Returned task has `id == 1`, `description == "Buy milk"`, `completed == false`

### Test 2: `test_task_toggle_from_false_to_true`
- **Setup:** `let mut task = Task::new(1, "Test".to_string());` (completed is false)
- **Action:** `task.toggle()`
- **Assertion:** `task.completed == true`

### Test 3: `test_task_toggle_from_true_to_false`
- **Setup:** `let mut task = Task::new(1, "Test".to_string()); task.toggle();` (completed is now true)
- **Action:** `task.toggle()`
- **Assertion:** `task.completed == false`

### Test 4: `test_task_double_toggle_returns_to_original`
- **Setup:** `let mut task = Task::new(5, "Round trip".to_string());`
- **Action:** `task.toggle(); task.toggle();`
- **Assertion:** `task.completed == false`

### Test 5: `test_task_serialize_json`
- **Setup:** `let task = Task::new(1, "Serialize me".to_string());`
- **Action:** `serde_json::to_string(&task).unwrap()`
- **Assertion:** Result deserializes back via `serde_json::from_str::<Task>(&json).unwrap()` and equals original task (`PartialEq`)

### Test 6: `test_task_deserialize_json`
- **Setup:** `let json = r#"{"id":42,"description":"From JSON","completed":true}"#;`
- **Action:** `serde_json::from_str::<Task>(json).unwrap()`
- **Assertion:** `task.id == 42`, `task.description == "From JSON"`, `task.completed == true`

### Test 7: `test_task_deserialize_missing_field_errors`
- **Setup:** `let json = r#"{"id":1,"description":"Incomplete"}"#;`
- **Action:** `serde_json::from_str::<Task>(json)`
- **Assertion:** Result is `Err(_)` — missing `completed` field

### Test 8: `test_task_clone_is_independent`
- **Setup:** `let mut original = Task::new(1, "Original".to_string());`
- **Action:** `let cloned = original.clone(); original.toggle();`
- **Assertion:** `original.completed == true`, `cloned.completed == false` — clone is unaffected

---

## File: `src/app.rs` — Unit Tests

### Test 9: `test_app_new_has_empty_state`
- **Setup:** None
- **Action:** `App::new()`
- **Assertion:** `app.tasks.is_empty()`, `app.selected == 0`, `app.input.is_empty()`, `app.mode == InputMode::Normal`, `app.status_message.is_none()`, `app.should_quit == false`

### Test 10: `test_app_add_task_with_valid_description`
- **Setup:** `let mut app = App::new(); app.input = "Buy milk".to_string();`
- **Action:** `app.add_task();`
- **Assertion:** `app.tasks.len() == 1`, `app.tasks[0].id == 1`, `app.tasks[0].description == "Buy milk"`, `app.tasks[0].completed == false`, `app.input.is_empty()`, `app.mode == InputMode::Normal`

### Test 11: `test_app_add_task_assigns_incrementing_ids`
- **Setup:** `let mut app = App::new();`
- **Action:** `app.input = "First".to_string(); app.add_task(); app.input = "Second".to_string(); app.add_task(); app.input = "Third".to_string(); app.add_task();`
- **Assertion:** `app.tasks[0].id == 1`, `app.tasks[1].id == 2`, `app.tasks[2].id == 3`

### Test 12: `test_app_add_task_empty_description_rejected`
- **Setup:** `let mut app = App::new(); app.input = "".to_string();`
- **Action:** `app.add_task();`
- **Assertion:** `app.tasks.is_empty()`, `app.status_message == Some("Description cannot be empty".to_string())`

### Test 13: `test_app_add_task_whitespace_only_description_rejected`
- **Setup:** `let mut app = App::new(); app.input = "   \t  ".to_string();`
- **Action:** `app.add_task();`
- **Assertion:** `app.tasks.is_empty()`, `app.status_message == Some("Description cannot be empty".to_string())`

### Test 14: `test_app_add_task_id_continues_after_gap`
- **Setup:** `let mut app = App::new(); app.input = "A".to_string(); app.add_task(); app.input = "B".to_string(); app.add_task(); app.input = "C".to_string(); app.add_task();` — tasks have ids 1,2,3
- **Action:** `app.selected = 1; app.delete_selected();` — removes task with id=2. Then `app.input = "D".to_string(); app.add_task();`
- **Assertion:** The new task's id is `4` (i.e., `max(existing_ids) + 1`), NOT 2. Specifically `app.tasks.last().unwrap().id == 4`

### Test 15: `test_app_toggle_selected_task`
- **Setup:** `let mut app = App::new(); app.input = "Task".to_string(); app.add_task(); app.selected = 0;`
- **Action:** `app.toggle_selected();`
- **Assertion:** `app.tasks[0].completed == true`

### Test 16: `test_app_toggle_selected_on_empty_list_no_panic`
- **Setup:** `let mut app = App::new();` (no tasks)
- **Action:** `app.toggle_selected();`
- **Assertion:** No panic. `app.tasks.is_empty()` still holds. App state unchanged.

### Test 17: `test_app_delete_selected_task`
- **Setup:** `let mut app = App::new(); app.input = "Delete me".to_string(); app.add_task(); app.selected = 0;`
- **Action:** `app.delete_selected();`
- **Assertion:** `app.tasks.is_empty()`, `app.selected == 0`

### Test 18: `test_app_delete_selected_on_empty_list_no_panic`
- **Setup:** `let mut app = App::new();` (no tasks)
- **Action:** `app.delete_selected();`
- **Assertion:** No panic. `app.tasks.is_empty()`.

### Test 19: `test_app_delete_last_item_adjusts_selected`
- **Setup:** `let mut app = App::new();` Add three tasks: "A", "B", "C". Set `app.selected = 2` (last item).
- **Action:** `app.delete_selected();`
- **Assertion:** `app.tasks.len() == 2`, `app.selected == 1` (clamped to `len - 1`)

### Test 20: `test_app_delete_middle_item_keeps_selected`
- **Setup:** `let mut app = App::new();` Add three tasks: "A", "B", "C". Set `app.selected = 1`.
- **Action:** `app.delete_selected();`
- **Assertion:** `app.tasks.len() == 2`, `app.selected == 1` (now pointing at what was "C"), `app.tasks[1].description == "C"`

### Test 21: `test_app_next_increments_selected`
- **Setup:** `let mut app = App::new();` Add "A", "B", "C". `app.selected = 0`.
- **Action:** `app.next();`
- **Assertion:** `app.selected == 1`

### Test 22: `test_app_next_wraps_at_end`
- **Setup:** `let mut app = App::new();` Add "A", "B". `app.selected = 1`.
- **Action:** `app.next();`
- **Assertion:** `app.selected == 0` (wraps to beginning)

### Test 23: `test_app_next_on_empty_list_no_panic`
- **Setup:** `let mut app = App::new();`
- **Action:** `app.next();`
- **Assertion:** No panic. `app.selected == 0`.

### Test 24: `test_app_previous_decrements_selected`
- **Setup:** `let mut app = App::new();` Add "A", "B", "C". `app.selected = 2`.
- **Action:** `app.previous();`
- **Assertion:** `app.selected == 1`

### Test 25: `test_app_previous_wraps_at_beginning`
- **Setup:** `let mut app = App::new();` Add "A", "B". `app.selected = 0`.
- **Action:** `app.previous();`
- **Assertion:** `app.selected == 1` (wraps to end)

### Test 26: `test_app_previous_on_empty_list_no_panic`
- **Setup:** `let mut app = App::new();`
- **Action:** `app.previous();`
- **Assertion:** No panic. `app.selected == 0`.

### Test 27: `test_app_update_status_sets_message`
- **Setup:** `let mut app = App::new();`
- **Action:** `app.update_status("Something happened".to_string());`
- **Assertion:** `app.status_message == Some("Something happened".to_string())`

### Test 28: `test_app_clear_status_removes_message`
- **Setup:** `let mut app = App::new(); app.update_status("Temporary".to_string());`
- **Action:** `app.clear_status();`
- **Assertion:** `app.status_message.is_none()`

### Test 29: `test_app_add_task_returns_to_normal_mode`
- **Setup:** `let mut app = App::new(); app.mode = InputMode::Editing; app.input = "Task".to_string();`
- **Action:** `app.add_task();`
- **Assertion:** `app.mode == InputMode::Normal`

---

## File: `src/storage.rs` — Unit Tests

All storage tests MUST use a temporary directory (via `std::env::temp_dir()` + unique subdirectory or `tempfile` crate concept manually: create a unique directory, `std::env::set_current_dir` is NOT thread-safe so instead we introduce a helper pattern). 

**Important implementation note for the Coder:** To make storage testable, the functions `load_tasks` and `save_tasks` should use the `STORAGE_FILE` constant, but tests must be able to control the file path. The recommended approach: internally have `load_tasks_from(path: &Path)` and `save_tasks_to(tasks: &[Task], path: &Path)`, with `load_tasks()` and `save_tasks()` as thin wrappers that call these with `STORAGE_FILE`. Tests use the `_from`/`_to` variants.

### Test 30: `test_save_tasks_creates_file`
- **Setup:** Create a `tempdir`. Compute path `dir.join("tasks.json")`. No file exists yet.
- **Action:** `save_tasks_to(&[], &path).unwrap();`
- **Assertion:** File exists at `path`. Contents equal `"[]"` (or `"[\n]"` — valid empty JSON array when parsed).

### Test 31: `test_save_and_load_roundtrip_empty`
- **Setup:** Create a `tempdir`, path = `dir.join("tasks.json")`.
- **Action:** `save_tasks_to(&[], &path).unwrap(); let loaded = load_tasks_from(&path).unwrap();`
- **Assertion:** `loaded.is_empty()`

### Test 32: `test_save_and_load_roundtrip_multiple_tasks`
- **Setup:** Create a tempdir and path. Create: `vec![Task::new(1, "Alpha".into()), Task { id: 2, description: "Beta".into(), completed: true }, Task::new(3, "Gamma".into())]`
- **Action:** `save_tasks_to(&tasks, &path).unwrap(); let loaded = load_tasks_from(&path).unwrap();`
- **Assertion:** `loaded == tasks` (using PartialEq). Specifically verify `loaded[1].completed == true`.

### Test 33: `test_load_tasks_nonexistent_file_returns_empty`
- **Setup:** Create a tempdir, path = `dir.join("nonexistent.json")`. File does NOT exist.
- **Action:** `load_tasks_from(&path).unwrap()`
- **Assertion:** Returns empty `Vec<Task>`.

### Test 34: `test_load_tasks_malformed_json_returns_error`
- **Setup:** Create a tempdir, write `"this is not json {{{" ` to `path`.
- **Action:** `let result = load_tasks_from(&path);`
- **Assertion:** `result.is_err()`. The error chain (via `format!("{:?}", err)` or `.to_string()`) contains the context substring `"Failed to read tasks.json"` OR a serde deserialization error message.

### Test 35: `test_load_tasks_empty_file_returns_error_or_empty`
- **Setup:** Create tempdir, write empty string `""` to path.
- **Action:** `let result = load_tasks_from(&path);`
- **Assertion:** Either returns `Err` (empty string is invalid JSON) or handles gracefully by returning empty vec. The architect spec says malformed JSON → status message + empty list, so `Err` is acceptable here.

### Test 36: `test_save_tasks_overwrites_existing_file`
- **Setup:** Create tempdir, path. Save `[Task::new(1, "Old".into())]`. Then save `[Task::new(2, "New".into())]`.
- **Action:** `let loaded = load_tasks_from(&path).unwrap();`
- **Assertion:** `loaded.len() == 1`, `loaded[0].id == 2`, `loaded[0].description == "New"`

### Test 37: `test_save_tasks_produces_valid_json`
- **Setup:** Create tempdir, path. Save `[Task::new(1, "Valid JSON".into())]`.
- **Action:** `let raw = std::fs::read_to_string(&path).unwrap(); let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();`
- **Assertion:** `parsed.is_array()`, array has length 1, `parsed[0]["id"] == 1`, `parsed[0]["description"] == "Valid JSON"`, `parsed[0]["completed"] == false`

---

## File: `src/events.rs` — Unit Tests

These tests create an `App` and simulate crossterm `Event::Key(KeyEvent)` inputs.

Helper needed in tests:
```rust
fn key_event(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

fn char_key(c: char) -> Event {
    key_event(KeyCode::Char(c), KeyModifiers::NONE)
}
```

### Test 38: `test_event_q_in_normal_mode_sets_should_quit`
- **Setup:** `let mut app = App::new(); app.mode = InputMode::Normal;`
- **Action:** `handle_event(&mut app, char_key('q')).unwrap