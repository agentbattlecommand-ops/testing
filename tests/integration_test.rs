//! Integration tests for qwen-secretary.
//! All tests use tempfile::TempDir to avoid touching the real data directory.

use chrono::{NaiveDate, Utc};
use qwen_secretary::{
    llm::parse_tool_call,
    storage::FileStorage,
    tools::{execute_tool, ToolCall},
    Note, SecretaryError, Todo,
};
use tempfile::TempDir;

// ──────────────────────────────────────────────────────────────────────────────
// Helpers
// ──────────────────────────────────────────────────────────────────────────────

fn temp_storage() -> (TempDir, FileStorage) {
    let dir = TempDir::new().unwrap();
    let storage = FileStorage::with_path(dir.path().to_path_buf()).unwrap();
    (dir, storage)
}

// ──────────────────────────────────────────────────────────────────────────────
// Storage tests
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_add_note_happy_path() {
    let (_dir, mut storage) = temp_storage();
    assert!(storage.add_note("Buy milk and eggs".to_string()).is_ok());
    let notes = storage.list_notes().unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].content, "Buy milk and eggs");
    let today = Utc::now().date_naive();
    assert_eq!(notes[0].timestamp.date_naive(), today);
}

#[test]
fn test_list_notes_empty() {
    let (_dir, storage) = temp_storage();
    let notes = storage.list_notes().unwrap();
    assert_eq!(notes, vec![]);
}

#[test]
fn test_add_multiple_notes_preserves_order() {
    let (_dir, mut storage) = temp_storage();
    storage.add_note("First".to_string()).unwrap();
    storage.add_note("Second".to_string()).unwrap();
    storage.add_note("Third".to_string()).unwrap();
    let notes = storage.list_notes().unwrap();
    assert_eq!(notes.len(), 3);
    assert_eq!(notes[0].content, "First");
    assert_eq!(notes[1].content, "Second");
    assert_eq!(notes[2].content, "Third");
}

#[test]
fn test_add_note_large_content_10000_chars() {
    let (_dir, mut storage) = temp_storage();
    let large_string: String = "a".repeat(10_000);
    assert!(storage.add_note(large_string.clone()).is_ok());
    let notes = storage.list_notes().unwrap();
    assert_eq!(notes[0].content.len(), 10_000);
}

#[test]
fn test_add_todo_returns_id_starting_at_1() {
    let (_dir, mut storage) = temp_storage();
    let id = storage.add_todo("Task A".to_string(), None).unwrap();
    assert_eq!(id, 1);
}

#[test]
fn test_add_multiple_todos_increments_id() {
    let (_dir, mut storage) = temp_storage();
    let id1 = storage.add_todo("A".to_string(), None).unwrap();
    let id2 = storage.add_todo("B".to_string(), None).unwrap();
    let id3 = storage.add_todo("C".to_string(), None).unwrap();
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
    assert_eq!(id3, 3);
}

#[test]
fn test_add_todo_with_due_date() {
    let (_dir, mut storage) = temp_storage();
    let due = NaiveDate::from_ymd_opt(2025, 12, 25).unwrap();
    let id = storage.add_todo("Dentist".to_string(), Some(due)).unwrap();
    assert_eq!(id, 1);
    let todos = storage.list_todos().unwrap();
    assert_eq!(todos[0].due, Some(due));
    assert_eq!(todos[0].title, "Dentist");
}

#[test]
fn test_list_todos_empty() {
    let (_dir, storage) = temp_storage();
    let todos = storage.list_todos().unwrap();
    assert_eq!(todos, vec![]);
}

#[test]
fn test_complete_todo_existing() {
    let (_dir, mut storage) = temp_storage();
    storage.add_todo("Laundry".to_string(), None).unwrap();
    let result = storage.complete_todo(1);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), true);
    assert!(storage.list_todos().unwrap()[0].completed);
}

#[test]
fn test_complete_todo_nonexistent_returns_error() {
    let (_dir, mut storage) = temp_storage();
    let result = storage.complete_todo(42);
    assert!(matches!(result, Err(SecretaryError::TodoNotFound(42))));
}

