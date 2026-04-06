//! Private internal helpers shared across modules.

use chrono::NaiveDate;

/// Returns `true` if the given year is a leap year according to the
/// proleptic Gregorian calendar rules used by chrono.
#[allow(dead_code)]
pub(crate) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Advance `d` by exactly one calendar day.
pub(crate) fn next_day(d: NaiveDate) -> NaiveDate {
    d.succ_opt().unwrap_or(d)
}

/// Move `d` back by exactly one calendar day.
pub(crate) fn prev_day(d: NaiveDate) -> NaiveDate {
    d.pred_opt().unwrap_or(d)
}