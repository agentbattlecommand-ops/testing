//! Command-line argument definitions for `rwc`.

use clap::Parser;

/// A minimal `wc`-like tool that counts lines, words, and characters.
#[derive(Parser, Debug)]
#[command(name = "rwc", version, about = "Count lines, words, and characters")]
pub struct Args {
    /// Count lines
    #[arg(short = 'l', long)]
    pub lines: bool,

    /// Count words
    #[arg(short = 'w', long)]
    pub words: bool,

    /// Count characters (Unicode scalar values)
    #[arg(short = 'c', long)]
    pub chars: bool,

    /// Output results as JSON
    #[arg(short = 'j', long)]
    pub json: bool,

    /// Input files (reads from stdin if none provided)
    pub files: Vec<String>,
}