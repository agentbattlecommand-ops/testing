//! Human-readable relative time strings.
//!
//! All output is English-only. The functions compare a [`DateTime<Utc>`]
//! against a reference point and return strings like `"yesterday"`,
//! `"3 days ago"`, or `"in 2 hours"`.

use chrono::DateTime;
use chrono::Utc;

/// Return a human-readable relative time string comparing `dt` to `Utc::now()`.
///
/// # Examples
/// ```rust
/// use datetime_utils::relative_to_now;
/// use datetime_utils::Utc;
/// use chrono::Duration;
///
/// let yesterday = Utc::now() - Duration::days(1);
/// assert_eq!(relative_to_now(yesterday), "yesterday");
///
/// let future = Utc::now() + Duration::hours(5);
/// assert_eq!(relative_to_now(future), "in 5 hours");
/// ```
pub fn relative_to_now(dt: DateTime<Utc>) -> String {
    relative_to(dt, Utc::now())
}

/// Return a human-readable relative time string comparing `dt` to `reference`.
///
/// The returned string describes `dt` from the perspective of `reference`.
///
/// # Examples
/// ```rust
/// use datetime_utils::relative_to;
/// use datetime_utils::Utc;
/// use chrono::Duration;
///
/// let reference = Utc::now();
/// let three_days_ago = reference - Duration::days(3);
/// assert_eq!(relative_to(three_days_ago, reference), "3 days ago");
///
/// let tomorrow = reference + Duration::days(1);
/// assert_eq!(relative_to(tomorrow, reference), "tomorrow");
/// ```
pub fn relative_to(dt: DateTime<Utc>, reference: DateTime<Utc>) -> String {
    let diff = dt.signed_duration_since(reference);
    let total_secs = diff.num_seconds();

    if total_secs < 0 {
        // Past
        past_string((-total_secs) as u64)
    } else {
        // Future (or same instant)
        future_string(total_secs as u64)
    }
}

/// Build the human-readable string for a past event.
///
/// `elapsed_secs` is the absolute number of seconds between the event and the
/// reference point (always ≥ 0).
fn past_string(elapsed_secs: u64) -> String {
    let elapsed_mins = elapsed_secs / 60;
    let elapsed_hours = elapsed_secs / 3600;
    let elapsed_days = elapsed_secs / 86_400;

    if elapsed_secs < 45 {
        "just now".to_string()
    } else if elapsed_secs < 90 {
        "1 minute ago".to_string()
    } else if elapsed_mins < 45 {
        format!("{} minutes ago", elapsed_mins)
    } else if elapsed_mins < 90 {
        "1 hour ago".to_string()
    } else if elapsed_hours < 22 {
        format!("{} hours ago", elapsed_hours)
    } else if elapsed_hours < 36 {
        "yesterday".to_string()
    } else if elapsed_days < 30 {
        format!("{} days ago", elapsed_days)
    } else if elapsed_days < 45 {
        "about a month ago".to_string()
    } else if elapsed_days < 365 {
        let months = (elapsed_days as f64 / 30.0).round() as u64;
        let months = months.max(2);
        format!("{} months ago", months)
    } else if elapsed_days < 545 {
        "over a year ago".to_string()
    } else {
        let years = (elapsed_days as f64 / 365.0).round() as u64;
        let years = years.max(2);
        format!("{} years ago", years)
    }
}

/// Build the human-readable string for a future event.
///
/// `until_secs` is the absolute number of seconds between the reference and
/// the event (always ≥ 0).
fn future_string(until_secs: u64) -> String {
    let until_mins = until_secs / 60;
    let until_hours = until_secs / 3600;
    let until_days = until_secs / 86_400;

    if until_secs < 45 {
        "just now".to_string()
    } else if until_secs < 90 {
        "in 1 minute".to_string()
    } else if until_mins < 45 {
        format!("in {} minutes", until_mins)
    } else if until_mins < 90 {
        "in 1 hour".to_string()
    } else if until_hours < 22 {
        format!("in {} hours", until_hours)
    } else if until_hours < 36 {
        "tomorrow".to_string()
    } else if until_days < 30 {
        format!("in {} days", until_days)
    } else if until_days < 45 {
        "in about a month".to_string()
    } else if until_days < 365 {
        let months = (until_days as f64 / 30.0).round() as u64;
        let months = months.max(2);
        format!("in {} months", months)
    } else if until_days < 545 {
        "in over a year".to_string()
    } else {
        let years = (until_days as f64 / 365.0).round() as u64;
        let years = years.max(2);
        format!("in {} years", years)
    }
}