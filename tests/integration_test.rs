//! Integration tests for the `jp` binary.
//!
//! These tests invoke the compiled binary via `std::process::Command`.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Returns the path to the compiled `jp` binary.
fn jp_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_jp"))
}

/// Strips ANSI escape sequences from a string.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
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

// ── Test 22 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_no_arguments() {
    use clap::Parser;
    use jp::CliArgs;
    let result = CliArgs::try_parse_from(["jp"]);
    assert!(result.is_ok(), "Parsing no arguments should succeed");
    let args = result.unwrap();
    assert!(args.input.is_none());
    assert!(!args.no_color);
}

// ── Test 23 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_file_argument() {
    use clap::Parser;
    use jp::CliArgs;
    use std::path::PathBuf;
    let result = CliArgs::try_parse_from(["jp", "data.json"]);
    assert!(result.is_ok());
    let args = result.unwrap();
    assert_eq!(args.input, Some(PathBuf::from("data.json")));
    assert!(!args.no_color);
}

// ── Test 24 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_no_color_flag() {
    use clap::Parser;
    use jp::CliArgs;
    let result = CliArgs::try_parse_from(["jp", "--no-color"]);
    assert!(result.is_ok());
    let args = result.unwrap();
    assert!(args.input.is_none());
    assert!(args.no_color);
}

// ── Test 25 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_no_color_with_file() {
    use clap::Parser;
    use jp::CliArgs;
    use std::path::PathBuf;
    let result = CliArgs::try_parse_from(["jp", "--no-color", "input.json"]);
    assert!(result.is_ok());
    let args = result.unwrap();
    assert_eq!(args.input, Some(PathBuf::from("input.json")));
    assert!(args.no_color);
}

// ── Test 26 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_file_before_flag() {
    use clap::Parser;
    use jp::CliArgs;
    use std::path::PathBuf;
    let result = CliArgs::try_parse_from(["jp", "input.json", "--no-color"]);
    assert!(result.is_ok());
    let args = result.unwrap();
    assert_eq!(args.input, Some(PathBuf::from("input.json")));
    assert!(args.no_color);
}

// ── Test 27 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_help_flag_returns_error() {
    use clap::Parser;
    use jp::CliArgs;
    let result = CliArgs::try_parse_from(["jp", "--help"]);
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().kind(),
        clap::error::ErrorKind::DisplayHelp
    );
}

// ── Test 28 ──────────────────────────────────────────────────────────────────
#[test]
fn test_args_unknown_flag_rejected() {
    use clap::Parser;
    use jp::CliArgs;
    let result = CliArgs::try_parse_from(["jp", "--compact"]);
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().kind(),
        clap::error::ErrorKind::UnknownArgument
    );
}

// ── Test 37 ──────────────────────────────────────────────────────────────────
#[test]
fn test_cli_stdin_pretty_print_no_color() {
    let input = r#"{"name":"alice","age":30}"#;

    let mut child = Command::new(jp_bin())
        .arg("--no-color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn jp binary");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to collect output");

    assert!(
        output.status.success(),
        "Exit code must be 0. stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout must be valid UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr must be valid UTF-8");

    assert!(
        stderr.is_empty(),
        "stderr must be empty on success: {}",
        stderr
    );
    assert!(!stdout.contains("\x1b["), "stdout must contain no ANSI escapes");
    assert!(stdout.contains("  "), "stdout must contain 2-space indentation");

    let reparsed: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must be valid JSON");
    let original: serde_json::Value = serde_json::from_str(input).unwrap();
    assert_eq!(reparsed, original);
}

