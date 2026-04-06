

# StealthForge V1 — Comprehensive Test Specification

## Test Plan for `datetime-utils` Library

---

## UNIT TESTS — `parse.rs` (14 tests)

### `test_parse_naive_date_iso_format`
- **Setup:** `let input = "2024-06-15";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Ok(NaiveDate::from_ymd_opt(2024, 6, 15).unwrap())`

### `test_parse_naive_date_leap_year`
- **Setup:** `let input = "2024-02-29";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Ok(NaiveDate::from_ymd_opt(2024, 2, 29).unwrap())`

### `test_parse_naive_date_non_leap_year_feb29`
- **Setup:** `let input = "2023-02-29";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Err(e)` where `e` matches `DateTimeError::InvalidDate(_)` or `DateTimeError::Parse(_)`. The error debug string must contain either "parse" or "invalid" (case-insensitive).

### `test_parse_naive_date_invalid_day_30_feb`
- **Setup:** `let input = "2024-02-30";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Err(e)` — must be `DateTimeError::InvalidDate(..)` or `DateTimeError::Parse(..)`. Must be `Err`, never `Ok`.

### `test_parse_naive_date_empty_string`
- **Setup:** `let input = "";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Err(_)` — any `DateTimeError` variant. Must not panic.

### `test_parse_naive_date_garbage_input`
- **Setup:** `let input = "not-a-date";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Err(_)` — any `DateTimeError` variant. Must not panic.

### `test_parse_naive_date_slash_separator_rejected`
- **Setup:** `let input = "2024/01/15";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Err(_)` — slash-separated dates are NOT a supported format per the spec (only `YYYY-MM-DD`).

### `test_parse_naive_date_min_valid`
- **Setup:** `let input = "0001-01-01";`
- **Action:** `parse_naive_date(input)`
- **Assertion:** `Ok(NaiveDate::from_ymd_opt(1, 1, 1).unwrap())`

### `test_parse_naive_datetime_with_space_separator`
- **Setup:** `let input = "2024-03-15 14:30:00";`
- **Action:** `parse_naive_datetime(input)`
- **Assertion:** `Ok(NaiveDateTime::new(NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(), chrono::NaiveTime::from_hms_opt(14, 30, 0).unwrap()))`

### `test_parse_naive_datetime_iso8601_t_separator`
- **Setup:** `let input = "2024-03-15T14:30:00";`
- **Action:** `parse_naive_datetime(input)`
- **Assertion:** `Ok(NaiveDateTime)` with year=2024, month=3, day=15, hour=14, min=30, sec=0.

### `test_parse_naive_datetime_invalid_time`
- **Setup:** `let input = "2024-03-15 25:00:00";`
- **Action:** `parse_naive_datetime(input)`
- **Assertion:** `Err(_)` — hour 25 is invalid. Must not panic.

### `test_parse_naive_datetime_empty_string`
- **Setup:** `let input = "";`
- **Action:** `parse_naive_datetime(input)`
- **Assertion:** `Err(_)` — must not panic.

### `test_parse_utc_datetime_rfc3339`
- **Setup:** `let input = "2024-06-15T10:30:00Z";`
- **Action:** `parse_utc_datetime(input)`
- **Assertion:** `Ok(dt)` where `dt.year() == 2024`, `dt.month() == 6`, `dt.day() == 15`, `dt.hour() == 10`, `dt.minute() == 30`, `dt.second() == 0`.

### `test_parse_utc_datetime_rfc3339_with_offset`
- **Setup:** `let input = "2024-06-15T10:30:00+00:00";`
- **Action:** `parse_utc_datetime(input)`
- **Assertion:** `Ok(dt)` where `dt.year() == 2024`, `dt.month() == 6`, `dt.day() == 15`, `dt.hour() == 10`.

---

## UNIT TESTS — `format.rs` (8 tests)

### `test_format_iso_date_basic`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();`
- **Action:** `format_iso_date(d)`
- **Assertion:** `== "2024-06-15"`

### `test_format_iso_date_single_digit_month_day`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();`
- **Action:** `format_iso_date(d)`
- **Assertion:** `== "2024-01-05"` (zero-padded)

### `test_format_iso_date_leap_day`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();`
- **Action:** `format_iso_date(d)`
- **Assertion:** `== "2024-02-29"`

### `test_format_rfc3339_ends_with_z_or_utc`
- **Setup:** `let dt = chrono::DateTime::parse_from_rfc3339("2024-06-15T10:30:00Z").unwrap().with_timezone(&Utc);`
- **Action:** `let s = format_rfc3339(dt);`
- **Assertion:** `s.ends_with("Z") || s.ends_with("+00:00")` — must be a valid RFC 3339 string. Also `chrono::DateTime::parse_from_rfc3339(&s).is_ok()` to verify round-trip validity.

### `test_format_rfc3339_now_is_valid`
- **Setup:** `let dt = Utc::now();`
- **Action:** `let s = format_rfc3339(dt);`
- **Assertion:** `chrono::DateTime::parse_from_rfc3339(&s).is_ok()`

