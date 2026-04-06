**1. Project Name and one-line description**
**Project Name:** tempconv
**Description:** A Rust CLI binary that converts temperatures between Celsius, Fahrenheit, and Kelvin with colored terminal output and comprehensive testing.

**2. Architecture Overview**
**Modules:**
- `src/lib.rs` — public API re-exports and module declarations (single source of truth)
- `src/cli.rs` — Clap argument parsing and validation
- `src/converter.rs` — Unit enum, parsing, and all conversion logic
- `src/error.rs` — Custom error types
- `src/main.rs` — CLI entry point (thin wrapper)
- `tests/integration_test.rs` — Integration tests using assert_cmd

**Data Flow (text diagram):**
```
Command line → cli::parse() → Cli { value: f64, from: Unit, to: Unit }
                          ↓
                converter::convert_temperature(value, from, to) → f64
                          ↓
                converter::format_output(result, to_unit) → colored String
                          ↓
                       stdout (with color) or Error → colored error + non-zero exit
```

**Key Abstractions:**
- `Unit` enum (Copy, Clone, Debug, PartialEq, Eq)
- Pure conversion functions (no side effects)
- `Error` enum that implements `std::error::Error` + `Send + Sync + 'static`

**3. Tech Stack**
- Rust 2021 edition, MSRV 1.70+
- `clap = { version = "4.4", features = ["derive"] }`
- `colored = "2.1"`
- `anyhow = "1.0"`
- `thiserror = "1.0"`
- Dev dependencies:
  - `assert_cmd = "2.0"`
  - `predicates = "3.0"`

**4. Module Structure**
```
src/lib.rs
src/main.rs
src/cli.rs
src/converter.rs
src/error.rs
tests/integration_test.rs
```

`src/lib.rs` MUST contain exactly:
```rust
pub mod cli;
pub mod converter;
pub mod error;

pub use cli::Cli;
pub use converter::{convert_temperature, format_output, parse_unit, Unit};
pub use error::Error;
```

**5. Public API — exact function signatures**
```rust
// src/converter.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

impl std::str::FromStr for Unit { /* implemented */ }

pub fn parse_unit(s: &str) -> Result<Unit, Error>;

pub fn convert_temperature(value: f64, from: Unit, to: Unit) -> f64;

pub fn format_output(value: f64, unit: Unit) -> colored::ColoredString;

// src/cli.rs
#[derive(Debug, PartialEq)]
pub struct Cli {
    pub value: f64,
    pub from: Unit,
    pub to: Unit,
}

pub fn parse() -> Result<Cli, Error>;
```

**6. Error Handling**
```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid unit: '{0}'. Use C, F, or K (case insensitive)")]
    InvalidUnit(String),

    #[error("Invalid numeric value: '{0}'")]
    InvalidValue(String),

    #[error("Failed to parse arguments: {0}")]
    Clap(#[from] clap::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
```
All public functions that can fail return `Result<T, Error>`. `main.rs` uses `anyhow::Result` only as a final wrapper for `?` on `Error`.

**7. Success Criteria (5+ concrete acceptance tests)**
1. `tempconv 25.0 C F` → prints `77.00 °F` in **red** (exactly 2 decimals)
2. `tempconv 100 C K` → prints `373.15 K` in **green**
3. `tempconv 32 F C` → prints `0.00 °C` in **cyan**
4. `tempconv 273.15 K C` → prints `0.00 °C` in **cyan**
5. `tempconv 25.0 c f` (lowercase) → prints `77.00 °F` in **red**
6. `tempconv 0 K C` → prints `-273.15 °C` in **cyan**

All outputs must end with a newline. `--help` must contain usage information including positional arguments.

**8. Edge Cases (must be handled)**
1. Absolute zero: `0 K F` → ` -459.67 °F` (red)
2. Negative temperature: `-40 C F` → `-40.00 °F` (red)
3. Same unit conversion: `100 C C` → `100.00 °C` (cyan)
4. Invalid unit: `tempconv 25 X C` → clear error + exit code 1
5. Non-numeric value: `tempconv abc C F` → clear error + exit code 1
6. Missing arguments → clap help or error (non-zero exit)
7. Extremely large value: `1e10 K F` must not panic (f64 limits respected)

**Additional Non-Negotiable Requirements**
- All structs/enums used in tests MUST derive `PartialEq, Eq, Debug`.
- Output is **always** formatted to exactly 2 decimal places using `"{:.2}"`.
- Colors: Cyan for Celsius, Red for Fahrenheit, Green for Kelvin (based on *output* unit).
- No floating-point tolerance in unit tests beyond `±0.01` for conversion verification.
- `cargo test` and `cargo build --release` must pass cleanly.
- Exactly one file per module — no `converter_test.rs`, no `cli_1.rs`, etc.

This specification is the single source of truth. The Coder must implement the code to match these exact module paths, function signatures, error variants, and acceptance criteria literally.