

# TDD Test Plan — `qwen-secretary`

This document is the **binding test contract**. Every test listed below must pass before the implementation is considered complete. Tests are organized by module, then by category.

---

## Unit Tests — `src/storage.rs`

All storage unit tests use `tempfile::TempDir` to create an isolated data directory, then construct `FileStorage` with that path (the Coder MUST provide a `FileStorage::with_path(path: PathBuf) -> Result<Self, SecretaryError>` constructor in addition to `new()` so tests can inject a temp directory; this is the ONE addendum the Tester requires and it is purely a test-support constructor on an existing struct, not a new module or file).

---

### 1. `test_add_note_happy_path`
- **Setup:** Create a `FileStorage` backed by a temp dir. No prior data.
- **Action:** Call `storage.add_note("Buy milk and eggs".to_string())`.
- **Assertion:**
  - Returns `Ok(())`.
  - `storage.list_notes().unwrap()` has exactly 1 element.
  - That element's `content` field equals `"Buy milk and eggs"`.
  - That element's `timestamp` field (a `chrono::NaiveDate` or `DateTime`) is today's date.

### 2. `test_list_notes_empty`
- **Setup:** Fresh `FileStorage` in temp dir.
- **Action:** Call `storage.list_notes()`.
- **Assertion:** Returns `Ok(vec![])` — an empty `Vec<Note>`.

### 3. `test_add_multiple_notes_preserves_order`
- **Setup:** Fresh storage.
- **Action:** Add three notes: `"First"`, `"Second"`, `"Third"`.
- **Assertion:** `list_notes()` returns 3 notes whose `content` fields, in order, are `["First", "Second", "Third"]`.

### 4. `test_add_note_large_content_10000_chars`
- **Setup:** Fresh storage. Construct a `String` of exactly 10,000 `'a'` characters.
- **Action:** `storage.add_note(large_string.clone())`.
- **Assertion:** `Ok(())`. `list_notes().unwrap()[0].content.len() == 10_000`.

### 5. `test_add_todo_returns_id_starting_at_1`
- **Setup:** Fresh storage.
- **Action:** `storage.add_todo("Task A".to_string(), None)`.
- **Assertion:** Returns `Ok(1)`.

### 6. `test_add_multiple_todos_increments_id`
- **Setup:** Fresh storage.
- **Action:** Add three todos: `"A"`, `"B"`, `"C"` (all with `due: None`).
- **Assertion:** Returned IDs are `1`, `2`, `3` respectively.

### 7. `test_add_todo_with_due_date`
- **Setup:** Fresh storage.
- **Action:** `storage.add_todo("Dentist".to_string(), Some(NaiveDate::from_ymd_opt(2025, 12, 25).unwrap()))`.
- **Assertion:** Returns `Ok(1)`. `list_todos().unwrap()[0].due == Some(NaiveDate::from_ymd_opt(2025, 12, 25).unwrap())`. `list_todos().unwrap()[0].title == "Dentist"`.

### 8. `test_list_todos_empty`
- **Setup:** Fresh storage.
- **Action:** `storage.list_todos()`.
- **Assertion:** Returns `Ok(vec![])`.

### 9. `test_complete_todo_existing`
- **Setup:** Fresh storage. Add one todo `"Laundry"`. Capture its ID (should be `1`).
- **Action:** `storage.complete_todo(1)`.
- **Assertion:** Returns `Ok(true)`. `list_todos().unwrap()[0].completed == true`.

### 10. `test_complete_todo_nonexistent_returns_error`
- **Setup:** Fresh storage (no todos).
- **Action:** `storage.complete_todo(42)`.
- **Assertion:** Returns `Err(e)` where `e` is `SecretaryError::TodoNotFound(42)`. Verify via `matches!(result, Err(SecretaryError::TodoNotFound(42)))`.

### 11. `test_complete_todo_already_completed_is_idempotent`
- **Setup:** Fresh storage. Add todo. Complete it once.
- **Action:** Complete the same todo again.
- **Assertion:** Returns `Ok(true)`. The todo is still marked completed. No error.

### 12. `test_save_and_load_round_trip`
- **Setup:** Create storage in temp dir. Add a note `"persist me"` and a todo `"survive restart"`. Call `storage.save()`.
- **Action:** Create a new `FileStorage::with_path()` using the **same** temp dir path (simulating restart). Call `list_notes()` and `list_todos()`.
- **Assertion:**
  - Notes contain exactly one note with content `"persist me"`.
  - Todos contain exactly one todo with title `"survive restart"`.
  - Todo's `completed` field is `false`.

