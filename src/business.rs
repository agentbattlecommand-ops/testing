//! Business-day arithmetic (Monday–Friday, no holiday awareness).

use chrono::{Datelike, NaiveDate, Weekday};

use crate::utils::{next_day, prev_day};

/// Return `true` if `d` falls on a Monday through Friday.
///
/// Saturday and Sunday are considered non-business days.  No holiday
/// calendar is consulted.
///
/// # Examples
/// ```rust
/// use datetime_utils::{is_business_day, NaiveDate};
///
/// // Saturday 2024-01-06 is not a business day.
/// let sat = NaiveDate::from_ymd_opt(2024, 1, 6).unwrap();
/// assert!(!is_business_day(sat));
///
/// // Monday 2024-01-08 is a business day.
/// let mon = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();
/// assert!(is_business_day(mon));
/// ```
pub fn is_business_day(d: NaiveDate) -> bool {
    !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
}

/// Add `days` business days to `d`, skipping weekends.
///
/// * Positive `days` moves the date forward.
/// * Negative `days` moves the date backward.
/// * If `d` itself is a weekend, the first step is taken from the next
///   (forward) or previous (backward) business day, consistent with the
///   direction of travel.
///
/// # Examples
/// ```rust
/// use datetime_utils::{add_business_days, NaiveDate};
///
/// // Friday 2024-01-05 + 3 business days = Wednesday 2024-01-10 (skips weekend)
/// let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
/// assert_eq!(add_business_days(d, 3), NaiveDate::from_ymd_opt(2024, 1, 10).unwrap());
///
/// // Negative: move backward
/// let d2 = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
/// assert_eq!(add_business_days(d2, -3), NaiveDate::from_ymd_opt(2024, 1, 5).unwrap());
/// ```
pub fn add_business_days(d: NaiveDate, days: i32) -> NaiveDate {
    if days == 0 {
        return d;
    }

    let mut current = d;
    let mut remaining = days.unsigned_abs() as u32;

    if days > 0 {
        // Moving forward
        while remaining > 0 {
            current = next_day(current);
            if is_business_day(current) {
                remaining -= 1;
            }
        }
    } else {
        // Moving backward
        while remaining > 0 {
            current = prev_day(current);
            if is_business_day(current) {
                remaining -= 1;
            }
        }
    }

    current
}