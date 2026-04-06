**TECHNICAL SPECIFICATION**

**1. Project Name and Description**  
**Project Name:** rwc  
**Description:** A minimal Rust CLI clone of `wc` that counts lines (`\n`), words (`split_whitespace`), and Unicode scalar values (chars) with classic tabular output and a `--json` option.

**2. Architecture Overview**  
The application is structured as a library + binary to enable integration testing while keeping the CLI binary name `rwc`.

**Modules & Responsibilities:**
- `src/lib.rs` — Module declarations, public re-exports, `AppError` definition
- `src/cli.rs` — Clap argument parsing (derive API)
- `src/stats.rs` — `Stats` data structure + serde + helper methods
- `src/counter.rs` — Pure counting logic from any `Read` implementation
- `src/output.rs` — Text tabular formatting and JSON serialization logic
- `src/main.rs` — Orchestration, argument processing, file/stdin handling, error reporting

**Text Data Flow Diagram:**
```
Args (cli::Args)
    ↓
main::run() → determine_output_flags()
    ↓ (for each file or stdin)
std::fs::File or std::io::stdin() → counter::count_from_reader()
    ↓
Stats (or Vec<Stats>)
    ↓
if multiple files → stats::Stats::add_total()
    ↓
output::print_results() → either TextFormatter or JsonFormatter
    ↓
stdout or error message
```

**Key Abstractions:**
- `Stats` — immutable value type carrying counts + name
- `count_from_reader` — single source of truth for all counting logic
- `OutputMode` — controls text vs JSON path

**3. Tech Stack**
- Rust 2021 edition, MSRV 1.75
- `clap = { version = "4.5", features = ["derive"] }`
- `serde = { version = "1.0", features = ["derive"] }`
- `serde_json = "1.0"`
- **No other dependencies**

**4. Module Structure (exact paths — this is the SINGLE source of truth)**

```
src/
├── lib.rs
├── main.rs
├── cli.rs
├── stats.rs
├── counter.rs
├── output.rs
tests/
└── integration_test.rs
```

`src/lib.rs` **MUST** contain:
```rust
pub mod cli;
pub mod stats;
pub mod counter;
pub mod output;

pub use cli::Args;
pub use stats::Stats;
pub use counter::{count_from_reader, count_from_path};
pub use output::{print_results, OutputMode};
```

**5. Public API (exact signatures)**

**src/stats.rs**
```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Stats {
    pub lines: u64,
    pub words: u64,
    pub chars: u64,
    pub name: String,
}

impl Stats {
    pub fn new(lines: u64, words: u64, chars: u64, name: String) -> Self;
    pub fn total(stats: &[Stats]) -> Self;
}
```

**src/counter.rs**
```rust
pub fn count_from_reader<R: std::io::Read>(
    reader: R,
    name: String,
) -> Result<Stats, crate::AppError>;

pub fn count_from_path(path: &str) -> Result<Stats, crate::AppError>;
```

**src/output.rs**
```rust
#[derive(Debug, PartialEq)]
pub enum OutputMode {
    Text,
    Json,
}

pub fn print_results(
    results: Vec<Stats>,
    mode: OutputMode,
    show_lines: bool,
    show_words: bool,
    show_chars: bool,
) -> Result<(), crate::AppError>;
```

**src/cli.rs**
```rust
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "rwc", version, about)]
pub struct Args {
    #[arg(short = 'l', long)]
    pub lines: bool,
    #[arg(short = 'w', long)]
    pub words: bool,
    #[arg(short = 'c', long)]
    pub chars: bool,
    #[arg(short = 'j', long)]
    pub json: bool,
    pub files: Vec<String>,
}
```

**src/lib.rs** also contains:
```rust
#[derive(Debug)]
pub enum AppError {
    Io(std::io::Error),
    InvalidUtf8(String),
    FileNotFound(String),
}

impl std::fmt::Display for AppError { ... }
impl std::error::Error for AppError {}
```

**6. Error Handling**
All public counting and output functions return `Result<T, AppError>`.
- `AppError::Io` wraps all I/O errors
- `AppError::InvalidUtf8` for files that fail `read_to_string()`
- `AppError::FileNotFound` for missing files with clear message
- `main.rs` uses `?` and prints user-friendly messages via `eprintln!`

**7. Success Criteria (concrete acceptance tests)**

1. `echo -e "hello world\nhow are you\ntest" | rwc` → `3\t6\t23\t-`
2. `rwc --json file1.txt file2.txt` → valid JSON array containing per-file objects + a "total" object
3. `cat file.txt | rwc --json` → single JSON object (not array) with `name: "-"`
4. `rwc -l -w file.txt` → only prints lines and words columns, in that order, followed by filename
5. `rwc nonexistent.txt` → prints clear error: `rwc: cannot open 'nonexistent.txt': No such file or directory`
6. `rwc --json -l file.txt` → still outputs full JSON (flags only affect text output)
7. Empty file → `0\t0\t0\tfilename`

**8. Edge Cases to Handle**
- Empty file (all zeros)
- File containing only whitespace characters
- File with Unicode characters (é, emoji, multi-byte UTF-8) — `chars` must count `char`s, not bytes
- File with trailing newline (must be counted as a line)
- Invalid UTF-8 file → `InvalidUtf8` error with filename
- No arguments (read from stdin, name = "-")
- Multiple files + total line (total must be last and named "total")
- All flag combinations (`-l`, `-w`, `-c`, `-lw`, `-lc`, `-wc`, `-lwc`, none)
- Very large files (u64 counts, no overflow)

**Cargo.toml Requirements:**
- Exact feature flags as listed in section 3
- `edition = "2021"`
- Binary name must be `rwc`

This specification is the single source of truth. The Coder must implement **exactly** these modules, function signatures, error variants, and behaviors. The Tester will write tests against this spec.