#[test]
fn test_complete_todo_already_completed_is_idempotent() {
    let (_dir, mut storage) = temp_storage();
    storage.add_todo("Task".to_string(), None).unwrap();
    storage.complete_todo(1).unwrap();
    let result = storage.complete_todo(1);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), true);
    assert!(storage.list_todos().unwrap()[0].completed);
}

#[test]
fn test_save_and_load_round_trip() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().to_path_buf();

    {
        let mut storage = FileStorage::with_path(path.clone()).unwrap();
        storage.add_note("persist me".to_string()).unwrap();
        storage.add_todo("survive restart".to_string(), None).unwrap();
        storage.save().unwrap();
    }

    let storage2 = FileStorage::with_path(path).unwrap();
    let notes = storage2.list_notes().unwrap();
    let todos = storage2.list_todos().unwrap();

    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].content, "persist me");
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].title, "survive restart");
    assert!(!todos[0].completed);
}

#[test]
fn test_save_creates_data_directory_if_missing() {
    let dir = TempDir::new().unwrap();
    let nested_path = dir.path().join("deep").join("nested");
    let mut storage = FileStorage::with_path(nested_path.clone()).unwrap();
    storage.add_note("hello".to_string()).unwrap();
    assert!(nested_path.exists());
    assert!(nested_path.join("data.json").exists());
}

#[test]
fn test_add_note_empty_string() {
    let (_dir, mut storage) = temp_storage();
    assert!(storage.add_note("".to_string()).is_ok());
    let notes = storage.list_notes().unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].content, "");
}

// ──────────────────────────────────────────────────────────────────────────────
// Types tests
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_note_serde_round_trip() {
    let note = Note {
        content: "hello".into(),
        timestamp: Utc::now(),
    };
    let json = serde_json::to_string(&note).unwrap();
    let restored: Note = serde_json::from_str(&json).unwrap();
    // Compare via JSON because DateTime serialization may truncate nanoseconds
    assert_eq!(
        serde_json::to_string(&note).unwrap(),
        serde_json::to_string(&restored).unwrap()
    );
    assert_eq!(restored.content, note.content);
}

#[test]
fn test_todo_serde_round_trip() {
    let todo = Todo {
        id: 7,
        title: "Buy flowers".into(),
        due: Some(NaiveDate::from_ymd_opt(2025, 2, 14).unwrap()),
        completed: false,
    };
    let json = serde_json::to_string(&todo).unwrap();
    let restored: Todo = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, todo);
}

#[test]
fn test_todo_default_completed_is_false() {
    let (_dir, mut storage) = temp_storage();
    storage.add_todo("New task".to_string(), None).unwrap();
    let todos = storage.list_todos().unwrap();
    assert!(!todos[0].completed);
}

// ──────────────────────────────────────────────────────────────────────────────
// ToolCall serde round-trip (spec requirement §7.7)
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_tool_call_add_note_serde_round_trip() {
    let tc = ToolCall::AddNote {
        content: "test".into(),
    };
    let json = serde_json::to_string(&tc).unwrap();
    let restored: ToolCall = serde_json::from_str(&json).unwrap();
    assert_eq!(tc, restored);
}

#[test]
fn test_tool_call_get_current_time_serde_round_trip() {
    let tc = ToolCall::GetCurrentTime;
    let json = serde_json::to_string(&tc).unwrap();
    let restored: ToolCall = serde_json::from_str(&json).unwrap();
    assert_eq!(tc, restored);
}

#[test]
fn test_tool_call_complete_todo_serde_round_trip() {
    let tc = ToolCall::CompleteTodo { id: 5 };
    let json = serde_json::to_string(&tc).unwrap();
    let restored: ToolCall = serde_json::from_str(&json).unwrap();
    assert_eq!(tc, restored);
}

// ──────────────────────────────────────────────────────────────────────────────
// Tools tests (async)
// ──────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_execute_get_current_time() {
    let (_dir, mut storage) = temp_storage();
    let result = execute_tool(ToolCall::GetCurrentTime, &mut storage).await.unwrap();
    // Must match YYYY-MM-DD HH:MM:SS
    let re = regex_lite::Regex::new(r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}").unwrap();
    assert!(re.is_match(&result.output), "output was: {}", result.output);
}

