//! `mini-claw-cli` — Command-line interface for the mini-claw agent framework.
//!
//! # Commands
//! - `run <task>` — Execute the full plan → generate → verify loop.
//! - `plan <task>` — Run only the planning phase.
//! - `generate <task>` — Run the plan + generate phases.
//! - `verify <file>` — Verify a Rust source file.

use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use mini_claw::{
    backends::{MockPlanner, RustVerifier, TemplateGenerator},
    load_config, ClawAgent, Generator, Plan, Planner, Verifier,
};
use tracing::{info, Level};

/// The mini-claw autonomous coding agent CLI.
#[derive(Debug, Parser)]
#[command(
    name = "mini-claw-cli",
    version = "0.1.0",
    about = "Minimal autonomous coding agent: plan → generate → verify",
    long_about = None,
)]
struct Cli {
    /// Verbosity level (repeat for more detail: -v, -vv)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Path to MiniClaw.toml config file
    #[arg(long, default_value = "MiniClaw.toml")]
    config: String,

    #[command(subcommand)]
    command: Commands,
}

/// Available CLI sub-commands.
#[derive(Debug, Subcommand)]
enum Commands {
    /// Execute the full plan → generate → verify loop for a task.
    Run {
        /// The coding task to solve (e.g. "Create a fibonacci function")
        task: String,

        /// Backend to use
        #[arg(long, default_value = "mock")]
        backend: BackendChoice,
    },
    /// Run only the planning phase for a task.
    Plan {
        /// The coding task to plan
        task: String,
    },
    /// Run plan + generate phases for a task.
    Generate {
        /// The coding task to generate code for
        task: String,
    },
    /// Verify an existing Rust source file.
    Verify {
        /// Path to the Rust source file to verify
        file: String,
    },
}

/// Backend selection.
#[derive(Debug, Clone, ValueEnum)]
enum BackendChoice {
    Mock,
    Template,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Set up tracing
    let level = match cli.verbose {
        0 => Level::WARN,
        1 => Level::INFO,
        2 => Level::DEBUG,
        _ => Level::TRACE,
    };
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(false)
        .init();

    // Load configuration (fall back to defaults if missing)
    let _config = load_config(&cli.config).unwrap_or_else(|e| {
        eprintln!("Warning: could not load config '{}': {}", cli.config, e);
        mini_claw::config::MiniClawConfig::default()
    });

    match cli.command {
        Commands::Run { task, .. } => {
            validate_task(&task)?;
            info!("Running full loop for task: {:?}", task);

            let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new()?, RustVerifier);
            let code = agent.run(&task).context("Agent run failed")?;

            println!("=== Generated & Verified Code ===");
            println!("{}", code);
            println!("=================================");
            println!("✓ Verification passed.");
        }

        Commands::Plan { task } => {
            validate_task(&task)?;
            let planner = MockPlanner;
            let plan = planner.plan(&task).context("Planning failed")?;

            println!("=== Plan ===");
            println!("Task: {}", plan.task);
            println!("Complexity: {}/10", plan.estimated_complexity);
            println!("Steps:");
            for (i, step) in plan.steps.iter().enumerate() {
                println!("  {}. {}", i + 1, step);
            }
        }

        Commands::Generate { task } => {
            validate_task(&task)?;
            let planner = MockPlanner;
            let plan = planner.plan(&task).context("Planning failed")?;

            let generator = TemplateGenerator::new()?;
            let code = generator.generate(&plan).context("Generation failed")?;

            println!("=== Generated Code ===");
            println!("{}", code);
        }

        Commands::Verify { file } => {
            let path = std::path::Path::new(&file);
            if !path.exists() {
                anyhow::bail!("File not found: {}", file);
            }

            let code = std::fs::read_to_string(path)
                .with_context(|| format!("Failed to read {}", file))?;

            let verifier = RustVerifier;
            let result = verifier.verify(&code).context("Verification failed")?;

            if result.success {
                println!("✓ Verification passed.");
                for msg in &result.messages {
                    println!("  {}", msg);
                }
            } else {
                eprintln!("✗ Verification failed:");
                for msg in &result.messages {
                    eprintln!("  {}", msg);
                }
                std::process::exit(1);
            }
        }
    }

    Ok(())
}

/// Validate that a task string is non-empty after trimming.
fn validate_task(task: &str) -> anyhow::Result<()> {
    if task.trim().is_empty() {
        anyhow::bail!("Task must not be empty or whitespace-only");
    }
    if task.len() > 100_000 {
        anyhow::bail!(
            "Task is too long ({} chars). Maximum is 100,000 characters.",
            task.len()
        );
    }
    Ok(())
}