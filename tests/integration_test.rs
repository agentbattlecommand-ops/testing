//! Integration tests for `datetime-utils`.
//!
//! All tests from the TDD test plan are implemented here.  Each test
//! module mirrors a source module for clarity.

use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Timelike, Utc};
use datetime_utils::{
    add_business_days, format_custom, format_iso_date, format_rfc3339, is_business_day,
    parse_naive_date, parse_naive_datetime, parse_utc_datetime, relative_to, relative_to_now,
    DateTimeError, NaiveDateTime,
};

// ─── parse.rs ────────────────────────────────────────────────────────────────

#[test]
fn test_parse_naive_date_iso_format() {
    let result = parse_naive_date("2024-06-15").unwrap();
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 6, 15).unwrap());
}

#[test]
fn test_parse_naive_date_leap_year() {
    let result = parse_naive_date("2024-02-29").unwrap();
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 2, 29).unwrap());
}

#[test]
fn test_parse_naive_date_non_leap_year_feb29() {
    let result = parse_naive_date("2023-02-29");
    assert!(result.is_err(), "2023-02-29 should be an error");
    let err_str = format!("{:?}", result.unwrap_err()).to_lowercase();
    assert!(
        err_str.contains("parse") || err_str.contains("invalid"),
        "Error should mention 'parse' or 'invalid', got: {}",
        err_str
    );
}

#[test]
fn test_parse_naive_date_invalid_day_30_feb() {
    let result = parse_naive_date("2024-02-30");
    assert!(result.is_err(), "2024-02-30 must return Err");
}

#[test]
fn test_parse_naive_date_empty_string() {
    let result = parse_naive_date("");
    assert!(result.is_err(), "empty string must return Err");
}

#[test]
fn test_parse_naive_date_garbage_input() {
    let result = parse_naive_date("not-a-date");
    assert!(result.is_err(), "garbage input must return Err");
}

#[test]
fn test_parse_naive_date_slash_separator_rejected() {
    let result = parse_naive_date("2024/01/15");
    assert!(
        result.is_err(),
        "slash-separated dates should not be accepted"
    );
}

#[test]
fn test_parse_naive_date_min_valid() {
    let result = parse_naive_date("0001-01-01").unwrap();
    assert_eq!(result, NaiveDate::from_ymd_opt(1, 1, 1).unwrap());
}

#[test]
fn test_parse_naive_datetime_with_space_separator() {
    let result = parse_naive_datetime("2024-03-15 14:30:00").unwrap();
    let expected = NaiveDateTime::new(
        NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(),
        NaiveTime::from_hms_opt(14, 30, 0).unwrap(),
    );
    assert_eq!(result, expected);
}

#[test]
fn test_parse_naive_datetime_iso8601_t_separator() {
    let result = parse_naive_datetime("2024-03-15T14:30:00").unwrap();
    assert_eq!(result.year(), 2024);
    assert_eq!(result.month(), 3);
    assert_eq!(result.day(), 15);
    assert_eq!(result.hour(), 14);
    assert_eq!(result.minute(), 30);
    assert_eq!(result.second(), 0);
}

#[test]
fn test_parse_naive_datetime_invalid_time() {
    let result = parse_naive_datetime("2024-03-15 25:00:00");
    assert!(result.is_err(), "hour 25 must be rejected");
}

#[test]
fn test_parse_naive_datetime_empty_string() {
    let result = parse_naive_datetime("");
    assert!(result.is_err(), "empty string must return Err");
}

#[test]
fn test_parse_utc_datetime_rfc3339() {
    let result = parse_utc_datetime("2024-06-15T10:30:00Z").unwrap();
    assert_eq!(result.year(), 2024);
    assert_eq!(result.month(), 6);
    assert_eq!(result.day(), 15);
    assert_eq!(result.hour(), 10);
    assert_eq!(result.minute(), 30);
    assert_eq!(result.second(), 0);
}

#[test]
fn test_parse_utc_datetime_rfc3339_with_offset() {
    let result = parse_utc_datetime("2024-06-15T10:30:00+00:00").unwrap();
    assert_eq!(result.year(), 2024);
    assert_eq!(result.month(), 6);
    assert_eq!(result.day(), 15);
    assert_eq!(result.hour(), 10);
}