#[tokio::test]
async fn test_execute_add_note() {
    let (_dir, mut storage) = temp_storage();
    let result = execute_tool(
        ToolCall::AddNote {
            content: "test note".into(),
        },
        &mut storage,
    )
    .await
    .unwrap();
    assert!(result.output.to_lowercase().contains("note added"));
    assert_eq!(storage.list_notes().unwrap().len(), 1);
}

#[tokio::test]
async fn test_execute_list_notes_empty() {
    let (_dir, mut storage) = temp_storage();
    let result = execute_tool(ToolCall::ListNotes, &mut storage).await.unwrap();
    assert!(result.output.to_lowercase().contains("no notes"));
}

#[tokio::test]
async fn test_execute_add_todo() {
    let (_dir, mut storage) = temp_storage();
    let result = execute_tool(
        ToolCall::AddTodo {
            title: "Ship it".into(),
            due: None,
        },
        &mut storage,
    )
    .await
    .unwrap();
    assert!(result.output.contains('1'), "output was: {}", result.output);
    assert_eq!(storage.list_todos().unwrap().len(), 1);
}

#[tokio::test]
async fn test_execute_list_todos_with_items() {
    let (_dir, mut storage) = temp_storage();
    storage.add_todo("Alpha task".to_string(), None).unwrap();
    storage.add_todo("Beta task".to_string(), None).unwrap();
    let result = execute_tool(ToolCall::ListTodos, &mut storage).await.unwrap();
    assert!(result.output.contains("Alpha task"));
    assert!(result.output.contains("Beta task"));
}

#[tokio::test]
async fn test_execute_complete_todo_success() {
    let (_dir, mut storage) = temp_storage();
    storage.add_todo("Laundry".to_string(), None).unwrap();
    let result = execute_tool(ToolCall::CompleteTodo { id: 1 }, &mut storage)
        .await
        .unwrap();
    assert!(result.output.to_lowercase().contains("completed"));
    assert!(storage.list_todos().unwrap()[0].completed);
}

#[tokio::test]
async fn test_execute_complete_todo_not_found() {
    let (_dir, mut storage) = temp_storage();
    let result = execute_tool(ToolCall::CompleteTodo { id: 99 }, &mut storage).await;
    assert!(matches!(result, Err(SecretaryError::TodoNotFound(99))));
}

// ──────────────────────────────────────────────────────────────────────────────
// LLM parse_tool_call tests (no network)
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_parse_tool_call_get_current_time() {
    let raw = r#"{"tool": "GetCurrentTime"}"#;
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(result, Some(ToolCall::GetCurrentTime));
}

#[test]
fn test_parse_tool_call_add_note() {
    let raw = r#"{"tool": "AddNote", "content": "Remember to call Mom"}"#;
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(
        result,
        Some(ToolCall::AddNote {
            content: "Remember to call Mom".into()
        })
    );
}

#[test]
fn test_parse_tool_call_add_todo_with_due() {
    let raw = r#"{"tool": "AddTodo", "title": "Dentist", "due": "2025-06-15"}"#;
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(
        result,
        Some(ToolCall::AddTodo {
            title: "Dentist".into(),
            due: Some("2025-06-15".into())
        })
    );
}

#[test]
fn test_parse_tool_call_add_todo_without_due() {
    let raw = r#"{"tool": "AddTodo", "title": "Read a book"}"#;
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(
        result,
        Some(ToolCall::AddTodo {
            title: "Read a book".into(),
            due: None
        })
    );
}

#[test]
fn test_parse_tool_call_complete_todo() {
    let raw = r#"{"tool": "CompleteTodo", "id": 3}"#;
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(result, Some(ToolCall::CompleteTodo { id: 3 }));
}

