

# TDD Test Plan — `tempconv`

This document is the binding contract. Every test specified below must pass before the implementation is considered complete.

---

## Unit Tests — `src/converter.rs`

All unit tests live inside `src/converter.rs` in a `#[cfg(test)] mod tests { ... }` block.

---

### 1. `test_parse_unit_celsius_uppercase`
- **Setup:** Input string `"C"`
- **Action:** `parse_unit("C")`
- **Assertion:** Returns `Ok(Unit::Celsius)`

### 2. `test_parse_unit_fahrenheit_lowercase`
- **Setup:** Input string `"f"`
- **Action:** `parse_unit("f")`
- **Assertion:** Returns `Ok(Unit::Fahrenheit)`

### 3. `test_parse_unit_kelvin_mixed_case`
- **Setup:** Input string `"k"` (also test `"K"`)
- **Action:** `parse_unit("k")`
- **Assertion:** Returns `Ok(Unit::Kelvin)`

### 4. `test_parse_unit_invalid_returns_error`
- **Setup:** Input string `"X"`
- **Action:** `parse_unit("X")`
- **Assertion:** Returns `Err(Error::InvalidUnit(s))` where `s == "X"`. The `Display` output of the error must contain `"Invalid unit: 'X'"`.

### 5. `test_parse_unit_empty_string_returns_error`
- **Setup:** Input string `""`
- **Action:** `parse_unit("")`
- **Assertion:** Returns `Err(Error::InvalidUnit(s))` where `s == ""`.

### 6. `test_parse_unit_multichar_invalid`
- **Setup:** Input string `"Celsius"` (full word, not accepted)
- **Action:** `parse_unit("Celsius")`
- **Assertion:** Returns `Err(Error::InvalidUnit(s))` where `s == "Celsius"`.

