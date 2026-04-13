//! Clap argument parsing, subcommand dispatch, and interactive REPL.

use clap::{Parser, Subcommand};

/// The main CLI entry point for the personal secretary.
#[derive(Debug, Parser)]
#[command(name = "secretary", about = "Your personal AI secretary powered by Qwen3-8B")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand, PartialEq, Eq)]
pub enum Command {
    /// Show the current date and time.
    Time,
    /// Add a quick note.
    Note {
        /// The text content of the note.
        content: String,
    },
    /// Manage your TODO list.
    Todo {
        #[command(subcommand)]
        action: TodoAction,
    },
    /// Start an interactive chat session.
    Chat,
}

/// Subcommands for the `todo` command.
#[derive(Debug, Subcommand, PartialEq, Eq)]
pub enum TodoAction {
    /// Add a new TODO item.
    Add {
        /// Title of the task.
        title: String,
        /// Optional due date in YYYY-MM-DD format.
        #[arg(long)]
        due: Option<String>,
    },
    /// List all TODO items.
    List,
    /// Mark a TODO item as completed.
    Complete {
        /// ID of the todo to complete.
        id: u32,
    },
}