// ─── format.rs ───────────────────────────────────────────────────────────────

#[test]
fn test_format_iso_date_basic() {
    let d = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
    assert_eq!(format_iso_date(d), "2024-06-15");
}

#[test]
fn test_format_iso_date_single_digit_month_day() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
    assert_eq!(format_iso_date(d), "2024-01-05");
}

#[test]
fn test_format_iso_date_leap_day() {
    let d = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    assert_eq!(format_iso_date(d), "2024-02-29");
}

#[test]
fn test_format_rfc3339_ends_with_z_or_utc() {
    let dt = chrono::DateTime::parse_from_rfc3339("2024-06-15T10:30:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let s = format_rfc3339(dt);
    assert!(
        s.ends_with('Z') || s.ends_with("+00:00"),
        "RFC 3339 output must end with Z or +00:00, got: {}",
        s
    );
    assert!(
        chrono::DateTime::parse_from_rfc3339(&s).is_ok(),
        "Output must be a valid RFC 3339 string, got: {}",
        s
    );
}

#[test]
fn test_format_rfc3339_now_is_valid() {
    let dt = Utc::now();
    let s = format_rfc3339(dt);
    assert!(
        chrono::DateTime::parse_from_rfc3339(&s).is_ok(),
        "format_rfc3339(Utc::now()) must produce a valid RFC 3339 string, got: {}",
        s
    );
}

#[test]
fn test_format_custom_strftime_year_month_day() {
    let dt = NaiveDate::from_ymd_opt(2024, 3, 15)
        .unwrap()
        .and_hms_opt(14, 30, 0)
        .unwrap();
    let s = format_custom(dt, "%Y/%m/%d %H:%M").unwrap();
    assert_eq!(s, "2024/03/15 14:30");
}

#[test]
fn test_format_custom_full_datetime() {
    let dt = NaiveDate::from_ymd_opt(2024, 12, 25)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let s = format_custom(dt, "%A, %B %d, %Y").unwrap();
    assert!(s.contains("Wednesday"), "Expected 'Wednesday' in '{}'", s);
    assert!(s.contains("December"), "Expected 'December' in '{}'", s);
    assert!(s.contains("25"), "Expected '25' in '{}'", s);
    assert!(s.contains("2024"), "Expected '2024' in '{}'", s);
}

#[test]
fn test_format_custom_empty_format_string() {
    let dt = NaiveDate::from_ymd_opt(2024, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    // Either Ok("") or Err(UnsupportedFormat) is acceptable; must not panic.
    match format_custom(dt, "") {
        Ok(s) => assert_eq!(s, "", "empty format must produce empty string"),
        Err(DateTimeError::UnsupportedFormat(_)) => { /* also acceptable */ }
        Err(e) => panic!("unexpected error variant: {:?}", e),
    }
}

// ─── relative.rs ─────────────────────────────────────────────────────────────

#[test]
fn test_relative_to_just_now_seconds_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::seconds(30);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("second") || s.contains("just now"),
        "Expected 'second' or 'just now', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_one_minute_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::minutes(1);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("1 minute ago") || s.contains("a minute ago") || s == "1 minute ago",
        "Expected '1 minute ago' or 'a minute ago', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_45_minutes_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::minutes(45);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("45 minutes ago"),
        "Expected '45 minutes ago', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_yesterday() {
    let reference = Utc::now();
    let dt = reference - Duration::days(1);
    let s = relative_to(dt, reference);
    assert_eq!(s, "yesterday");
}

#[test]
fn test_relative_to_3_days_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::days(3);
    let s = relative_to(dt, reference);
    assert_eq!(s, "3 days ago");
}

#[test]
fn test_relative_to_one_week_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::weeks(1);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("7 days ago") || s.contains("week"),
        "Expected '7 days ago' or a week-related string, got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_30_days_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::days(30);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("month") || s.contains("30 days"),
        "Expected 'month' or '30 days', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_over_a_year_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::days(400);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("year"),
        "Expected string containing 'year', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_now_yesterday() {
    let dt = Utc::now() - Duration::days(1);
    let s = relative_to_now(dt);
    assert_eq!(s, "yesterday");
}