### 7. `test_convert_celsius_to_fahrenheit_boiling_point`
- **Setup:** `value = 100.0`, `from = Unit::Celsius`, `to = Unit::Fahrenheit`
- **Action:** `convert_temperature(100.0, Unit::Celsius, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `212.0`

### 8. `test_convert_celsius_to_fahrenheit_freezing_point`
- **Setup:** `value = 0.0`
- **Action:** `convert_temperature(0.0, Unit::Celsius, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `32.0`

### 9. `test_convert_celsius_to_fahrenheit_body_temp`
- **Setup:** `value = 37.0`
- **Action:** `convert_temperature(37.0, Unit::Celsius, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `98.6` (formula: 37 * 9/5 + 32 = 98.6)

### 10. `test_convert_fahrenheit_to_celsius_boiling`
- **Setup:** `value = 212.0`
- **Action:** `convert_temperature(212.0, Unit::Fahrenheit, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `100.0`

### 11. `test_convert_fahrenheit_to_celsius_freezing`
- **Setup:** `value = 32.0`
- **Action:** `convert_temperature(32.0, Unit::Fahrenheit, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `0.0`

### 12. `test_convert_celsius_to_kelvin_boiling`
- **Setup:** `value = 100.0`
- **Action:** `convert_temperature(100.0, Unit::Celsius, Unit::Kelvin)`
- **Assertion:** Result is within `±0.01` of `373.15`

### 13. `test_convert_kelvin_to_celsius_water_freezing`
- **Setup:** `value = 273.15`
- **Action:** `convert_temperature(273.15, Unit::Kelvin, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `0.0`

### 14. `test_convert_fahrenheit_to_kelvin`
- **Setup:** `value = 32.0`
- **Action:** `convert_temperature(32.0, Unit::Fahrenheit, Unit::Kelvin)`
- **Assertion:** Result is within `±0.01` of `273.15`

### 15. `test_convert_kelvin_to_fahrenheit_absolute_zero`
- **Setup:** `value = 0.0`
- **Action:** `convert_temperature(0.0, Unit::Kelvin, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `-459.67`

### 16. `test_convert_same_unit_celsius`
- **Setup:** `value = 100.0`
- **Action:** `convert_temperature(100.0, Unit::Celsius, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `100.0`

### 17. `test_convert_same_unit_fahrenheit`
- **Setup:** `value = -40.0`
- **Action:** `convert_temperature(-40.0, Unit::Fahrenheit, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `-40.0`

### 18. `test_convert_same_unit_kelvin`
- **Setup:** `value = 300.0`
- **Action:** `convert_temperature(300.0, Unit::Kelvin, Unit::Kelvin)`
- **Assertion:** Result is within `±0.01` of `300.0`

### 19. `test_convert_negative_forty_cf_invariant`
- **Setup:** `value = -40.0`
- **Action:** `convert_temperature(-40.0, Unit::Celsius, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `-40.0` (the famous invariant point)

### 20. `test_convert_negative_forty_fc_invariant`
- **Setup:** `value = -40.0`
- **Action:** `convert_temperature(-40.0, Unit::Fahrenheit, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `-40.0`

### 21. `test_convert_absolute_zero_kelvin_to_celsius`
- **Setup:** `value = 0.0`
- **Action:** `convert_temperature(0.0, Unit::Kelvin, Unit::Celsius)`
- **Assertion:** Result is within `±0.01` of `-273.15`

### 22. `test_convert_extremely_large_value_no_panic`
- **Setup:** `value = 1e10`
- **Action:** `convert_temperature(1e10, Unit::Kelvin, Unit::Fahrenheit)`
- **Assertion:** Function returns a finite `f64` (i.e., `result.is_finite() == true`). No panic occurs.

### 23. `test_convert_25_celsius_to_fahrenheit`
- **Setup:** `value = 25.0`
- **Action:** `convert_temperature(25.0, Unit::Celsius, Unit::Fahrenheit)`
- **Assertion:** Result is within `±0.01` of `77.0`

---

## Unit Tests — `format_output`

These also live in the `#[cfg(test)] mod tests` block inside `src/converter.rs`.

### 24. `test_format_output_celsius`
- **Setup:** `value = 0.0`, `unit = Unit::Celsius`
- **Action:** `format_output(0.0, Unit::Celsius)`
- **Assertion:** The **uncolored content** of the returned `ColoredString` equals exactly `"0.00 °C"`. (Use `.to_string()` or compare against the plain text. The colored crate's `ColoredString` implements `Deref<Target=str>` or can be checked via `contains`.)

### 25. `test_format_output_fahrenheit`
- **Setup:** `value = 77.0`, `unit = Unit::Fahrenheit`
- **Action:** `format_output(77.0, Unit::Fahrenheit)`
- **Assertion:** Plain text content equals `"77.00 °F"`

### 26. `test_format_output_kelvin`
- **Setup:** `value = 373.15`, `unit = Unit::Kelvin`
- **Action:** `format_output(373.15, Unit::Kelvin)`
- **Assertion:** Plain text content equals `"373.15 K"`

### 27. `test_format_output_negative_value`
- **Setup:** `value = -273.15`, `unit = Unit::Celsius`
- **Action:** `format_output(-273.15, Unit::Celsius)`
- **Assertion:** Plain text content equals `"-273.15 °C"`

### 28. `test_format_output_two_decimal_places_rounding`
- **Setup:** `value = 98.5999999`, `unit = Unit::Fahrenheit`
- **Action:** `format_output(98.5999999, Unit::Fahrenheit)`
- **Assertion:** Plain text content equals `"98.60 °F"` (rounds to 2 decimal places)

---

## Unit Tests — `src/cli.rs`

These tests live inside `src/cli.rs` in a `#[cfg(test)] mod tests` block.

> **Note:** Since `parse()` reads from `std::env::args`, CLI parsing must either (a) use an internal function that accepts an iterator/slice of strings that is testable, or (b) be tested exclusively through integration tests. The architect's signature says `pub fn parse() -> Result<Cli, Error>`. For testability, the Coder **MUST** also provide an internal or public helper:
> ```rust
> pub fn parse_from<I, T>(args: I) -> Result<Cli, Error>
> where I: IntoIterator<Item = T>, T: Into<std::ffi::OsString> + Clone;
> ```
> All CLI unit tests call `parse_from` with a synthetic argument vector.

### 29. `test_cli_parse_valid_positional_args`
- **Setup:** Args: `["tempconv", "25.0", "C", "F"]`
- **Action:** `parse_from(["tempconv", "25.0", "C", "F"])`
- **Assertion:** Returns `Ok(Cli { value: 25.0, from: Unit::Celsius, to: Unit::Fahrenheit })`

### 30. `test_cli_parse_lowercase_units`
- **Setup:** Args: `["tempconv", "100", "c", "k"]`
- **Action:** `parse_from(["tempconv", "100", "c", "k"])`
- **Assertion:** Returns `Ok(Cli { value: 100.0, from: Unit::Celsius, to: Unit::Kelvin })`

### 31. `test_cli_parse_negative_value`
- **Setup:** Args: `["tempconv", "-40", "C", "F"]`
- **Action:** `parse_from(["tempconv", "-40", "C", "F"])`
- **Assertion:** Returns `Ok(Cli { value: -40.0, from: Unit::Celsius, to: Unit::Fahrenheit })`

### 32. `test_cli_parse_zero_kelvin`
- **Setup:** Args: `["tempconv", "0", "K", "C"]`
- **Action:** `parse_from(["tempconv", "0", "K", "C"])`
- **Assertion:** Returns `Ok(Cli { value: 0.0, from: Unit::Kelvin, to: Unit::Celsius })`

---

## Error Handling Tests (at least 5)

These ensure every `Error` variant is triggered and messages are user-friendly.

### 33. `test_error_invalid_unit_variant_message`
- **Setup:** Construct `Error::InvalidUnit("Z".to_string())`
- **Action:** Call `.to_string()` on the error
- **Assertion:** Result equals `"Invalid unit: 'Z'. Use C, F, or K (case insensitive)"`

### 34. `test_error_invalid_value_variant_message`
- **Setup:** Construct `Error::InvalidValue("abc".to_string())`
- **Action:** Call `.to_string()` on the error
- **Assertion:** Result equals `"Invalid numeric value: 'abc'"`

### 35. `test_error_invalid_unit_via_parse_unit`
- **Setup:** Input `"Q"`
- **Action:** `parse_unit("Q")`
- **Assertion:** Returns `Err(e)` where `matches!(e, Error::InvalidUnit(s) if s == "Q")`

### 36. `test_error_invalid_value_via_cli_parse`
- **Setup:** Args: `["tempconv", "abc", "C", "F"]`
- **Action:** `parse_from(["tempconv", "abc", "C", "F"])`
- **Assertion:** Returns `Err(e)` where `matches!(e, Error::InvalidValue(s) if s == "abc")` **OR** a `Clap` error variant. (Depends on whether clap or custom code parses the value. The key requirement: the call returns `Err`, and the error message contains `"abc"`.)

### 37. `test_error_clap_missing_arguments`
- **Setup:** Args: `["tempconv"]` (no positional args)
- **Action:** `parse_from(["tempconv"])`
- **Assertion:** Returns `Err(e)` where `matches!(e, Error::Clap(_))`. The error implements `Display` and the message is non-empty.

### 38. `test_error_invalid_unit_via_cli_parse`
- **Setup:** Args: `["tempconv", "25", "X", "C"]`
- **Action:** `parse_from(["tempconv", "25", "X", "C"])`
- **Assertion:** Returns `Err(e)` where the error message contains `"X"` (could be `InvalidUnit` or `Clap` depending on implementation — either is acceptable as long as the message is clear).

---

## Unit Tests — `Unit` enum properties

### 39. `test_unit_debug_impl`
- **Setup:** `let u = Unit::Celsius;`
- **Action:** `format!("{:?}", u)`
- **Assertion:** Result is `"Celsius"`

### 40. `test_unit_eq_same`
- **Setup:** Two instances of `Unit::Kelvin`
- **Action:** `Unit::Kelvin == Unit::Kelvin`
- **Assertion:** `true`

### 41. `test_unit_eq_different`
- **Setup:** `Unit::Celsius` and `Unit::Fahrenheit`
- **Action:** `Unit::Celsius == Unit::Fahrenheit`
- **Assertion:** `false`

### 42. `test_unit_copy_semantics`
- **Setup:** `let a = Unit::Kelvin; let b = a;`
- **Action:** Use both `a` and `b` after assignment
- **Assertion:** Compiles and both equal `Unit::Kelvin`. (This is a compile-time test — if it compiles, Copy works.)

### 43. `test_unit_fromstr_trait`
- **Setup:** None
- **Action:** `"C".parse::<Unit>()`
- **Assertion:** Returns `Ok(Unit::Celsius)`. This confirms the `FromStr` impl exists and works.

### 44. `test_unit_fromstr_invalid`
- **Setup:** None
- **Action:** `"invalid".parse::<Unit>()`
- **Assertion:** Returns `Err(_)` — the error type from `FromStr` is returned.

---

## Roundtrip / Property-style Tests

### 45. `test_roundtrip_celsius_fahrenheit_celsius`
- **Setup:** `original = 37.0`
- **Action:**
  ```rust
  let f = convert_temperature(37.0, Unit::Celsius, Unit::Fahrenheit);
  let