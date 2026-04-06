**StealthForge V1 — Architect Specification**

**1. Project Name and one-line description**

**Project Name:** `jp`  
**Description:** A fast, zero-config Rust CLI that pretty-prints JSON (2-space indent) with syntax highlighting, automatic color detection, and a `--no-color` override.

**2. Architecture Overview**

**Modules**
- `src/lib.rs` — Public API re-exports and module declarations (single source of truth)
- `src/args.rs` — Clap derive-based CLI argument definition
- `src/formatter.rs` — JSON parsing + recursive colored pretty-printer
- `src/main.rs` — Thin CLI entrypoint that wires args → input → formatter → output
- `tests/integration_test.rs` — Black-box acceptance tests

**Data Flow (text diagram)**
```
stdin or File (args.input) 
    ↓ (read_to_string)
Raw JSON String 
    ↓ (formatter::pretty_print_json)
serde_json::Value 
    ↓ (recursive format_value_inner)
Colored / Plain String (with 2-space indent)
    ↓ (print! or eprintln!)
stdout / stderr
```

**Key Abstractions**
- `CliArgs` (clap struct)
- `ColorMode` (determined once at startup)
- Recursive visitor pattern on `&serde_json::Value` that writes into a single `String` (avoids many small allocations)
- All color decisions are made *before* formatting; no runtime checks inside the hot path.

**3. Tech Stack (exact versions)**

```toml
[package]
name = "jp"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[dependencies]
clap = { version = "4.5", features = ["derive", "env"] }
serde_json = "1.0"
owo-colors = "4.0"
is-terminal = "0.1"
anyhow = "1.0"
```

**4. Module Structure (exact file paths)**

```
src/lib.rs
src/main.rs
src/args.rs
src/formatter.rs
tests/integration_test.rs
```

**5. Public API (exact signatures)**

**`src/lib.rs`**
```rust
pub mod args;
pub mod formatter;

pub use args::CliArgs;
pub use formatter::{pretty_print_json, should_use_color};
```

**`src/formatter.rs`**
```rust
use anyhow::Result;
use serde_json::Value;
use std::path::Path;

/// Main entry point for the library. Parses and pretty-prints JSON.
pub fn pretty_print_json(input: &str, use_color: bool) -> Result<String>;

/// Determines whether colors should be emitted (respects --no-color, is-terminal, and NO_COLOR env var)
pub fn should_use_color(no_color_flag: bool) -> bool;

/// Internal recursive formatter (exposed only for testing)
pub(crate) fn format_value_inner(
    value: &Value,
    use_color: bool,
    indent_level: usize,
    output: &mut String,
);
```

**`src/args.rs`**
```rust
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "jp", version, about = "Pretty-print JSON with syntax highlighting")]
pub struct CliArgs {
    /// JSON file to read (defaults to stdin)
    #[arg(value_name = "FILE")]
    pub input: Option<PathBuf>,

    /// Disable all colors
    #[arg(long, env = "NO_COLOR", action = clap::ArgAction::SetTrue, default_value_t = false)]
    pub no_color: bool,
}
```

**6. Error Handling**

All fallible public functions return `anyhow::Result<T>`.  
No custom error enum (to stay within the approved dependency list).  
Common error contexts used:

- `"Failed to read input from {}"`
- `"Invalid JSON: {}"`
- `"Failed to write to stdout"`

`main.rs` uses `anyhow::Result<()>` and lets `?` propagate. On error, `anyhow` prints to stderr and the process exits with code 1.

**7. Success Criteria (concrete acceptance tests)**

1. `echo '{"foo": 42, "bar": "baz", "active": true, "n": null}' | jp`  
   → Pretty-printed (2 spaces) with colors: keys=blue, strings=green, numbers=yellow, bool/null=magenta.

2. `jp --no-color test.json` or `jp test.json | cat`  
   → Plain text output with **no** ANSI escape sequences.

3. `echo '{' | jp`  
   → Prints descriptive error to stderr ("Invalid JSON: ...") and exits with code 1.

4. `jp --help`  
   → Shows usage, positional FILE argument, `--no-color` flag, and environment variable note.

5. Large JSON (≥ 5 MB) processes in < 500ms on a typical laptop with no excessive memory usage.

6. `tests/integration_test.rs` contains round-trip tests using `assert_eq!` on the non-colored output.

**8. Edge Cases (must be handled)**

1. Empty object `{}`, empty array `[]`, and `null` as root.
2. Deeply nested structures (up to JSON parser limit).
3. Strings containing escaped quotes, newlines, and unicode (e.g. emoji).
4. Numbers: large integers, floats, negative, scientific notation.
5. Input from non-existent file → clear IO error.
6. Piped output (`jp file.json | cat`) must disable colors automatically.
7. `NO_COLOR=1` environment variable must disable colors even on a terminal.
8. `--no-color` flag must override terminal detection.
9. Very large string values (> 1 MB) must not cause stack overflows in recursion (use iterative indentation where possible, but recursive visitor is acceptable for JSON depth limits).

**Additional Non-Negotiable Requirements**

- `src/lib.rs` MUST contain:
  ```rust
  pub mod args;
  pub mod formatter;
  pub use args::CliArgs;
  pub use formatter::{pretty_print_json, should_use_color};
  ```
- All structs/enums used in tests MUST derive `PartialEq, Eq, Debug`.
- `Cargo.toml` must use the exact dependency spec from section 3.
- Formatter must use **exactly 2 spaces** for indentation (no tabs, no configurable indent).
- Color palette (when enabled):
  - Object keys: blue
  - Strings: green
  - Numbers: yellow
  - `true`/`false`/`null`: magenta
  - Brackets, braces, commas, colons: default color

This document is the **single source of truth**. The Coder must implement the code **exactly** as specified. The Tester will write tests against the acceptance criteria and edge cases listed above.

**End of Specification**