//! Temperature conversion logic and output formatting.

use crate::error::Error;
use colored::{ColoredString, Colorize};
use std::str::FromStr;

/// Represents a temperature unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Degrees Celsius (°C)
    Celsius,
    /// Degrees Fahrenheit (°F)
    Fahrenheit,
    /// Kelvin (K)
    Kelvin,
}

impl FromStr for Unit {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_unit(s)
    }
}

/// Parse a unit string (`"C"`, `"F"`, `"K"`, case-insensitive) into a [`Unit`].
///
/// # Errors
/// Returns [`Error::InvalidUnit`] if the string is not a recognised unit.
pub fn parse_unit(s: &str) -> Result<Unit, Error> {
    match s.trim().to_ascii_uppercase().as_str() {
        "C" => Ok(Unit::Celsius),
        "F" => Ok(Unit::Fahrenheit),
        "K" => Ok(Unit::Kelvin),
        _ => Err(Error::InvalidUnit(s.to_string())),
    }
}

/// Convert `value` from `from` unit to `to` unit.
///
/// All six conversion directions are supported. Same-unit conversion returns
/// the value unchanged. The function never panics; for very large `f64` values
/// the result may be `f64::INFINITY` but will always be a valid `f64`.
pub fn convert_temperature(value: f64, from: Unit, to: Unit) -> f64 {
    if from == to {
        return value;
    }

    // First convert to Celsius as the common intermediate.
    let celsius = match from {
        Unit::Celsius => value,
        Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        Unit::Kelvin => value - 273.15,
    };

    // Then convert from Celsius to the target unit.
    match to {
        Unit::Celsius => celsius,
        Unit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        Unit::Kelvin => celsius + 273.15,
    }
}

