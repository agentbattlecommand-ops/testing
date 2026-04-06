//! JSON pretty-printer with optional ANSI syntax highlighting.
//!
//! # Color palette
//! | Token type          | Color   |
//! |---------------------|---------|
//! | Object keys         | Blue    |
//! | String values       | Green   |
//! | Number values       | Yellow  |
//! | `true`/`false`/`null` | Magenta |
//! | Structural chars    | Default |

use anyhow::{Context, Result};
use is_terminal::IsTerminal;
use owo_colors::OwoColorize;
use serde_json::Value;

/// Parses `input` as JSON and returns a pretty-printed string (2-space indent).
///
/// When `use_color` is `true` the output includes ANSI escape sequences that
/// highlight different token types. When `false` the output is plain text.
///
/// # Errors
/// Returns an error if `input` is not valid JSON.
pub fn pretty_print_json(input: &str, use_color: bool) -> Result<String> {
    let value: Value =
        serde_json::from_str(input).context("Invalid JSON: failed to parse input")?;
    let mut output = String::with_capacity(input.len() * 2);
    format_value_inner(&value, use_color, 0, &mut output);
    Ok(output)
}

/// Determines whether color output should be used.
///
/// Returns `false` when:
/// - `no_color_flag` is `true` (explicit `--no-color` / `NO_COLOR` env var), or
/// - stdout is not connected to a terminal (e.g. piped output).
pub fn should_use_color(no_color_flag: bool) -> bool {
    if no_color_flag {
        return false;
    }
    std::io::stdout().is_terminal()
}

/// Recursively formats a [`serde_json::Value`] into `output`.
///
/// `indent_level` tracks the current nesting depth; each level adds 2 spaces.
/// This function is `pub(crate)` so unit tests inside this crate can reach it
/// directly without going through the public `pretty_print_json` entry point.
pub(crate) fn format_value_inner(
    value: &Value,
    use_color: bool,
    indent_level: usize,
    output: &mut String,
) {
    match value {
        Value::Null => {
            let text = "null";
            if use_color {
                output.push_str(&format!("{}", text.magenta()));
            } else {
                output.push_str(text);
            }
        }

        Value::Bool(b) => {
            let text = if *b { "true" } else { "false" };
            if use_color {
                output.push_str(&format!("{}", text.magenta()));
            } else {
                output.push_str(text);
            }
        }

        Value::Number(n) => {
            let text = n.to_string();
            if use_color {
                output.push_str(&format!("{}", text.yellow()));
            } else {
                output.push_str(&text);
            }
        }

        Value::String(s) => {
            // Re-encode as JSON (handles escaping of quotes, newlines, unicode, etc.)
            let encoded = serde_json::to_string(s)
                .unwrap_or_else(|_| format!("\"{}\"", s.escape_default()));
            if use_color {
                output.push_str(&format!("{}", encoded.green()));
            } else {
                output.push_str(&encoded);
            }
        }

        Value::Array(arr) => {
            if arr.is_empty() {
                output.push_str("[]");
                return;
            }

            output.push('[');
            let child_indent = indent_level + 1;
            let indent_str = make_indent(child_indent);

            for (i, item) in arr.iter().enumerate() {
                output.push('\n');
                output.push_str(&indent_str);
                format_value_inner(item, use_color, child_indent, output);
                if i + 1 < arr.len() {
                    output.push(',');
                }
            }

            output.push('\n');
            output.push_str(&make_indent(indent_level));
            output.push(']');
        }

        Value::Object(map) => {
            if map.is_empty() {
                output.push_str("{}");
                return;
            }

            output.push('{');
            let child_indent = indent_level + 1;
            let indent_str = make_indent(child_indent);

            for (i, (key, val)) in map.iter().enumerate() {
                output.push('\n');
                output.push_str(&indent_str);

                // Encode the key as a JSON string (handles special chars)
                let encoded_key = serde_json::to_string(key)
                    .unwrap_or_else(|_| format!("\"{}\"", key.escape_default()));

                if use_color {
                    output.push_str(&format!("{}", encoded_key.blue()));
                } else {
                    output.push_str(&encoded_key);
                }

                output.push_str(": ");
                format_value_inner(val, use_color, child_indent, output);

                if i + 1 < map.len() {
                    output.push(',');
                }
            }

            output.push('\n');
            output.push_str(&make_indent(indent_level));
            output.push('}');
        }
    }
}