#[test]
fn test_relative_to_now_in_5_hours() {
    let dt = Utc::now() + Duration::hours(5);
    let s = relative_to_now(dt);
    assert_eq!(s, "in 5 hours");
}

#[test]
fn test_relative_to_tomorrow() {
    let reference = Utc::now();
    let dt = reference + Duration::days(1);
    let s = relative_to(dt, reference);
    assert_eq!(s, "tomorrow");
}

#[test]
fn test_relative_to_in_3_days() {
    let reference = Utc::now();
    let dt = reference + Duration::days(3);
    let s = relative_to(dt, reference);
    assert_eq!(s, "in 3 days");
}

#[test]
fn test_relative_to_in_2_hours() {
    let reference = Utc::now();
    let dt = reference + Duration::hours(2);
    let s = relative_to(dt, reference);
    assert_eq!(s, "in 2 hours");
}

#[test]
fn test_relative_to_over_a_year_future() {
    let reference = Utc::now();
    let dt = reference + Duration::days(400);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("year"),
        "Expected string containing 'year', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_same_instant() {
    let reference = Utc::now();
    let dt = reference;
    let s = relative_to(dt, reference);
    assert!(
        !s.is_empty(),
        "relative_to for the same instant must not return empty string"
    );
    assert!(
        s.contains("just now") || s.contains("now") || s.contains("0"),
        "Expected 'just now', 'now', or '0', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_5_months_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::days(150);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("month"),
        "Expected string containing 'month', got: '{}'",
        s
    );
}

// ─── business.rs ─────────────────────────────────────────────────────────────

#[test]
fn test_is_business_day_monday() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap(); // Monday
    assert!(is_business_day(d));
}

#[test]
fn test_is_business_day_friday() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(); // Friday
    assert!(is_business_day(d));
}

#[test]
fn test_is_business_day_saturday() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 6).unwrap(); // Saturday
    assert!(!is_business_day(d));
}

#[test]
fn test_is_business_day_sunday() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 7).unwrap(); // Sunday
    assert!(!is_business_day(d));
}

#[test]
fn test_is_business_day_all_days_of_week() {
    // Mon 2024-01-08 through Sun 2024-01-14
    let days: Vec<NaiveDate> = (8u32..=14)
        .map(|day| NaiveDate::from_ymd_opt(2024, 1, day).unwrap())
        .collect();

    let results: Vec<bool> = days.iter().map(|&d| is_business_day(d)).collect();
    // Mon Tue Wed Thu Fri Sat Sun
    assert_eq!(results, vec![true, true, true, true, true, false, false]);
    assert_eq!(results.iter().filter(|&&b| b).count(), 5);
    assert_eq!(results.iter().filter(|&&b| !b).count(), 2);
}

#[test]
fn test_add_business_days_simple_within_week() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap(); // Monday
    let result = add_business_days(d, 3);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 11).unwrap()); // Thursday
}

#[test]
fn test_add_business_days_skip_weekend() {
    // Friday 2024-01-05 + 3 business days = Wednesday 2024-01-10
    let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
    let result = add_business_days(d, 3);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 10).unwrap());
}

#[test]
fn test_add_business_days_zero() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap(); // Monday
    let result = add_business_days(d, 0);
    assert_eq!(result, d);
}

#[test]
fn test_add_business_days_negative() {
    // Wednesday 2024-01-10 - 3 business days = Friday 2024-01-05
    let d = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
    let result = add_business_days(d, -3);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 5).unwrap());
}

#[test]
fn test_add_business_days_negative_across_weekend() {
    // Monday 2024-01-08 - 1 business day = Friday 2024-01-05
    let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();
    let result = add_business_days(d, -1);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 5).unwrap());
}

#[test]
fn test_add_business_days_month_boundary() {
    // Friday 2024-01-26 + 5 business days = Friday 2024-02-02
    let d = NaiveDate::from_ymd_opt(2024, 1, 26).unwrap(); // Friday
    let result = add_business_days(d, 5);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 2, 2).unwrap()); // Friday
}