// ── Test 38 ──────────────────────────────────────────────────────────────────
#[test]
fn test_cli_file_input_pretty_print() {
    use std::io::Write;

    let mut tmp = tempfile::NamedTempFile::new().expect("Failed to create temp file");
    let input = r#"{"x":[1,2,3]}"#;
    tmp.write_all(input.as_bytes())
        .expect("Failed to write temp file");
    let path = tmp.path().to_path_buf();

    let output = Command::new(jp_bin())
        .arg("--no-color")
        .arg(&path)
        .output()
        .expect("Failed to run jp binary");

    assert!(
        output.status.success(),
        "Exit code must be 0. stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout must be valid UTF-8");
    assert!(!stdout.contains("\x1b["), "Must contain no ANSI escapes");

    let reparsed: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must be valid JSON");
    let original: serde_json::Value = serde_json::from_str(input).unwrap();
    assert_eq!(reparsed, original);

    // Verify array elements each on their own line
    assert!(stdout.lines().any(|l| l.trim() == "1,"));
    assert!(stdout.lines().any(|l| l.trim() == "2,"));
    assert!(stdout.lines().any(|l| l.trim() == "3"));
}

// ── Test 39: invalid JSON via stdin exits with code 1 ────────────────────────
#[test]
fn test_cli_invalid_json_exits_nonzero() {
    let input = "{";

    let mut child = Command::new(jp_bin())
        .arg("--no-color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn jp binary");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to collect output");

    assert!(
        !output.status.success(),
        "Exit code must be non-zero for invalid JSON"
    );

    let stderr = String::from_utf8(output.stderr).expect("stderr must be valid UTF-8");
    assert!(
        !stderr.is_empty(),
        "stderr must contain an error message"
    );
    // Error message should be descriptive
    let has_descriptive = stderr.contains("Invalid JSON")
        || stderr.contains("expected")
        || stderr.contains("EOF")
        || stderr.contains("Error");
    assert!(has_descriptive, "stderr must be descriptive: {}", stderr);
}

// ── Test 40: nonexistent file exits with code 1 ───────────────────────────────
#[test]
fn test_cli_nonexistent_file_exits_nonzero() {
    let output = Command::new(jp_bin())
        .arg("--no-color")
        .arg("/nonexistent/path/that/does/not/exist.json")
        .output()
        .expect("Failed to run jp binary");

    assert!(
        !output.status.success(),
        "Exit code must be non-zero for missing file"
    );

    let stderr = String::from_utf8(output.stderr).expect("stderr must be valid UTF-8");
    assert!(!stderr.is_empty(), "stderr must contain an error message");
    assert!(
        stderr.contains("Failed to read input") || stderr.contains("No such file") || stderr.contains("Error"),
        "stderr: {}",
        stderr
    );
}

// ── Test 41: piped output has no color (stdout not a terminal) ────────────────
#[test]
fn test_cli_piped_output_no_color() {
    // When stdout is piped (Stdio::piped()), is-terminal returns false,
    // so colors must be disabled automatically even without --no-color.
    let input = r#"{"hello":"world"}"#;

    let mut child = Command::new(jp_bin())
        // No --no-color flag: relies on auto-detection
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn jp binary");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to collect output");

    assert!(
        output.status.success(),
        "Exit code must be 0. stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout must be valid UTF-8");
    assert!(
        !stdout.contains("\x1b["),
        "Piped output must contain no ANSI escapes (auto-detected non-terminal)"
    );
}

// ── Test 42: empty object round-trip via CLI ──────────────────────────────────
#[test]
fn test_cli_empty_object() {
    let input = "{}";

    let mut child = Command::new(jp_bin())
        .arg("--no-color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn jp binary");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to collect output");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim(), "{}");
}

// ── Test 43: deeply nested JSON round-trip ────────────────────────────────────
#[test]
fn test_cli_deeply_nested_json() {
    let input = r#"{"a":{"b":{"c":{"d":{"e":42}}}}}"#;

    let mut child = Command::new(jp_bin())
        .arg("--no-color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn jp binary");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to collect output");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    let reparsed: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    let original: serde_json::Value = serde_json::from_str(input).unwrap();
    assert_eq!(reparsed, original);

    // "e" key should be at 10 spaces of indentation
    let e_line = stdout.lines().find(|l| l.contains("\"e\"")).unwrap();
    let spaces = e_line.len() - e_line.trim_start_matches(' ').len();
    assert_eq!(spaces, 10, "\"e\" must be at 10 spaces indent");
}