/// Format a temperature value and unit into a colored [`ColoredString`].
///
/// - Celsius → cyan
/// - Fahrenheit → red
/// - Kelvin → green
///
/// The number is always formatted to exactly 2 decimal places.
pub fn format_output(value: f64, unit: Unit) -> ColoredString {
    let text = match unit {
        Unit::Celsius => format!("{:.2} °C", value),
        Unit::Fahrenheit => format!("{:.2} °F", value),
        Unit::Kelvin => format!("{:.2} K", value),
    };

    match unit {
        Unit::Celsius => text.cyan(),
        Unit::Fahrenheit => text.red(),
        Unit::Kelvin => text.green(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── parse_unit ────────────────────────────────────────────────────────────

    #[test]
    fn test_parse_unit_celsius_uppercase() {
        assert_eq!(parse_unit("C").unwrap(), Unit::Celsius);
    }

    #[test]
    fn test_parse_unit_fahrenheit_lowercase() {
        assert_eq!(parse_unit("f").unwrap(), Unit::Fahrenheit);
    }

    #[test]
    fn test_parse_unit_kelvin_mixed_case() {
        assert_eq!(parse_unit("k").unwrap(), Unit::Kelvin);
        assert_eq!(parse_unit("K").unwrap(), Unit::Kelvin);
    }

    #[test]
    fn test_parse_unit_invalid_returns_error() {
        let err = parse_unit("X").unwrap_err();
        assert!(matches!(err, Error::InvalidUnit(ref s) if s == "X"));
        assert!(err.to_string().contains("Invalid unit: 'X'"));
    }

    #[test]
    fn test_parse_unit_empty_string_returns_error() {
        let err = parse_unit("").unwrap_err();
        assert!(matches!(err, Error::InvalidUnit(ref s) if s == ""));
    }

    #[test]
    fn test_parse_unit_multichar_invalid() {
        let err = parse_unit("Celsius").unwrap_err();
        assert!(matches!(err, Error::InvalidUnit(ref s) if s == "Celsius"));
    }

    // ── convert_temperature ───────────────────────────────────────────────────

    #[test]
    fn test_convert_celsius_to_fahrenheit_boiling_point() {
        let result = convert_temperature(100.0, Unit::Celsius, Unit::Fahrenheit);
        assert!((result - 212.0).abs() < 0.01, "Expected ~212.0, got {}", result);
    }

    #[test]
    fn test_convert_celsius_to_fahrenheit_freezing_point() {
        let result = convert_temperature(0.0, Unit::Celsius, Unit::Fahrenheit);
        assert!((result - 32.0).abs() < 0.01, "Expected ~32.0, got {}", result);
    }

    #[test]
    fn test_convert_celsius_to_fahrenheit_body_temp() {
        let result = convert_temperature(37.0, Unit::Celsius, Unit::Fahrenheit);
        assert!((result - 98.6).abs() < 0.01, "Expected ~98.6, got {}", result);
    }

    #[test]
    fn test_convert_fahrenheit_to_celsius_boiling() {
        let result = convert_temperature(212.0, Unit::Fahrenheit, Unit::Celsius);
        assert!((result - 100.0).abs() < 0.01, "Expected ~100.0, got {}", result);
    }

    #[test]
    fn test_convert_fahrenheit_to_celsius_freezing() {
        let result = convert_temperature(32.0, Unit::Fahrenheit, Unit::Celsius);
        assert!((result - 0.0).abs() < 0.01, "Expected ~0.0, got {}", result);
    }

    #[test]
    fn test_convert_celsius_to_kelvin_boiling() {
        let result = convert_temperature(100.0, Unit::Celsius, Unit::Kelvin);
        assert!((result - 373.15).abs() < 0.01, "Expected ~373.15, got {}", result);
    }

    #[test]
    fn test_convert_kelvin_to_celsius_water_freezing() {
        let result = convert_temperature(273.15, Unit::Kelvin, Unit::Celsius);
        assert!((result - 0.0).abs() < 0.01, "Expected ~0.0, got {}", result);
    }

    #[test]
    fn test_convert_fahrenheit_to_kelvin() {
        let result = convert_temperature(32.0, Unit::Fahrenheit, Unit::Kelvin);
        assert!((result - 273.15).abs() < 0.01, "Expected ~273.15, got {}", result);
    }

    #[test]
    fn test_convert_kelvin_to_fahrenheit_absolute_zero() {
        let result = convert_temperature(0.0, Unit::Kelvin, Unit::Fahrenheit);
        assert!((result - (-459.67)).abs() < 0.01, "Expected ~-459.67, got {}", result);
    }

    #[test]
    fn test_convert_same_unit_celsius() {
        let result = convert_temperature(100.0, Unit::Celsius, Unit::Celsius);
        assert!((result - 100.0).abs() < 0.01, "Expected ~100.0, got {}", result);
    }

    #[test]
    fn test_convert_same_unit_fahrenheit() {
        let result = convert_temperature(-40.0, Unit::Fahrenheit, Unit::Fahrenheit);
        assert!((result - (-40.0)).abs() < 0.01, "Expected ~-40.0, got {}", result);
    }

    #[test]
    fn test_convert_same_unit_kelvin() {
        let result = convert_temperature(300.0, Unit::Kelvin, Unit::Kelvin);
        assert!((result - 300.0).abs() < 0.01, "Expected ~300.0, got {}", result);
    }

    #[test]
    fn test_convert_negative_forty_cf_invariant() {
        let result = convert_temperature(-40.0, Unit::Celsius, Unit::Fahrenheit);
        assert!((result - (-40.0)).abs() < 0.01, "Expected ~-40.0, got {}", result);
    }

    #[test]
    fn test_convert_negative_forty_fc_invariant() {
        let result = convert_temperature(-40.0, Unit::Fahrenheit, Unit::Celsius);
        assert!((result - (-40.0)).abs() < 0.01, "Expected ~-40.0, got {}", result);
    }

    #[test]
    fn test_convert_absolute_zero_kelvin_to_celsius() {
        let result = convert_temperature(0.0, Unit::Kelvin, Unit::Celsius);
        assert!((result - (-273.15)).abs() < 0.01, "Expected ~-273.15, got {}", result);
    }

    #[test]
    fn test_convert_extremely_large_value_no_panic() {
        let result = convert_temperature(1e10, Unit::Kelvin, Unit::Fahrenheit);
        assert!(result.is_finite(), "Expected finite f64, got {}", result);
    }

    #[test]
    fn test_convert_25_celsius_to_fahrenheit() {
        let result = convert_temperature(25.0, Unit::Celsius, Unit::Fahrenheit);
        assert!((result - 77.0).abs() < 0.01, "Expected ~77.0, got {}", result);
    }

    // ── format_output ─────────────────────────────────────────────────────────

    #[test]
    fn test_format_output_celsius() {
        let s = format_output(0.0, Unit::Celsius);
        // ColoredString derefs to &str; compare the plain text
        assert_eq!(&*s, "0.00 °C");
    }

    #[test]
    fn test_format_output_fahrenheit() {
        let s = format_output(77.0, Unit::Fahrenheit);
        assert_eq!(&*s, "77.00 °F");
    }

    #[test]
    fn test_format_output_kelvin() {
        let s = format_output(373.15, Unit::Kelvin);
        assert_eq!(&*s, "373.15 K");
    }

    #[test]
    fn test_format_output_negative_value() {
        let s = format_output(-273.15, Unit::Celsius);
        assert_eq!(&*s, "-273.15 °C");
    }

    #[test]
    fn test_format_output_two_decimal_places_rounding() {
        let s = format_output(98.5999999, Unit::Fahrenheit);
        assert_eq!(&*s, "98.60 °F");
    }

    // ── Unit enum properties ──────────────────────────────────────────────────

    #[test]
    fn test_unit_debug_impl() {
        assert_eq!(format!("{:?}", Unit::Celsius), "Celsius");
    }

    #[test]
    fn test_unit_eq_same() {
        assert_eq!(Unit::Kelvin, Unit::Kelvin);
    }

    #[test]
    fn test_unit_eq_different() {
        assert_ne!(Unit::Celsius, Unit::Fahrenheit);
    }

    #[test]
    fn test_unit_copy_semantics() {
        let a = Unit::Kelvin;
        let b = a; // copy
        assert_eq!(a, Unit::Kelvin);
        assert_eq!(b, Unit::Kelvin);
    }

    #[test]
    fn test_unit_fromstr_trait() {
        let u: Result<Unit, _> = "C".parse();
        assert_eq!(u.unwrap(), Unit::Celsius);
    }

    #[test]
    fn test_unit_fromstr_invalid() {
        let u: Result<Unit, _> = "invalid".parse::<Unit>();
        assert!(u.is_err());
    }

    // ── Roundtrip / property-style tests ─────────────────────────────────────

    #[test]
    fn test_roundtrip_celsius_fahrenheit_celsius() {
        let original = 37.0_f64;
        let f = convert_temperature(original, Unit::Celsius, Unit::Fahrenheit);
        let back = convert_temperature(f, Unit::Fahrenheit, Unit::Celsius);
        assert!((back - original).abs() < 0.01, "Roundtrip failed: {}", back);
    }

    #[test]
    fn test_roundtrip_celsius_kelvin_celsius() {
        let original = 100.0_f64;
        let k = convert_temperature(original, Unit::Celsius, Unit::Kelvin);
        let back = convert_temperature(k, Unit::Kelvin, Unit::Celsius);
        assert!((back - original).abs() < 0.01, "Roundtrip failed: {}", back);
    }

    #[test]
    fn test_roundtrip_fahrenheit_kelvin_fahrenheit() {
        let original = 98.6_f64;
        let k = convert_temperature(original, Unit::Fahrenheit, Unit::Kelvin);
        let back = convert_temperature(k, Unit::Kelvin, Unit::Fahrenheit);
        assert!((back - original).abs() < 0.01, "Roundtrip failed: {}", back);
    }
}