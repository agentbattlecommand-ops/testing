//! JSON-based persistence for notes and todos.

use std::path::PathBuf;

use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::error::SecretaryError;
use crate::types::{Note, Todo};

/// On-disk data envelope written to a single JSON file.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StorageData {
    notes: Vec<Note>,
    todos: Vec<Todo>,
    next_todo_id: u32,
}

/// Trait for storage backends (only `FileStorage` is implemented here).
pub trait Storage {
    /// Add a note with the given content.
    fn add_note(&mut self, content: String) -> Result<(), SecretaryError>;
    /// Return all stored notes.
    fn list_notes(&self) -> Result<Vec<Note>, SecretaryError>;
    /// Add a todo and return its assigned ID.
    fn add_todo(&mut self, title: String, due: Option<NaiveDate>) -> Result<u32, SecretaryError>;
    /// Return all stored todos.
    fn list_todos(&self) -> Result<Vec<Todo>, SecretaryError>;
    /// Mark a todo as completed; returns `true` even if already completed.
    fn complete_todo(&mut self, id: u32) -> Result<bool, SecretaryError>;
    /// Persist current state to disk.
    fn save(&self) -> Result<(), SecretaryError>;
}

/// File-backed storage that persists data as JSON under a configurable directory.
pub struct FileStorage {
    base_path: PathBuf,
    data: StorageData,
}

impl FileStorage {
    /// Create or load storage from the default XDG data directory.
    pub fn new() -> Result<Self, SecretaryError> {
        let base = dirs::data_dir()
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "home directory not found")
            })?
            .join("qwen-secretary");
        Self::with_path(base)
    }

    /// Create or load storage from an arbitrary path (used in tests).
    pub fn with_path(base_path: PathBuf) -> Result<Self, SecretaryError> {
        std::fs::create_dir_all(&base_path)?;
        let data_file = base_path.join("data.json");
        let data = if data_file.exists() {
            let raw = std::fs::read_to_string(&data_file)?;
            serde_json::from_str::<StorageData>(&raw)?
        } else {
            StorageData {
                notes: Vec::new(),
                todos: Vec::new(),
                next_todo_id: 1,
            }
        };
        Ok(FileStorage { base_path, data })
    }

    /// Load storage from the default data directory (alias for `new()`).
    pub fn load() -> Result<Self, SecretaryError> {
        Self::new()
    }

    /// Add a note with the given content.
    pub fn add_note(&mut self, content: String) -> Result<(), SecretaryError> {
        let note = Note {
            content,
            timestamp: Utc::now(),
        };
        self.data.notes.push(note);
        self.save()
    }

    /// Return all stored notes.
    pub fn list_notes(&self) -> Result<Vec<Note>, SecretaryError> {
        Ok(self.data.notes.clone())
    }

    /// Add a todo and return its assigned ID.
    pub fn add_todo(&mut self, title: String, due: Option<NaiveDate>) -> Result<u32, SecretaryError> {
        let id = self.data.next_todo_id;
        self.data.next_todo_id += 1;
        let todo = Todo {
            id,
            title,
            due,
            completed: false,
        };
        self.data.todos.push(todo);
        self.save()?;
        Ok(id)
    }

    /// Return all stored todos.
    pub fn list_todos(&self) -> Result<Vec<Todo>, SecretaryError> {
        Ok(self.data.todos.clone())
    }

    /// Mark a todo as completed; returns `true` even if already completed.
    /// Returns `Err(SecretaryError::TodoNotFound(id))` if no such todo exists.
    pub fn complete_todo(&mut self, id: u32) -> Result<bool, SecretaryError> {
        let todo = self
            .data
            .todos
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(SecretaryError::TodoNotFound(id))?;
        todo.completed = true;
        self.save()?;
        Ok(true)
    }

    /// Persist current state to disk.
    pub fn save(&self) -> Result<(), SecretaryError> {
        std::fs::create_dir_all(&self.base_path)?;
        let data_file = self.base_path.join("data.json");
        let json = serde_json::to_string_pretty(&self.data)?;
        std::fs::write(data_file, json)?;
        Ok(())
    }
}

impl Storage for FileStorage {
    fn add_note(&mut self, content: String) -> Result<(), SecretaryError> {
        FileStorage::add_note(self, content)
    }

    fn list_notes(&self) -> Result<Vec<Note>, SecretaryError> {
        FileStorage::list_notes(self)
    }

    fn add_todo(&mut self, title: String, due: Option<NaiveDate>) -> Result<u32, SecretaryError> {
        FileStorage::add_todo(self, title, due)
    }

    fn list_todos(&self) -> Result<Vec<Todo>, SecretaryError> {
        FileStorage::list_todos(self)
    }

    fn complete_todo(&mut self, id: u32) -> Result<bool, SecretaryError> {
        FileStorage::complete_todo(self, id)
    }

    fn save(&self) -> Result<(), SecretaryError> {
        FileStorage::save(self)
    }
}