### 13. `test_save_creates_data_directory_if_missing`
- **Setup:** Use `tempfile::TempDir`. Construct a path to a **non-existent subdirectory** inside it: `tmp.path().join("deep/nested")`.
- **Action:** `FileStorage::with_path(nested_path)` and then `storage.save()`.
- **Assertion:** `Ok(())`. The directory and JSON files now exist on disk.

### 14. `test_add_note_empty_string`
- **Setup:** Fresh storage.
- **Action:** `storage.add_note("".to_string())`.
- **Assertion:** `Ok(())`. `list_notes()` returns one note with `content == ""`. (We do NOT reject empty notes — the LLM layer handles UX.)

---

## Unit Tests — `src/types.rs`

### 15. `test_note_serde_round_trip`
- **Setup:** Construct a `Note { content: "hello".into(), timestamp: Utc::now() /* or NaiveDateTime */ }`.
- **Action:** `serde_json::to_string(&note)` then `serde_json::from_str::<Note>(&json)`.
- **Assertion:** Deserialized note equals original.

### 16. `test_todo_serde_round_trip`
- **Setup:** `Todo { id: 7, title: "Buy flowers".into(), due: Some(NaiveDate::from_ymd_opt(2025,2,14).unwrap()), completed: false }`.
- **Action:** Serialize → deserialize.
- **Assertion:** Round-tripped value equals original.

### 17. `test_todo_default_completed_is_false`
- **Setup:** Construct a `Todo` via `add_todo`.
- **Action:** Read the todo back.
- **Assertion:** `completed == false`.

---

## Unit Tests — `src/tools.rs`

### 18. `test_execute_get_current_time`
- **Setup:** Fresh storage.
- **Action:** `execute_tool(ToolCall::GetCurrentTime, &mut storage).await`.
- **Assertion:** Returns `Ok(result)` where `result.output` contains a string matching the regex `\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}`. The date portion matches today's date.

### 19. `test_execute_add_note`
- **Setup:** Fresh storage.
- **Action:** `execute_tool(ToolCall::AddNote { content: "test note".into() }, &mut storage).await`.
- **Assertion:** Returns `Ok(result)`. `result.output` contains `"Note added"` (case-insensitive substring). `storage.list_notes().unwrap().len() == 1`.

### 20. `test_execute_list_notes_empty`
- **Setup:** Fresh storage, no notes.
- **Action:** `execute_tool(ToolCall::ListNotes, &mut storage).await`.
- **Assertion:** `Ok(result)`. `result.output` contains `"no notes"` (case-insensitive).

### 21. `test_execute_add_todo`
- **Setup:** Fresh storage.
- **Action:** `execute_tool(ToolCall::AddTodo { title: "Ship it".into(), due: None }, &mut storage).await`.
- **Assertion:** `Ok(result)`. `result.output` contains `"1"` (the assigned ID). `storage.list_todos().unwrap().len() == 1`.

### 22. `test_execute_list_todos_with_items`
- **Setup:** Fresh storage. Add two todos via `storage.add_todo(...)`.
- **Action:** `execute_tool(ToolCall::ListTodos, &mut storage).await`.
- **Assertion:** `Ok(result)`. `result.output` contains both todo titles.

### 23. `test_execute_complete_todo_success`
- **Setup:** Fresh storage. Add one todo (ID = 1).
- **Action:** `execute_tool(ToolCall::CompleteTodo { id: 1 }, &mut storage).await`.
- **Assertion:** `Ok(result)`. `result.output` contains `"completed"` (case-insensitive). `storage.list_todos().unwrap()[0].completed == true`.

### 24. `test_execute_complete_todo_not_found`
- **Setup:** Fresh storage (empty).
- **Action:** `execute_tool(ToolCall::CompleteTodo { id: 99 }, &mut storage).await`.
- **Assertion:** Returns `Err(SecretaryError::TodoNotFound(99))`.

---

## Unit Tests — `src/llm.rs` (parsing only — no network)

### 25. `test_parse_tool_call_get_current_time`
- **Setup:** Raw JSON string: `r#"{"tool": "GetCurrentTime"}"#`.
- **Action:** Call the parsing function (expected signature: `pub fn parse_tool_call(raw: &str) -> Result<Option<ToolCall>, SecretaryError>`).
- **Assertion:** Returns `Ok(Some(ToolCall::GetCurrentTime))`.

