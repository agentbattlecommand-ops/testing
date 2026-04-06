//! Parsing utilities for dates and datetimes.
//!
//! Supported formats
//! -----------------
//! * [`parse_naive_date`]     — `YYYY-MM-DD`
//! * [`parse_naive_datetime`] — `YYYY-MM-DD HH:MM:SS` or `YYYY-MM-DDTHH:MM:SS`
//! * [`parse_utc_datetime`]   — RFC 3339 / ISO 8601 with timezone offset

use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};

use crate::error::DateTimeError;

/// Parse a date string in `YYYY-MM-DD` format.
///
/// # Errors
/// Returns [`DateTimeError::InvalidDate`] when the string matches the expected
/// format but represents a calendar date that does not exist (e.g. `2024-02-30`).
/// Returns [`DateTimeError::Parse`] for strings that do not match the format at all.
///
/// # Examples
/// ```rust
/// use datetime_utils::parse_naive_date;
/// use datetime_utils::NaiveDate;
///
/// let d = parse_naive_date("2024-06-15").unwrap();
/// assert_eq!(d, NaiveDate::from_ymd_opt(2024, 6, 15).unwrap());
///
/// assert!(parse_naive_date("2024-02-30").is_err());
/// assert!(parse_naive_date("not-a-date").is_err());
/// ```
pub fn parse_naive_date(s: &str) -> Result<NaiveDate, DateTimeError> {
    if s.is_empty() {
        return Err(DateTimeError::InvalidDate(
            "input string is empty".to_string(),
        ));
    }

    // Only accept the canonical YYYY-MM-DD hyphen-separated format.
    // chrono's %Y-%m-%d will parse the structural tokens but will return a
    // ParseError if the resulting date is out of range (e.g. Feb 30).
    // We surface that as InvalidDate for cleaner consumer messages.
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| {
        // chrono reports "input is out of range" for dates like Feb-30.
        let msg = e.to_string().to_lowercase();
        if msg.contains("out of range") || msg.contains("impossible") {
            DateTimeError::InvalidDate(format!("'{}' is not a valid calendar date", s))
        } else {
            DateTimeError::InvalidDate(format!("'{}' does not match YYYY-MM-DD: {}", s, e))
        }
    })
}

/// Parse a naive datetime string in `YYYY-MM-DD HH:MM:SS` or
/// `YYYY-MM-DDTHH:MM:SS` format (no timezone).
///
/// # Errors
/// Returns [`DateTimeError::InvalidDate`] for out-of-range components.
/// Returns [`DateTimeError::Parse`] for unrecognised formats.
///
/// # Examples
/// ```rust
/// use datetime_utils::parse_naive_datetime;
/// use datetime_utils::NaiveDate;
/// use chrono::NaiveTime;
///
/// let dt = parse_naive_datetime("2024-03-15 14:30:00").unwrap();
/// assert_eq!(dt.date(), NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
/// assert_eq!(dt.time(), NaiveTime::from_hms_opt(14, 30, 0).unwrap());
/// ```
pub fn parse_naive_datetime(s: &str) -> Result<NaiveDateTime, DateTimeError> {
    if s.is_empty() {
        return Err(DateTimeError::InvalidDate(
            "input string is empty".to_string(),
        ));
    }

    // Try space-separated format first, then T-separated.
    let result = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S"));

    result.map_err(|e| {
        let msg = e.to_string().to_lowercase();
        if msg.contains("out of range") || msg.contains("impossible") {
            DateTimeError::InvalidDate(format!("'{}' contains an invalid date or time component", s))
        } else {
            DateTimeError::InvalidDate(format!(
                "'{}' does not match YYYY-MM-DD HH:MM:SS or YYYY-MM-DDTHH:MM:SS: {}",
                s, e
            ))
        }
    })
}

/// Parse an RFC 3339 / ISO 8601 datetime string into a UTC [`DateTime`].
///
/// Strings with a non-zero offset (e.g. `+05:30`) are converted to UTC.
///
/// # Errors
/// Returns [`DateTimeError::Parse`] when the string is not a valid RFC 3339
/// datetime.
///
/// # Examples
/// ```rust
/// use datetime_utils::parse_utc_datetime;
/// use chrono::Datelike;
///
/// let dt = parse_utc_datetime("2024-06-15T10:30:00Z").unwrap();
/// assert_eq!(dt.year(), 2024);
/// assert_eq!(dt.month(), 6);
/// assert_eq!(dt.day(), 15);
/// ```
pub fn parse_utc_datetime(s: &str) -> Result<DateTime<Utc>, DateTimeError> {
    if s.is_empty() {
        return Err(DateTimeError::InvalidDate(
            "input string is empty".to_string(),
        ));
    }

    DateTime::parse_from_rfc3339(s)
        .map(|dt| Utc.from_utc_datetime(&dt.naive_utc()))
        .map_err(|e| DateTimeError::Parse(e))
}