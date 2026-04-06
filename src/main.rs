//! `rwc` binary entry-point — orchestrates argument parsing, counting, and
//! output.

use std::process;

use clap::Parser;
use rwc::{count_from_path, count_from_reader, print_results, AppError, Args, OutputMode, Stats};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1);
    }
}

fn run() -> Result<(), AppError> {
    let args = Args::parse();

    let mode = if args.json {
        OutputMode::Json
    } else {
        OutputMode::Text
    };

    let mut results: Vec<Stats> = Vec::new();

    if args.files.is_empty() {
        // Read from stdin when no files are provided.
        let stdin = std::io::stdin();
        let stats = count_from_reader(stdin.lock(), "-".to_string())?;
        results.push(stats);
    } else {
        for path in &args.files {
            match count_from_path(path) {
                Ok(stats) => results.push(stats),
                Err(e) => {
                    eprintln!("{e}");
                    // Continue processing remaining files (mirrors GNU wc).
                }
            }
        }

        // Append a "total" line only when there are two or more successful
        // results (mirrors GNU wc behaviour).
        if results.len() >= 2 {
            let total = Stats::total(&results);
            results.push(total);
        }
    }

    if results.is_empty() {
        // All files failed — exit without printing anything.
        return Err(AppError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "no files could be processed",
        )));
    }

    print_results(results, mode, args.lines, args.words, args.chars)
}