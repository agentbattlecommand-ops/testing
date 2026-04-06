**StealthForge V1 — Architect Specification**

**1. Project Name and one-line description**

**Project Name:** `datetime-utils`  
**Description:** A zero-dependency, reusable Rust library for date/time parsing, formatting, relative human strings, and business-day arithmetic built on `chrono`.

**2. Architecture Overview**

**Modules & Responsibilities:**
- `src/lib.rs` — Public API surface, re-exports, and documentation examples
- `src/error.rs` — `DateTimeError` enum (single source of truth for all errors)
- `src/parse.rs` — All parsing logic (ISO 8601, RFC 3339, YYYY-MM-DD, YYYY-MM-DD HH:MM:SS)
- `src/format.rs` — All formatting logic (predefined formats + custom strftime-style)
- `src/relative.rs` — Human-readable relative time strings ("yesterday", "3 days ago", "in 2 hours")
- `src/business.rs` — Business day checks and arithmetic (Mon–Fri only, no holidays)
- `src/utils.rs` — Private internal helpers (not re-exported)

**Text Data Flow Diagram:**
```
User → lib.rs (public functions) 
          ↓
    ┌─────▼─────┬─────────────┬─────────────┐
    │   parse   │   format    │   relative  │
    └─────▲─────┴─────▲───────┴─────▲───────┘
          │           │             │
    error.rs     chrono types    business.rs
          │           │             │
          └───────────▼─────────────┘
                     utils.rs (private)
```

**Key Abstractions:**
- All public functions operate on `chrono::NaiveDate`, `NaiveDateTime`, or `DateTime<Utc>`
- No `Tz` or timezone conversion (per scope)
- Errors are always `Result<T, DateTimeError>`
- Business day logic treats Saturday and Sunday as non-business days

**3. Tech Stack**

- Rust 2021 edition, MSRV 1.75
- `chrono = "0.4.38"` (default features only)
- `thiserror = "1.0"`
- No other dependencies

**Cargo.toml exact content:**
```toml
[package]
name = "datetime-utils"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[lib]
crate-type = ["lib"]

[dependencies]
chrono = "0.4.38"
thiserror = "1.0"
```

**4. Module Structure (SINGLE SOURCE OF TRUTH)**

```
src/
├── lib.rs
├── error.rs
├── parse.rs
├── format.rs
├── relative.rs
├── business.rs
└── utils.rs
```

**Rules (Coder must obey):**
- Exactly one file per module. No `_1.rs`, no `_2.rs`, no duplicates.
- `src/lib.rs` MUST contain `pub mod` declarations for every module listed above except `utils` (which must be `mod utils;` — private).
- `lib.rs` must re-export the public API cleanly.

**5. Public API (exact signatures)**

In `src/lib.rs`:
```rust
pub use crate::error::DateTimeError;
pub use crate::parse::*;
pub use crate::format::*;
pub use crate::relative::*;
pub use crate::business::*;

pub use chrono::{NaiveDate, NaiveDateTime, DateTime, Utc};
```

**Exact public functions:**

```rust
// parse.rs
pub fn parse_naive_date(s: &str) -> Result<NaiveDate, DateTimeError>;
pub fn parse_naive_datetime(s: &str) -> Result<NaiveDateTime, DateTimeError>;
pub fn parse_utc_datetime(s: &str) -> Result<DateTime<Utc>, DateTimeError>;

// format.rs
pub fn format_iso_date(d: NaiveDate) -> String;
pub fn format_rfc3339(dt: DateTime<Utc>) -> String;
pub fn format_custom(dt: NaiveDateTime, format: &str) -> Result<String, DateTimeError>;

// relative.rs
pub fn relative_to_now(dt: DateTime<Utc>) -> String;
pub fn relative_to(dt: DateTime<Utc>, reference: DateTime<Utc>) -> String;

// business.rs
pub fn is_business_day(d: NaiveDate) -> bool;
pub fn add_business_days(d: NaiveDate, days: i32) -> NaiveDate;
```

**6. Error Handling**

```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum DateTimeError {
    #[error("Failed to parse date/time: {0}")]
    Parse(#[from] chrono::ParseError),
    
    #[error("Invalid date or time: {0}")]
    InvalidDate(String),
    
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
    
    #[error("Internal error: {0}")]
    Internal(String),
}
```

All public parsing and `format_custom` functions must return `Result<_, DateTimeError>`.

**7. Success Criteria (must pass as documented examples)**

1. `parse_naive_date("2024-02-29")` → `Ok(NaiveDate::from_ymd_opt(2024, 2, 29).unwrap())`
2. `relative_to_now(Utc::now() - chrono::Duration::days(1))` → `"yesterday"`
3. `relative_to_now(Utc::now() + chrono::Duration::hours(5))` → `"in 5 hours"`
4. `is_business_day(NaiveDate::from_ymd_opt(2024, 1, 6).unwrap())` → `false` (Saturday)
5. `add_business_days(NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(), 3)` → `2024-01-10` (skips weekend)
6. `format_rfc3339(Utc::now())` must produce valid RFC 3339 string ending in `Z`

All functions must have `///` examples that pass `cargo test --doc`.

**8. Edge Cases (must be handled)**

1. Invalid date: `parse_naive_date("2024-02-30")` → `Err(DateTimeError::InvalidDate(...))`
2. Leap year boundary: `add_business_days(NaiveDate::from_ymd_opt(2024, 2, 28).unwrap(), 1)` → `2024-02-29`
3. Negative business days: `add_business_days(NaiveDate::from_ymd_opt(2024, 1, 10).unwrap(), -3)` must go backwards correctly
4. Relative time for > 1 year: `relative_to_now(Utc::now() - chrono::Duration::days(400))` → `"over a year ago"`
5. Parsing with different separators: `"2024/01/15"` and `"2024-01-15 10:30:00"` must be accepted or rejected with clear error
6. Month/year rollover in business day arithmetic (e.g. adding 5 business days to last Friday of month)

**Additional Non-Negotiable Requirements**

- All public types must derive `#[derive(Debug, Clone, PartialEq)]` where appropriate.
- Business day tests must cover month/year boundaries and leap years.
- Library must compile with `cargo clippy --all-targets -- -D warnings`.
- `utils.rs` must not be public.
- `lib.rs` must contain the exact `pub mod` declarations for all modules.

This specification is the **single source of truth**. The Coder must implement exactly what is written here. No deviations in module names, function signatures, or error variants are allowed.

**Confirmation:** I have reviewed the Refined Mission. The above spec aligns with all "In scope" items and respects all "Out of scope" boundaries (no timezones, no serde, no binary, no holidays). No changes requested.