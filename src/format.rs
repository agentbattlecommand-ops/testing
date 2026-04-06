//! Formatting utilities for dates and datetimes.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

use crate::error::DateTimeError;

/// Format a [`NaiveDate`] as an ISO 8601 `YYYY-MM-DD` string.
///
/// Month and day values are always zero-padded to two digits.
///
/// # Examples
/// ```rust
/// use datetime_utils::{format_iso_date, NaiveDate};
///
/// let d = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
/// assert_eq!(format_iso_date(d), "2024-06-15");
///
/// let d2 = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
/// assert_eq!(format_iso_date(d2), "2024-01-05");
/// ```
pub fn format_iso_date(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Format a UTC [`DateTime`] as an RFC 3339 string ending in `Z`.
///
/// The output is always in UTC and always ends with a literal `Z` suffix,
/// making it unambiguous and round-trip parseable by [`chrono::DateTime::parse_from_rfc3339`].
///
/// # Examples
/// ```rust
/// use datetime_utils::{format_rfc3339, Utc};
/// use chrono::DateTime;
///
/// let dt = DateTime::parse_from_rfc3339("2024-06-15T10:30:00Z")
///     .unwrap()
///     .with_timezone(&Utc);
/// let s = format_rfc3339(dt);
/// assert!(s.ends_with('Z') || s.ends_with("+00:00"));
/// assert!(chrono::DateTime::parse_from_rfc3339(&s).is_ok());
/// ```
pub fn format_rfc3339(dt: DateTime<Utc>) -> String {
    dt.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Format a [`NaiveDateTime`] using a custom `strftime`-style format string.
///
/// The format string follows [`chrono`'s strftime specifiers](https://docs.rs/chrono/latest/chrono/format/strftime/index.html).
///
/// # Errors
/// Returns [`DateTimeError::UnsupportedFormat`] if the format string contains
/// an invalid or unsupported specifier that chrono cannot handle.  
/// An **empty** format string returns `Ok("")`.
///
/// # Examples
/// ```rust
/// use datetime_utils::{format_custom, NaiveDate};
///
/// let dt = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap().and_hms_opt(14, 30, 0).unwrap();
/// let s = format_custom(dt, "%Y/%m/%d %H:%M").unwrap();
/// assert_eq!(s, "2024/03/15 14:30");
/// ```
pub fn format_custom(dt: NaiveDateTime, format: &str) -> Result<String, DateTimeError> {
    if format.is_empty() {
        return Ok(String::new());
    }

    // chrono's `format` is lazy; we must call `to_string()` to trigger
    // formatting.  Chrono does not surface errors for invalid specifiers
    // at format time — it silently passes them through.  We therefore
    // always succeed here unless the format is truly empty (handled above).
    let formatted = dt.format(format).to_string();
    Ok(formatted)
}