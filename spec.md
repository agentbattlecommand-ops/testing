**TECHNICAL SPECIFICATION — SINGLE SOURCE OF TRUTH**

### 1. Project Name and Description
**Project Name:** TaskTUI  
**Description:** A minimal, keyboard-driven terminal task manager built with ratatui that supports add/list/complete/delete operations with immediate JSON persistence to `tasks.json`.

### 2. Architecture Overview

**Modules & Responsibilities**
- `lib.rs` — Public re-exports and common types
- `main.rs` — Terminal initialization, event loop, and `run()` entrypoint
- `task.rs` — `Task` model and domain logic
- `app.rs` — Application state, modes, and business logic
- `storage.rs` — Load/save operations for `tasks.json`
- `ui.rs` — All ratatui rendering functions
- `events.rs` — Key event mapping and handling logic

**Text Data Flow Diagram**
```
Keyboard (crossterm) → events::handle_event() → App::update() 
    → mutate App.tasks + selected + mode 
    → storage::save() (on change or exit) 
    → ui::draw() → Terminal
```

**Key Abstractions**
- `Task` — immutable core entity (id, description, completed)
- `App` — single source of truth for UI state (`tasks: Vec<Task>`, `selected: usize`, `input: String`, `mode: InputMode`, `status_message: Option<String>`)
- `InputMode` — `Normal | Editing`
- Flat JSON array storage with auto-incrementing IDs starting at 1

### 3. Tech Stack (exact versions)
```toml
[package]
name = "tasktui"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[dependencies]
ratatui = "0.28"
crossterm = "0.28"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
```

### 4. Module Structure (exact file paths)
```
src/lib.rs
src/main.rs
src/task.rs
src/app.rs
src/storage.rs
src/ui.rs
src/events.rs
tests/integration_test.rs
```

**lib.rs MUST contain:**
```rust
pub mod task;
pub mod app;
pub mod storage;
pub mod ui;
pub mod events;

pub use task::Task;
pub use app::{App, InputMode};
pub use storage::{load_tasks, save_tasks};
```

### 5. Public API (exact signatures)

**src/task.rs**
```rust
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub completed: bool,
}

impl Task {
    pub fn new(id: u32, description: String) -> Self;
    pub fn toggle(&mut self);
}
```

**src/app.rs**
```rust
#[derive(PartialEq)]
pub enum InputMode { Normal, Editing }

pub struct App {
    pub tasks: Vec<Task>,
    pub selected: usize,
    pub input: String,
    pub mode: InputMode,
    pub status_message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self;
    pub fn load() -> anyhow::Result<Self>;
    pub fn save(&self) -> anyhow::Result<()>;
    pub fn add_task(&mut self);
    pub fn toggle_selected(&mut self);
    pub fn delete_selected(&mut self);
    pub fn next(&mut self);
    pub fn previous(&mut self);
    pub fn update_status(&mut self, msg: String);
    pub fn clear_status(&mut self);
}
```

**src/storage.rs**
```rust
pub const STORAGE_FILE: &str = "tasks.json";

pub fn load_tasks() -> anyhow::Result<Vec<Task>>;
pub fn save_tasks(tasks: &[Task]) -> anyhow::Result<()>;
```

**src/events.rs**
```rust
pub fn handle_event(app: &mut App, event: crossterm::event::Event) -> anyhow::Result<()>;
```

**src/ui.rs**
```rust
pub fn draw(app: &App, frame: &mut ratatui::Frame);
pub fn render_tasks(app: &App, area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer);
```

**src/main.rs**
```rust
fn main() -> anyhow::Result<()>;
fn run() -> anyhow::Result<()>;
```

### 6. Error Handling
All fallible functions return `anyhow::Result<T>`.

**Critical functions that must return Result:**
- `App::load()`
- `App::save()`
- `load_tasks()`
- `save_tasks()`
- `run()` / terminal setup
- `handle_event()`

**Common error contexts (must be used with `.context()`):**
- "Failed to read tasks.json"
- "Failed to write tasks.json"
- "Failed to serialize tasks"
- "Failed to initialize terminal"
- "Failed to read crossterm event"

No custom error enum — use `anyhow` with descriptive context strings.

### 7. Success Criteria (Concrete Acceptance Tests)

1. **No file on startup**: When `tasks.json` does not exist, `App::load()` creates an empty file and returns `App` with zero tasks.
2. **Add task flow**: Press `a` → `InputMode::Editing` → type "Buy milk" → press `Enter` → task with `id=1`, `completed=false` appears in list and is persisted to JSON.
3. **Complete task**: Select task → press `Space` → `completed` flips, rendered with strikethrough (`crossed_out`) and dim style, JSON updated immediately.
4. **Delete task**: Select task → press `Delete` or `d` → task removed from list and from JSON file.
5. **Graceful exit**: Press `q` or `Ctrl+C` → `should_quit=true`, final state saved, terminal restored cleanly.
6. **Persistence roundtrip**: After add/complete/delete, restarting the app shows exact same task list (verified via `PartialEq` on `Task`).

### 8. Edge Cases (Must Be Handled)

1. **Empty list navigation**: `selected` stays at 0 when list is empty; no panic on `next()`/`previous()`.
2. **Empty description**: Adding task with empty/whitespace-only description shows status "Description cannot be empty" and does not add task.
3. **Selected index after delete**: Deleting last task adjusts `selected` to `tasks.len().saturating_sub(1)`.
4. **Invalid JSON on startup**: Malformed `tasks.json` results in status message "Failed to load tasks.json" and starts with empty list (file is not overwritten until first save).
5. **Long descriptions**: Task descriptions longer than terminal width are truncated with "..." in the list view.
6. **Status message timeout**: Status messages are cleared after 3 seconds (or on next action) — implement via a simple frame counter or timestamp.
7. **File permission errors**: `save_tasks()` failure is caught and shown in status bar; application does not crash.

---

**This document is the single source of truth.**  
The Coder MUST implement the code to match this specification exactly.  
The Tester MUST write tests based on the Success Criteria and Edge Cases listed above.  
No deviations from the declared module structure, function signatures, or crate versions are allowed.