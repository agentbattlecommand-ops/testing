//! CLI argument definitions using [`clap`] derive macros.

use clap::Parser;
use std::path::PathBuf;

/// Parsed command-line arguments for `jp`.
#[derive(Parser, Debug, PartialEq, Eq)]
#[command(
    name = "jp",
    version,
    about = "Pretty-print JSON with syntax highlighting",
    long_about = "Reads JSON from FILE (or stdin if omitted) and writes pretty-printed,\n\
                  syntax-highlighted JSON to stdout.\n\n\
                  Colors are automatically disabled when stdout is not a terminal\n\
                  or when the NO_COLOR environment variable is set."
)]
pub struct CliArgs {
    /// JSON file to read (defaults to stdin if omitted)
    #[arg(value_name = "FILE")]
    pub input: Option<PathBuf>,

    /// Disable all ANSI color output
    #[arg(
        long,
        env = "NO_COLOR",
        action = clap::ArgAction::SetTrue,
        default_value_t = false,
        help = "Disable all colors (also honoured via the NO_COLOR env var)"
    )]
    pub no_color: bool,
}