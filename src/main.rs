//! Binary entry point for `jp`.
//!
//! Wires CLI argument parsing → input reading → formatting → stdout output.

use anyhow::{Context, Result};
use clap::Parser;
use jp::{pretty_print_json, should_use_color, CliArgs};
use std::io::{self, Read, Write};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = CliArgs::parse();
    let use_color = should_use_color(args.no_color);

    let raw_json = read_input(&args)?;
    let formatted = pretty_print_json(&raw_json, use_color)
        .with_context(|| "Failed to format JSON")?;

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{}", formatted).context("Failed to write to stdout")?;

    Ok(())
}

/// Reads the full JSON input either from a file path or from stdin.
fn read_input(args: &CliArgs) -> Result<String> {
    match &args.input {
        Some(path) => {
            std::fs::read_to_string(path)
                .with_context(|| format!("Failed to read input from {}", path.display()))
        }
        None => {
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .context("Failed to read input from stdin")?;
            Ok(buf)
        }
    }
}