### `test_format_custom_strftime_year_month_day`
- **Setup:** `let dt = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap().and_hms_opt(14, 30, 0).unwrap();`
- **Action:** `format_custom(dt, "%Y/%m/%d %H:%M")`
- **Assertion:** `Ok("2024/03/15 14:30".to_string())`

### `test_format_custom_full_datetime`
- **Setup:** `let dt = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap().and_hms_opt(0, 0, 0).unwrap();`
- **Action:** `format_custom(dt, "%A, %B %d, %Y")`
- **Assertion:** `Ok(s)` where `s` contains `"Wednesday"` and `"December"` and `"25"` and `"2024"`.

### `test_format_custom_empty_format_string`
- **Setup:** `let dt = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();`
- **Action:** `format_custom(dt, "")`
- **Assertion:** `Ok("".to_string())` — an empty format should produce an empty string, OR return an `Err(DateTimeError::UnsupportedFormat(_))`. Either behavior is acceptable; it must NOT panic.

---

## UNIT TESTS — `relative.rs` (16 tests)

### `test_relative_to_just_now_seconds_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::seconds(30);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"just now"` OR `"seconds ago"` OR `"30 seconds ago"`. Must contain the word `"second"` or `"just now"`.

### `test_relative_to_one_minute_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::minutes(1);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"1 minute ago"` OR `"a minute ago"`.

### `test_relative_to_45_minutes_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::minutes(45);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"45 minutes ago"`.

### `test_relative_to_yesterday`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::days(1);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** `== "yesterday"` (exact string match)

### `test_relative_to_3_days_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::days(3);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** `== "3 days ago"`

### `test_relative_to_one_week_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::weeks(1);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"7 days ago"` OR `"1 week ago"` OR `"a week ago"`.

### `test_relative_to_30_days_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::days(30);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"month"` or `"30 days"`. (E.g., "about a month ago", "1 month ago", "30 days ago")

### `test_relative_to_over_a_year_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::days(400);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"year"`. E.g., `"over a year ago"`, `"1 year ago"`, `"over 1 year ago"`.

### `test_relative_to_now_yesterday`
- **Setup:** `let dt = Utc::now() - chrono::Duration::days(1);`
- **Action:** `relative_to_now(dt)`
- **Assertion:** `== "yesterday"`

### `test_relative_to_now_in_5_hours`
- **Setup:** `let dt = Utc::now() + chrono::Duration::hours(5);`
- **Action:** `relative_to_now(dt)`
- **Assertion:** `== "in 5 hours"`

### `test_relative_to_tomorrow`
- **Setup:** `let reference = Utc::now(); let dt = reference + chrono::Duration::days(1);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** `== "tomorrow"`

### `test_relative_to_in_3_days`
- **Setup:** `let reference = Utc::now(); let dt = reference + chrono::Duration::days(3);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** `== "in 3 days"`

### `test_relative_to_in_2_hours`
- **Setup:** `let reference = Utc::now(); let dt = reference + chrono::Duration::hours(2);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** `== "in 2 hours"`

### `test_relative_to_over_a_year_future`
- **Setup:** `let reference = Utc::now(); let dt = reference + chrono::Duration::days(400);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"year"`. E.g., `"in over a year"`, `"in 1 year"`.

### `test_relative_to_same_instant`
- **Setup:** `let reference = Utc::now(); let dt = reference;`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"just now"` OR `"now"` OR `"0 seconds"`. Must not panic. Must not return empty string.

### `test_relative_to_5_months_ago`
- **Setup:** `let reference = Utc::now(); let dt = reference - chrono::Duration::days(150);`
- **Action:** `relative_to(dt, reference)`
- **Assertion:** Result contains `"month"`. E.g., `"5 months ago"` or `"about 5 months ago"`.

---

## UNIT TESTS — `business.rs` (16 tests)

### `test_is_business_day_monday`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();` (Monday)
- **Action:** `is_business_day(d)`
- **Assertion:** `true`

### `test_is_business_day_friday`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();` (Friday)
- **Action:** `is_business_day(d)`
- **Assertion:** `true`

### `test_is_business_day_saturday`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 6).unwrap();` (Saturday)
- **Action:** `is_business_day(d)`
- **Assertion:** `false`

### `test_is_business_day_sunday`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 7).unwrap();` (Sunday)
- **Action:** `is_business_day(d)`
- **Assertion:** `false`

### `test_is_business_day_all_days_of_week`
- **Setup:** Create dates for Mon 2024-01-08 through Sun 2024-01-14.
- **Action:** Call `is_business_day` on each.
- **Assertion:** Mon–Fri = `true`, Sat–Sun = `false`. Exactly 5 true, 2 false.

### `test_add_business_days_simple_within_week`
- **Setup:** `let d = NaiveDate::from_ymd_opt(2024, 1, 8).unwrap();` (Monday)
- **Action:** `add_business_days(d, 3)`
- **Assertion:** `NaiveDate::from_ymd_opt(2024, 1, 11).unwrap()` (Thursday)

### `test_add_business_days_skip_weekend`
- **Setup:** `let d = NaiveDate::