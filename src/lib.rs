//! TaskTUI — A minimal keyboard-driven terminal task manager.
//!
//! This library exposes all modules needed to build and test the task manager.

pub mod app;
pub mod events;
pub mod storage;
pub mod task;
pub mod ui;

pub use app::{App, InputMode};
pub use storage::{load_tasks, save_tasks};
pub use task::Task;