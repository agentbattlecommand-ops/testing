//! Binary entry point for the `secretary` CLI.

use clap::Parser;
use qwen_secretary::{
    cli::{Cli, Command, TodoAction},
    tools::{execute_tool, ToolCall},
    FileStorage, Secretary, SecretaryError,
};

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), SecretaryError> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Time) => {
            let mut storage = FileStorage::new()?;
            let result = execute_tool(ToolCall::GetCurrentTime, &mut storage).await?;
            println!("{}", result.output);
        }

        Some(Command::Note { content }) => {
            let mut storage = FileStorage::new()?;
            let result = execute_tool(ToolCall::AddNote { content }, &mut storage).await?;
            println!("{}", result.output);
        }

        Some(Command::Todo {
            action: TodoAction::Add { title, due },
        }) => {
            let mut storage = FileStorage::new()?;
            let result = execute_tool(ToolCall::AddTodo { title, due }, &mut storage).await?;
            println!("{}", result.output);
        }

        Some(Command::Todo {
            action: TodoAction::List,
        }) => {
            let mut storage = FileStorage::new()?;
            let result = execute_tool(ToolCall::ListTodos, &mut storage).await?;
            println!("{}", result.output);
        }

        Some(Command::Todo {
            action: TodoAction::Complete { id },
        }) => {
            let mut storage = FileStorage::new()?;
            let result = execute_tool(ToolCall::CompleteTodo { id }, &mut storage).await?;
            println!("{}", result.output);
        }

        Some(Command::Chat) | None => {
            run_chat().await?;
        }
    }

    Ok(())
}

async fn run_chat() -> Result<(), SecretaryError> {
    println!("Welcome! I'm your personal secretary. Type 'exit' or 'quit' to leave.");
    println!("How can I help you today?\n");

    let mut secretary = Secretary::new()?;
    let stdin = std::io::stdin();

    loop {
        print!("> ");
        use std::io::Write;
        std::io::stdout().flush().ok();

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }
        let input = input.trim();

        if input.is_empty() {
            continue;
        }
        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            println!("Goodbye!");
            break;
        }

        match secretary.process_input(input).await {
            Ok(response) => println!("\nAssistant: {}\n", response),
            Err(SecretaryError::OllamaUnavailable) => {
                eprintln!(
                    "\nError: Ollama is not running. Please start Ollama and ensure 'qwen3:8b' is pulled.\n\
                     Run: ollama pull qwen3:8b\n"
                );
            }
            Err(e) => eprintln!("\nError: {}\n", e),
        }
    }

    Ok(())
}