#[test]
fn test_add_business_days_year_boundary() {
    // Friday 2023-12-29 + 1 business day = Monday 2024-01-01 (no holidays)
    let d = NaiveDate::from_ymd_opt(2023, 12, 29).unwrap(); // Friday
    let result = add_business_days(d, 1);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()); // Monday
}

#[test]
fn test_add_business_days_leap_year() {
    // Wednesday 2024-02-28 + 1 business day = Thursday 2024-02-29 (leap year)
    let d = NaiveDate::from_ymd_opt(2024, 2, 28).unwrap();
    let result = add_business_days(d, 1);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 2, 29).unwrap());
}

#[test]
fn test_add_business_days_large_forward() {
    // Monday 2024-01-08 + 10 business days = Monday 2024-01-22
    let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();
    let result = add_business_days(d, 10);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 22).unwrap());
}

#[test]
fn test_add_business_days_from_friday_spec() {
    // Spec success criterion: Friday 2024-01-05 + 3 = 2024-01-10
    let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
    let result = add_business_days(d, 3);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 10).unwrap());
}

#[test]
fn test_add_business_days_5_from_last_friday_of_jan() {
    // Friday 2024-01-26 + 5 business days crosses month boundary into February
    let d = NaiveDate::from_ymd_opt(2024, 1, 26).unwrap();
    let result = add_business_days(d, 5);
    // Mon 29, Tue 30, Wed 31, Thu Feb-1, Fri Feb-2
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 2, 2).unwrap());
}

// ─── Additional edge-case tests ───────────────────────────────────────────────

#[test]
fn test_parse_naive_date_returns_correct_type() {
    let result = parse_naive_date("2024-06-15");
    assert!(result.is_ok());
    let d = result.unwrap();
    assert_eq!(d.year(), 2024);
    assert_eq!(d.month(), 6);
    assert_eq!(d.day(), 15);
}

#[test]
fn test_parse_naive_datetime_midnight() {
    let result = parse_naive_datetime("2024-01-01 00:00:00").unwrap();
    assert_eq!(result.hour(), 0);
    assert_eq!(result.minute(), 0);
    assert_eq!(result.second(), 0);
}

#[test]
fn test_format_iso_date_end_of_year() {
    let d = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    assert_eq!(format_iso_date(d), "2024-12-31");
}

#[test]
fn test_is_business_day_wednesday() {
    let d = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap(); // Wednesday
    assert!(is_business_day(d));
}

#[test]
fn test_relative_to_1_hour_ago() {
    let reference = Utc::now();
    let dt = reference - Duration::hours(1);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("hour"),
        "Expected string containing 'hour', got: '{}'",
        s
    );
}

#[test]
fn test_relative_to_in_1_minute() {
    let reference = Utc::now();
    let dt = reference + Duration::minutes(1);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("minute") || s.contains("1 min"),
        "Expected minute-related string, got: '{}'",
        s
    );
}

#[test]
fn test_parse_utc_datetime_invalid() {
    let result = parse_utc_datetime("not-a-datetime");
    assert!(result.is_err(), "invalid string must return Err");
}

#[test]
fn test_parse_utc_datetime_empty() {
    let result = parse_utc_datetime("");
    assert!(result.is_err(), "empty string must return Err");
}

#[test]
fn test_add_business_days_starting_on_saturday_forward() {
    // Saturday + 1 business day = Monday
    let d = NaiveDate::from_ymd_opt(2024, 1, 6).unwrap(); // Saturday
    let result = add_business_days(d, 1);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 8).unwrap()); // Monday
}

#[test]
fn test_add_business_days_starting_on_sunday_forward() {
    // Sunday + 1 business day = Monday
    let d = NaiveDate::from_ymd_opt(2024, 1, 7).unwrap(); // Sunday
    let result = add_business_days(d, 1);
    assert_eq!(result, NaiveDate::from_ymd_opt(2024, 1, 8).unwrap()); // Monday
}

#[test]
fn test_relative_to_45_minutes_future() {
    let reference = Utc::now();
    let dt = reference + Duration::minutes(45);
    let s = relative_to(dt, reference);
    assert!(
        s.contains("45 minutes") || s.contains("hour"),
        "Expected '45 minutes' or 'hour', got: '{}'",
        s
    );
}