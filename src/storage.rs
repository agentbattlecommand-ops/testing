//! Load and save operations for the task JSON storage file.

use std::path::Path;

use anyhow::Context;

use crate::task::Task;

/// The default storage file name.
pub const STORAGE_FILE: &str = "tasks.json";

/// Load tasks from the default storage file (`tasks.json`).
///
/// Returns an empty list if the file does not exist.
/// Returns an error if the file exists but contains invalid JSON.
pub fn load_tasks() -> anyhow::Result<Vec<Task>> {
    load_tasks_from(Path::new(STORAGE_FILE))
}

/// Save tasks to the default storage file (`tasks.json`).
pub fn save_tasks(tasks: &[Task]) -> anyhow::Result<()> {
    save_tasks_to(tasks, Path::new(STORAGE_FILE))
}

/// Load tasks from an arbitrary file path.
///
/// Returns an empty `Vec<Task>` if the file does not exist.
/// Returns an error (with context) if the file cannot be read or parsed.
pub fn load_tasks_from(path: &Path) -> anyhow::Result<Vec<Task>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(path)
        .with_context(|| "Failed to read tasks.json")?;
    let tasks: Vec<Task> = serde_json::from_str(&content)
        .with_context(|| "Failed to read tasks.json")?;
    Ok(tasks)
}

/// Save tasks to an arbitrary file path, overwriting any existing content.
pub fn save_tasks_to(tasks: &[Task], path: &Path) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(tasks)
        .with_context(|| "Failed to serialize tasks")?;
    std::fs::write(path, json)
        .with_context(|| "Failed to write tasks.json")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::Task;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_save_tasks_creates_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        save_tasks_to(&[], &path).unwrap();
        assert!(path.exists());
        let content = std::fs::read_to_string(&path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 0);
    }

    #[test]
    fn test_save_and_load_roundtrip_empty() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        save_tasks_to(&[], &path).unwrap();
        let loaded = load_tasks_from(&path).unwrap();
        assert!(loaded.is_empty());
    }

    #[test]
    fn test_save_and_load_roundtrip_multiple_tasks() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let tasks = vec![
            Task::new(1, "Alpha".into()),
            Task {
                id: 2,
                description: "Beta".into(),
                completed: true,
            },
            Task::new(3, "Gamma".into()),
        ];
        save_tasks_to(&tasks, &path).unwrap();
        let loaded = load_tasks_from(&path).unwrap();
        assert_eq!(loaded, tasks);
        assert!(loaded[1].completed);
    }

    #[test]
    fn test_load_tasks_nonexistent_file_returns_empty() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let loaded = load_tasks_from(&path).unwrap();
        assert!(loaded.is_empty());
    }

    #[test]
    fn test_load_tasks_malformed_json_returns_error() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        std::fs::write(&path, "this is not json {{{").unwrap();
        let result = load_tasks_from(&path);
        assert!(result.is_err());
        let err_str = format!("{:?}", result.unwrap_err());
        assert!(
            err_str.contains("Failed to read tasks.json")
                || err_str.to_lowercase().contains("expected")
                || err_str.to_lowercase().contains("json"),
            "Error should be JSON-related: {}",
            err_str
        );
    }

    #[test]
    fn test_load_tasks_empty_file_returns_error_or_empty() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        // Write empty string — invalid JSON
        {
            let mut f = std::fs::File::create(&path).unwrap();
            f.write_all(b"").unwrap();
        }
        let result = load_tasks_from(&path);
        // Either an error (invalid JSON) or empty vec are acceptable per spec.
        match result {
            Ok(tasks) => assert!(tasks.is_empty()),
            Err(_) => { /* acceptable */ }
        }
    }

    #[test]
    fn test_save_tasks_overwrites_existing_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        save_tasks_to(&[Task::new(1, "Old".into())], &path).unwrap();
        save_tasks_to(&[Task::new(2, "New".into())], &path).unwrap();
        let loaded = load_tasks_from(&path).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, 2);
        assert_eq!(loaded[0].description, "New");
    }

    #[test]
    fn test_save_tasks_produces_valid_json() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        save_tasks_to(&[Task::new(1, "Valid JSON".into())], &path).unwrap();
        let raw = std::fs::read_to_string(&path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert!(parsed.is_array());
        let arr = parsed.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(parsed[0]["id"], 1);
        assert_eq!(parsed[0]["description"], "Valid JSON");
        assert_eq!(parsed[0]["completed"], false);
    }
}