### 26. `test_parse_tool_call_add_note`
- **Setup:** `r#"{"tool": "AddNote", "content": "Remember to call Mom"}"#`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** `Ok(Some(ToolCall::AddNote { content: "Remember to call Mom".into() }))`.

### 27. `test_parse_tool_call_add_todo_with_due`
- **Setup:** `r#"{"tool": "AddTodo", "title": "Dentist", "due": "2025-06-15"}"#`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** `Ok(Some(ToolCall::AddTodo { title: "Dentist".into(), due: Some("2025-06-15".into()) }))`.

### 28. `test_parse_tool_call_add_todo_without_due`
- **Setup:** `r#"{"tool": "AddTodo", "title": "Read a book"}"#`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** `Ok(Some(ToolCall::AddTodo { title: "Read a book".into(), due: None }))`.

### 29. `test_parse_tool_call_complete_todo`
- **Setup:** `r#"{"tool": "CompleteTodo", "id": 3}"#`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** `Ok(Some(ToolCall::CompleteTodo { id: 3 }))`.

### 30. `test_parse_tool_call_no_tool_plain_text`
- **Setup:** `"Sure, I can help you with that!"`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** Returns `Ok(None)` — no tool call detected.

### 31. `test_parse_tool_call_malformed_json`
- **Setup:** `r#"{"tool": "AddNote", content: BROKEN}"#` (invalid JSON).
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** Returns `Err(SecretaryError::InvalidToolCall)`.

### 32. `test_parse_tool_call_unknown_tool_name`
- **Setup:** `r#"{"tool": "DeleteEverything"}"#`.
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** Returns `Err(SecretaryError::InvalidToolCall)`.

### 33. `test_parse_tool_call_embedded_in_text`
- **Setup:** `r#"Let me check that for you.\n{"tool": "GetCurrentTime"}\nHere you go."#` (JSON embedded within surrounding prose).
- **Action:** `parse_tool_call(raw)`.
- **Assertion:** Returns `Ok(Some(ToolCall::GetCurrentTime))` — the parser extracts the JSON block from surrounding text.

---

## Error Handling Tests

### 34. `test_error_todo_not_found_message`
- **Setup:** Construct `SecretaryError::TodoNotFound(42)`.
- **Action:** Call `.to_string()` on it.
- **Assertion:** Result equals `"Todo with id 42 not found"`.

### 35. `test_error_invalid_tool_call_message`
- **Setup:** `SecretaryError::InvalidToolCall`.
- **Action:** `.to_string()`.
- **Assertion:** `"Invalid tool call format"`.

### 36. `test_error_max_steps_exceeded_message`
- **Setup:** `SecretaryError::MaxStepsExceeded`.
- **Action:** `.to_string()`.
- **Assertion:** `"Maximum tool steps (5) exceeded"`.

### 37. `test_error_ollama_unavailable_message`
- **Setup:** `SecretaryError::OllamaUnavailable`.
- **Action:** `.to_string()`.
- **Assertion:** `"Ollama is not running or model 'qwen3:8b' is not pulled"`.

### 38. `test_error_storage_from_io_error`
- **Setup:** `let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");`.
- **Action:** `let sec_err: SecretaryError = io_err.into();`.
- **Assertion:** `matches!(sec_err, SecretaryError::Storage(_))`. The display string contains `"file gone"`.

### 39. `test_error_json_from_serde_error`
- **Setup:** Attempt `serde_json::from_str::<Note>("not json")` to get a `serde_json::Error`.
- **Action:** Convert into `SecretaryError` via `From`.
- **Assertion:** `matches!(result, SecretaryError::Json(_))`.

---

## Unit Tests — `src/cli.rs`

### 40. `test_cli_parse_time_subcommand`
- **Setup:** Simulated args: `["secretary", "time"]`.
- **Action:** Parse with Clap's `try_parse_from`.
- **Assertion:** Parsed command variant is `Command::Time` (or equivalent enum variant).

### 41. `test_cli_parse_note_subcommand`
- **Setup:** `["secretary", "note", "Buy milk and eggs"]`.
- **Action:** Parse.
- **Assertion:** Variant is `Command::Note` with content `"Buy milk and eggs"`.

### 42. `test_cli_parse_todo_add_subcommand`
- **Setup:** `["secretary", "todo", "add", "Write tests"]`.
- **Action:** Parse.
- **Assertion:** Variant is `Command::TodoAdd` with title `"Write tests"` and `due == None`.

### 43. `test_cli_parse_todo_list_subcommand`
- **Setup:** `["secretary", "todo", "list"]`.
- **