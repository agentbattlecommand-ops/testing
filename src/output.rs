//! Text tabular and JSON output formatting for [`Stats`] results.

use std::io::Write;

use crate::{AppError, Stats};

/// Selects between classic tabular output and JSON output.
#[derive(Debug, PartialEq, Eq)]
pub enum OutputMode {
    /// Classic tab-separated columns (lines, words, chars, name).
    Text,
    /// JSON object (single result) or JSON array (multiple results).
    Json,
}

/// Format `results` according to `mode` and write to `writer`.
///
/// **Text mode:** When all of `show_lines`, `show_words`, `show_chars` are
/// `false` the function behaves as if all three are `true` (mirrors GNU `wc`).
/// Columns are printed in order: lines → words → chars → name, with `\t`
/// separators.
///
/// **JSON mode:** Flag filtering is ignored — all fields are always emitted.
/// A single-entry `results` vec is serialised as a JSON object; two or more
/// entries are serialised as a JSON array.
pub fn print_results(
    results: Vec<Stats>,
    mode: OutputMode,
    show_lines: bool,
    show_words: bool,
    show_chars: bool,
) -> Result<(), AppError> {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    write_results(&mut out, results, mode, show_lines, show_words, show_chars)
}

/// Internal helper that writes to any [`Write`] sink.
///
/// Exposed via the public [`format_results`] helper for unit testing.
fn write_results<W: Write>(
    out: &mut W,
    results: Vec<Stats>,
    mode: OutputMode,
    show_lines: bool,
    show_words: bool,
    show_chars: bool,
) -> Result<(), AppError> {
    match mode {
        OutputMode::Json => write_json(out, results),
        OutputMode::Text => write_text(out, results, show_lines, show_words, show_chars),
    }
}

/// Format results as a [`String`] (used by tests and internal helpers).
///
/// Behaves identically to [`print_results`] but returns the output as a
/// `String` instead of writing to stdout.
pub fn format_results(
    results: Vec<Stats>,
    mode: OutputMode,
    show_lines: bool,
    show_words: bool,
    show_chars: bool,
) -> Result<String, AppError> {
    let mut buf: Vec<u8> = Vec::new();
    write_results(&mut buf, results, mode, show_lines, show_words, show_chars)?;
    String::from_utf8(buf).map_err(|e| AppError::InvalidUtf8(e.to_string()))
}

// ── private helpers ──────────────────────────────────────────────────────────

fn write_text<W: Write>(
    out: &mut W,
    results: Vec<Stats>,
    show_lines: bool,
    show_words: bool,
    show_chars: bool,
) -> Result<(), AppError> {
    // When no flags are set, show everything (mirrors GNU wc behaviour).
    let all = !show_lines && !show_words && !show_chars;
    let emit_lines = show_lines || all;
    let emit_words = show_words || all;
    let emit_chars = show_chars || all;

    for stats in &results {
        let mut parts: Vec<String> = Vec::new();
        if emit_lines {
            parts.push(stats.lines.to_string());
        }
        if emit_words {
            parts.push(stats.words.to_string());
        }
        if emit_chars {
            parts.push(stats.chars.to_string());
        }
        parts.push(stats.name.clone());
        writeln!(out, "{}", parts.join("\t")).map_err(AppError::Io)?;
    }
    Ok(())
}

fn write_json<W: Write>(out: &mut W, results: Vec<Stats>) -> Result<(), AppError> {
    let serialised = if results.len() == 1 {
        serde_json::to_string(&results[0])
            .map_err(|e| AppError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
    } else {
        serde_json::to_string(&results)
            .map_err(|e| AppError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
    };
    writeln!(out, "{serialised}").map_err(AppError::Io)
}