/// Returns a string of `level * 2` spaces.
#[inline]
fn make_indent(level: usize) -> String {
    " ".repeat(level * 2)
}

// ─── Unit Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // Helper: strip ANSI escape sequences from a string.
    fn strip_ansi(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                // consume until 'm'
                for ch in chars.by_ref() {
                    if ch == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    // ── Test 1 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_simple_object_no_color() {
        let input = r#"{"foo":42,"bar":"baz"}"#;
        let result = pretty_print_json(input, false).unwrap();
        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
        assert!(!result.contains("\x1b["), "Must contain no ANSI escapes");
        assert!(result.contains("  \""), "Must use 2-space indentation");
    }

    // ── Test 2 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_simple_object_with_color() {
        let input = r#"{"key":"value","num":123,"flag":true,"nothing":null}"#;
        let result = pretty_print_json(input, true).unwrap();
        assert!(result.contains("\x1b["), "Must contain ANSI escape sequences");
        let stripped = strip_ansi(&result);
        let reparsed: serde_json::Value = serde_json::from_str(&stripped).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
    }

    // ── Test 3 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_empty_object() {
        let input = "{}";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "{}");
    }

    // ── Test 4 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_empty_array() {
        let input = "[]";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "[]");
    }

    // ── Test 5 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_null_root() {
        let input = "null";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "null");
    }

    // ── Test 6 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_boolean_true_root() {
        let input = "true";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "true");
    }

    // ── Test 7 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_boolean_false_root() {
        let input = "false";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "false");
    }

    // ── Test 8 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_number_root_integer() {
        let input = "42";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "42");
    }

    // ── Test 9 ────────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_number_root_negative_float() {
        let input = "-3.14";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "-3.14");
    }

    // ── Test 10 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_number_scientific_notation() {
        let input = "1.5e10";
        let result = pretty_print_json(input, false).unwrap();
        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert_eq!(reparsed, serde_json::json!(1.5e10_f64));
    }

    // ── Test 11 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_string_root() {
        let input = r#""hello world""#;
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "\"hello world\"");
    }

    // ── Test 12 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_string_with_escapes() {
        let input = r#"{"msg":"line1\nline2","quote":"she said \"hi\""}"#;
        let result = pretty_print_json(input, false).unwrap();
        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
        // The output must contain JSON-escaped \n and \" (not raw newlines)
        assert!(result.contains(r"\n"), "Must contain JSON-escaped newline");
        assert!(result.contains(r#"\""#), "Must contain JSON-escaped quote");
    }

    // ── Test 13 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_unicode_emoji() {
        let input = r#"{"emoji":"🚀🔥","jp":"日本語"}"#;
        let result = pretty_print_json(input, false).unwrap();
        assert!(result.contains("🚀🔥"), "Must contain emoji unescaped");
        assert!(result.contains("日本語"), "Must contain Japanese unescaped");
        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
    }

    // ── Test 14 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_nested_structure() {
        let input = r#"{"a":{"b":{"c":[1,2,{"d":true}]}}}"#;
        let result = pretty_print_json(input, false).unwrap();

        // Check indentation of each key/value
        let lines: Vec<&str> = result.lines().collect();

        let line_with = |key: &str| {
            lines
                .iter()
                .find(|l| l.contains(key))
                .copied()
                .unwrap_or("")
        };

        let leading_spaces = |s: &str| s.len() - s.trim_start_matches(' ').len();

        assert_eq!(leading_spaces(line_with("\"a\"")), 2);
        assert_eq!(leading_spaces(line_with("\"b\"")), 4);
        assert_eq!(leading_spaces(line_with("\"c\"")), 6);
        // array elements 1 and 2 are at 8 spaces
        let ones: Vec<&&str> = lines
            .iter()
            .filter(|l| l.trim() == "1," || l.trim() == "1")
            .collect();
        assert!(!ones.is_empty());
        assert_eq!(leading_spaces(ones[0]), 8);
        assert_eq!(leading_spaces(line_with("\"d\"")), 10);

        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
    }

    // ── Test 15 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_large_integer() {
        let input = "9007199254740993";
        let result = pretty_print_json(input, false).unwrap();
        assert_eq!(result, "9007199254740993");
    }

    // ── Test 16 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_pretty_print_array_of_mixed_types() {
        let input = r#"[1,"two",true,null,3.14,[]]"#;
        let result = pretty_print_json(input, false).unwrap();
        assert!(!result.contains("\x1b["), "Must contain no ANSI escapes");
        // Each element on its own line
        for elem in &["1", "\"two\"", "true", "null", "3.14", "[]"] {
            assert!(
                result.lines().any(|l| l.trim() == *elem || l.trim() == format!("{},", elem)),
                "Expected element {} on its own line",
                elem
            );
        }
        let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        let original: serde_json::Value = serde_json::from_str(input).unwrap();
        assert_eq!(reparsed, original);
    }

    // ── Test 17 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_color_keys_are_blue() {
        let input = r#"{"mykey":"val"}"#;
        let result = pretty_print_json(input, true).unwrap();
        // owo-colors blue is \x1b[34m
        // We verify the key "mykey" is wrapped in some ANSI blue code
        assert!(
            result.contains("\x1b[34m") || result.contains("\x1b[38;5;4m"),
            "Key must be colored blue. Output: {:?}",
            result
        );
        // The blue code must appear in proximity to "mykey"
        assert!(
            result.contains("mykey"),
            "Key text must be present"
        );
    }

    // ── Test 18 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_color_strings_are_green() {
        let input = r#"{"k":"myvalue"}"#;
        let result = pretty_print_json(input, true).unwrap();
        assert!(
            result.contains("\x1b[32m") || result.contains("\x1b[38;5;2m"),
            "String values must be colored green. Output: {:?}",
            result
        );
        assert!(result.contains("myvalue"));
    }

    // ── Test 19 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_color_numbers_are_yellow() {
        let input = r#"{"k":999}"#;
        let result = pretty_print_json(input, true).unwrap();
        assert!(
            result.contains("\x1b[33m") || result.contains("\x1b[38;5;3m"),
            "Numbers must be colored yellow. Output: {:?}",
            result
        );
        assert!(result.contains("999"));
    }

    // ── Test 20 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_color_bool_null_are_magenta() {
        let input = r#"[true,false,null]"#;
        let result = pretty_print_json(input, true).unwrap();
        assert!(
            result.contains("\x1b[35m") || result.contains("\x1b[38;5;5m"),
            "Booleans and null must be colored magenta. Output: {:?}",
            result
        );
        assert!(result.contains("true"));
        assert!(result.contains("false"));
        assert!(result.contains("null"));
    }

    // ── Test 21 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_color_braces_brackets_default() {
        let input = r#"{"a":[1]}"#;
        let result = pretty_print_json(input, true).unwrap();
        // The very first character of the output must be '{' (no preceding ANSI code)
        assert!(
            result.starts_with('{'),
            "Opening brace must be the very first character. Output: {:?}",
            result
        );
    }

    // ── Tests 22–28 live in tests/integration_test.rs (args parsing) ──────────

    // ── Test 29 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_should_use_color_no_color_flag_true() {
        assert!(!should_use_color(true));
    }

    // ── Test 30 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_should_use_color_no_color_flag_false_non_terminal() {
        // In test harness stdout is not a terminal
        assert!(!should_use_color(false));
    }

    // ── Test 31 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_truncated_object() {
        let input = "{";
        let result = pretty_print_json(input, false);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Invalid JSON") || msg.contains("EOF") || msg.contains("expected"),
            "Error must be human-readable: {}",
            msg
        );
    }

    // ── Test 32 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_trailing_comma() {
        let input = r#"{"a": 1,}"#;
        let result = pretty_print_json(input, false);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(!msg.is_empty(), "Error message must not be empty");
    }

    // ── Test 33 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_random_text() {
        let input = "not json at all";
        let result = pretty_print_json(input, false);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(!msg.is_empty(), "Error message must not be empty");
    }

    // ── Test 34 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_empty_string() {
        let input = "";
        let result = pretty_print_json(input, false);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(!msg.is_empty(), "Error message must not be empty");
    }

    // ── Test 35 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_only_whitespace() {
        let input = "   \n\t  ";
        let result = pretty_print_json(input, false);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(!msg.is_empty(), "Error message must not be empty");
    }

    // ── Test 36 ───────────────────────────────────────────────────────────────
    #[test]
    fn test_invalid_json_duplicate_keys_still_parses() {
        let input = r#"{"a":1,"a":2}"#;
        let result = pretty_print_json(input, false);
        assert!(result.is_ok(), "serde_json accepts duplicate keys");
        let output = result.unwrap();
        let reparsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(reparsed["a"], serde_json::json!(2));
    }
}