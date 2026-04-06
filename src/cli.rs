//! CLI argument parsing for `tempconv`.
//!
//! The main entry point is [`parse`], which reads from `std::env::args`.
//! For testing, use [`parse_from`] with a synthetic argument vector.

use crate::converter::{parse_unit, Unit};
use crate::error::Error;
use clap::{Arg, Command};

/// Parsed and validated CLI arguments.
#[derive(Debug, PartialEq)]
pub struct Cli {
    /// The numeric temperature value to convert.
    pub value: f64,
    /// The source temperature unit.
    pub from: Unit,
    /// The target temperature unit.
    pub to: Unit,
}

/// Build the Clap [`Command`] definition.
fn build_command() -> Command {
    Command::new("tempconv")
        .about("Convert temperatures between Celsius (C), Fahrenheit (F), and Kelvin (K)")
        .arg_required_else_help(true)
        .arg(
            Arg::new("value")
                .help("The numeric temperature value to convert (e.g. 25.0, -40, 0)")
                .required(true)
                .index(1),
        )
        .arg(
            Arg::new("from")
                .help("Source unit: C (Celsius), F (Fahrenheit), K (Kelvin) — case insensitive")
                .required(true)
                .index(2),
        )
        .arg(
            Arg::new("to")
                .help("Target unit: C (Celsius), F (Fahrenheit), K (Kelvin) — case insensitive")
                .required(true)
                .index(3),
        )
}

/// Parse CLI arguments from an arbitrary iterator (useful for testing).
///
/// # Errors
/// - [`Error::Clap`] if required arguments are missing or clap encounters a structural error.
/// - [`Error::InvalidValue`] if the value argument cannot be parsed as `f64`.
/// - [`Error::InvalidUnit`] if the from/to argument is not a valid unit.
pub fn parse_from<I, T>(args: I) -> Result<Cli, Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let matches = build_command().try_get_matches_from(args)?;

    let raw_value = matches
        .get_one::<String>("value")
        .expect("value is required by clap");

    let value = raw_value
        .parse::<f64>()
        .map_err(|_| Error::InvalidValue(raw_value.to_string()))?;

    let raw_from = matches
        .get_one::<String>("from")
        .expect("from is required by clap");

    let from = parse_unit(raw_from)?;

    let raw_to = matches
        .get_one::<String>("to")
        .expect("to is required by clap");

    let to = parse_unit(raw_to)?;

    Ok(Cli { value, from, to })
}

/// Parse CLI arguments from the real process arguments (`std::env::args`).
///
/// # Errors
/// See [`parse_from`].
pub fn parse() -> Result<Cli, Error> {
    parse_from(std::env::args_os())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converter::Unit;

    // ── valid inputs ──────────────────────────────────────────────────────────

    #[test]
    fn test_cli_parse_valid_positional_args() {
        let cli = parse_from(["tempconv", "25.0", "C", "F"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                value: 25.0,
                from: Unit::Celsius,
                to: Unit::Fahrenheit,
            }
        );
    }

    #[test]
    fn test_cli_parse_lowercase_units() {
        let cli = parse_from(["tempconv", "100", "c", "k"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                value: 100.0,
                from: Unit::Celsius,
                to: Unit::Kelvin,
            }
        );
    }

    #[test]
    fn test_cli_parse_negative_value() {
        let cli = parse_from(["tempconv", "-40", "C", "F"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                value: -40.0,
                from: Unit::Celsius,
                to: Unit::Fahrenheit,
            }
        );
    }

    #[test]
    fn test_cli_parse_zero_kelvin() {
        let cli = parse_from(["tempconv", "0", "K", "C"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                value: 0.0,
                from: Unit::Kelvin,
                to: Unit::Celsius,
            }
        );
    }

    // ── error handling ────────────────────────────────────────────────────────

    #[test]
    fn test_error_invalid_unit_variant_message() {
        let err = Error::InvalidUnit("Z".to_string());
        assert_eq!(
            err.to_string(),
            "Invalid unit: 'Z'. Use C, F, or K (case insensitive)"
        );
    }

    #[test]
    fn test_error_invalid_value_variant_message() {
        let err = Error::InvalidValue("abc".to_string());
        assert_eq!(err.to_string(), "Invalid numeric value: 'abc'");
    }

    #[test]
    fn test_error_invalid_unit_via_parse_unit() {
        let result = parse_unit("Q");
        assert!(
            matches!(result, Err(Error::InvalidUnit(ref s)) if s == "Q"),
            "Expected InvalidUnit(\"Q\"), got {:?}",
            result
        );
    }

    #[test]
    fn test_error_invalid_value_via_cli_parse() {
        let result = parse_from(["tempconv", "abc", "C", "F"]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("abc"),
            "Expected error message to contain 'abc', got: {}",
            msg
        );
    }

    #[test]
    fn test_error_clap_missing_arguments() {
        let result = parse_from(["tempconv"]);
        assert!(
            result.is_err(),
            "Expected Err for missing arguments, got Ok"
        );
        // When arg_required_else_help is set, clap may display help and exit,
        // but in try_get_matches_from it returns an Error.
        // Accept either Clap variant or any error — the key is Err is returned.
        let err = result.unwrap_err();
        assert!(!err.to_string().is_empty(), "Error message should be non-empty");
    }

    #[test]
    fn test_error_invalid_unit_via_cli_parse() {
        let result = parse_from(["tempconv", "25", "X", "C"]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("X"),
            "Expected error message to contain 'X', got: {}",
            msg
        );
    }
}