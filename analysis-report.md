# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Create a Rust CLI like wc that counts words, lines, and characters in text files with JSON output option

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
CLI tool (standalone Rust binary)

**2. Target Language & Crates**  
- Rust 2021 edition, minimum stable Rust 1.75  
- `clap = "4.5"` (derive API)  
- `serde = "1.0"`, `serde_json = "1.0"` (JSON output)  
- No other dependencies

**3. Scope Boundaries**

**In scope:**
- Count lines (`\n`), words (whitespace-split via `str::split_whitespace`), characters (Unicode scalar values)
- Support for zero or more input files; fallback to stdin when none provided
- Classic tabular output (`lines\twords\tchars\tfilename`) when JSON disabled
- `--json` / `-j` flag that outputs an array of objects or a single object for stdin
- Flags: `-l/--lines`, `-w/--words`, `-c/--chars`, `-j/--json`, `-h/--help`
- Multiple files + "total" line
- Proper error messages for non-existent files and invalid UTF-8

**Out of scope:**
- Byte count (`-c` in GNU wc), max-line-length, locale-aware counting
- Recursive directory traversal or globbing
- Library crate (bin-only)
- Color output, progress bars, or TUI

**4. Module Structure**
```
src/
├── main.rs          # CLI entrypoint & orchestration
├── cli.rs           # Clap argument definitions
├── counter.rs       # Counting logic against a Read + filename
├── output.rs        # Text and JSON formatting
├── stats.rs         # Stats struct + serde impl
└── lib.rs           # (for integration tests)
```

**5. Acceptance Criteria**
- `rwc file.txt` produces output matching GNU wc for lines/words/chars on ASCII and UTF-8 text files
- `rwc --json file1.txt file2.txt` outputs valid JSON array with correct per-file and total entries
- `cat file.txt | rwc` and `cat file.txt | rwc --json` both work correctly
- All combinations of `-l -w -c` flags produce correct partial counts
- `cargo test` passes with 90%+ line coverage

**Assumptions**
- Binary name: `rwc`
- Word splitting uses `str::split_whitespace()` (no Unicode word boundaries)
- Character count = number of `char`s (not bytes)
- All input treated as UTF-8; invalid UTF-8 files produce clear error

This specification is now unambiguous. Please review and explicitly confirm or request changes.