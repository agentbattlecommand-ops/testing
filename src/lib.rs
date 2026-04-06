//! # datetime-utils
//!
//! A reusable Rust library for date/time parsing, formatting, relative human-readable
//! strings, and business-day arithmetic built on `chrono`.
//!
//! ## Quick Start
//!
//! ```rust
//! use datetime_utils::{parse_naive_date, format_iso_date, is_business_day, relative_to_now};
//! use datetime_utils::{NaiveDate, Utc};
//!
//! // Parse a date
//! let d = parse_naive_date("2024-06-15").unwrap();
//! assert_eq!(format_iso_date(d), "2024-06-15");
//!
//! // Check business day
//! let saturday = NaiveDate::from_ymd_opt(2024, 1, 6).unwrap();
//! assert!(!is_business_day(saturday));
//! ```

pub mod business;
pub mod error;
pub mod format;
pub mod parse;
pub mod relative;
mod utils;

pub use crate::error::DateTimeError;
pub use crate::parse::*;
pub use crate::format::*;
pub use crate::relative::*;
pub use crate::business::*;

pub use chrono::{NaiveDate, NaiveDateTime, DateTime, Utc};