#[test]
fn test_parse_tool_call_no_tool_plain_text() {
    let raw = "Sure, I can help you with that!";
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_parse_tool_call_malformed_json() {
    let raw = r#"{"tool": "AddNote", content: BROKEN}"#;
    let result = parse_tool_call(raw);
    assert!(matches!(result, Err(SecretaryError::InvalidToolCall)));
}

#[test]
fn test_parse_tool_call_unknown_tool_name() {
    let raw = r#"{"tool": "DeleteEverything"}"#;
    let result = parse_tool_call(raw);
    assert!(matches!(result, Err(SecretaryError::InvalidToolCall)));
}

#[test]
fn test_parse_tool_call_embedded_in_text() {
    let raw = "Let me check that for you.\n{\"tool\": \"GetCurrentTime\"}\nHere you go.";
    let result = parse_tool_call(raw).unwrap();
    assert_eq!(result, Some(ToolCall::GetCurrentTime));
}

// ──────────────────────────────────────────────────────────────────────────────
// Error tests
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_error_todo_not_found_message() {
    let e = SecretaryError::TodoNotFound(42);
    assert_eq!(e.to_string(), "Todo with id 42 not found");
}

#[test]
fn test_error_invalid_tool_call_message() {
    let e = SecretaryError::InvalidToolCall;
    assert_eq!(e.to_string(), "Invalid tool call format");
}

#[test]
fn test_error_max_steps_exceeded_message() {
    let e = SecretaryError::MaxStepsExceeded;
    assert_eq!(e.to_string(), "Maximum tool steps (5) exceeded");
}

#[test]
fn test_error_ollama_unavailable_message() {
    let e = SecretaryError::OllamaUnavailable;
    assert_eq!(
        e.to_string(),
        "Ollama is not running or model 'qwen3:8b' is not pulled"
    );
}

#[test]
fn test_error_storage_from_io_error() {
    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");
    let sec_err: SecretaryError = io_err.into();
    assert!(matches!(sec_err, SecretaryError::Storage(_)));
    assert!(sec_err.to_string().contains("file gone"));
}

#[test]
fn test_error_json_from_serde_error() {
    let serde_err = serde_json::from_str::<Note>("not json").unwrap_err();
    let sec_err: SecretaryError = serde_err.into();
    assert!(matches!(sec_err, SecretaryError::Json(_)));
}

// ──────────────────────────────────────────────────────────────────────────────
// CLI parse tests
// ──────────────────────────────────────────────────────────────────────────────

#[test]
fn test_cli_parse_time_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command};
    let cli = Cli::try_parse_from(["secretary", "time"]).unwrap();
    assert_eq!(cli.command, Some(Command::Time));
}

#[test]
fn test_cli_parse_note_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command};
    let cli = Cli::try_parse_from(["secretary", "note", "Buy milk and eggs"]).unwrap();
    assert_eq!(
        cli.command,
        Some(Command::Note {
            content: "Buy milk and eggs".into()
        })
    );
}

#[test]
fn test_cli_parse_todo_add_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command, TodoAction};
    let cli = Cli::try_parse_from(["secretary", "todo", "add", "Write tests"]).unwrap();
    assert_eq!(
        cli.command,
        Some(Command::Todo {
            action: TodoAction::Add {
                title: "Write tests".into(),
                due: None
            }
        })
    );
}

#[test]
fn test_cli_parse_todo_list_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command, TodoAction};
    let cli = Cli::try_parse_from(["secretary", "todo", "list"]).unwrap();
    assert_eq!(
        cli.command,
        Some(Command::Todo {
            action: TodoAction::List
        })
    );
}

#[test]
fn test_cli_parse_todo_complete_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command, TodoAction};
    let cli = Cli::try_parse_from(["secretary", "todo", "complete", "3"]).unwrap();
    assert_eq!(
        cli.command,
        Some(Command::Todo {
            action: TodoAction::Complete { id: 3 }
        })
    );
}

#[test]
fn test_cli_parse_chat_subcommand() {
    use clap::Parser;
    use qwen_secretary::cli::{Cli, Command};
    let cli = Cli::try_parse_from(["secretary", "chat"]).unwrap();
    assert_eq!(cli.command, Some(Command::Chat));
}

#[test]
fn test_cli_no_subcommand_defaults_to_none() {
    use clap::Parser;
    use qwen_secretary::cli::Cli;
    let cli = Cli::try_parse_from(["secretary"]).unwrap();
    assert!(cli.command.is_none());
}