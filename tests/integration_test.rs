//! Integration tests for `tempconv` using `assert_cmd`.

use assert_cmd::Command;
use predicates::prelude::*;

fn cmd() -> Command {
    Command::cargo_bin("tempconv").expect("binary 'tempconv' not found")
}

// ── Acceptance criteria from the spec ────────────────────────────────────────

/// `tempconv 25.0 C F` → prints `77.00 °F`
#[test]
fn test_acceptance_25c_to_f() {
    cmd()
        .args(["25.0", "C", "F"])
        .assert()
        .success()
        .stdout(predicate::str::contains("77.00 °F"));
}

/// `tempconv 100 C K` → prints `373.15 K`
#[test]
fn test_acceptance_100c_to_k() {
    cmd()
        .args(["100", "C", "K"])
        .assert()
        .success()
        .stdout(predicate::str::contains("373.15 K"));
}

/// `tempconv 32 F C` → prints `0.00 °C`
#[test]
fn test_acceptance_32f_to_c() {
    cmd()
        .args(["32", "F", "C"])
        .assert()
        .success()
        .stdout(predicate::str::contains("0.00 °C"));
}

/// `tempconv 273.15 K C` → prints `0.00 °C`
#[test]
fn test_acceptance_27315k_to_c() {
    cmd()
        .args(["273.15", "K", "C"])
        .assert()
        .success()
        .stdout(predicate::str::contains("0.00 °C"));
}

/// `tempconv 25.0 c f` (lowercase) → prints `77.00 °F`
#[test]
fn test_acceptance_lowercase_units() {
    cmd()
        .args(["25.0", "c", "f"])
        .assert()
        .success()
        .stdout(predicate::str::contains("77.00 °F"));
}

/// `tempconv 0 K C` → prints `-273.15 °C`
#[test]
fn test_acceptance_0k_to_c() {
    cmd()
        .args(["0", "K", "C"])
        .assert()
        .success()
        .stdout(predicate::str::contains("-273.15 °C"));
}

// ── Edge cases ────────────────────────────────────────────────────────────────

/// Absolute zero: `0 K F` → `-459.67 °F`
#[test]
fn test_edge_absolute_zero_k_to_f() {
    cmd()
        .args(["0", "K", "F"])
        .assert()
        .success()
        .stdout(predicate::str::contains("-459.67 °F"));
}

/// Negative temperature: `-40 C F` → `-40.00 °F`
#[test]
fn test_edge_negative_temperature() {
    cmd()
        .args(["-40", "C", "F"])
        .assert()
        .success()
        .stdout(predicate::str::contains("-40.00 °F"));
}

/// Same unit conversion: `100 C C` → `100.00 °C`
#[test]
fn test_edge_same_unit() {
    cmd()
        .args(["100", "C", "C"])
        .assert()
        .success()
        .stdout(predicate::str::contains("100.00 °C"));
}

/// Invalid unit → non-zero exit code and error message contains the bad unit
#[test]
fn test_edge_invalid_unit_exits_nonzero() {
    cmd()
        .args(["25", "X", "C"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("X"));
}

/// Non-numeric value → non-zero exit code and error message contains the bad value
#[test]
fn test_edge_non_numeric_value_exits_nonzero() {
    cmd()
        .args(["abc", "C", "F"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("abc"));
}

/// Missing arguments → non-zero exit code
#[test]
fn test_edge_missing_arguments_exits_nonzero() {
    cmd().assert().failure();
}

/// Extremely large value does not crash
#[test]
fn test_edge_extremely_large_value_no_crash() {
    cmd()
        .args(["10000000000", "K", "F"])
        .assert()
        .success();
}

// ── Help text ─────────────────────────────────────────────────────────────────

/// `--help` should exit with code 0 and contain usage info
#[test]
fn test_help_contains_usage() {
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("tempconv"));
}

/// `--help` mentions the positional arguments
#[test]
fn test_help_mentions_positional_args() {
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("value")
                .or(predicate::str::contains("VALUE"))
                .or(predicate::str::contains("USAGE"))
                .or(predicate::str::contains("Usage")),
        );
}

// ── Additional conversion accuracy tests via CLI ──────────────────────────────

/// Body temperature 37°C → 98.60°F
#[test]
fn test_body_temperature_c_to_f() {
    cmd()
        .args(["37", "C", "F"])
        .assert()
        .success()
        .stdout(predicate::str::contains("98.60 °F"));
}

/// Boiling point 100°C → 212.00°F
#[test]
fn test_boiling_point_c_to_f() {
    cmd()
        .args(["100", "C", "F"])
        .assert()
        .success()
        .stdout(predicate::str::contains("212.00 °F"));
}

/// Kelvin identity: 300 K → 300.00 K
#[test]
fn test_kelvin_same_unit() {
    cmd()
        .args(["300", "K", "K"])
        .assert()
        .success()
        .stdout(predicate::str::contains("300.00 K"));
}

/// -40 invariant: -40°F → -40.00°C
#[test]
fn test_negative_forty_f_to_c() {
    cmd()
        .args(["-40", "F", "C"])
        .assert()
        .success()
        .stdout(predicate::str::contains("-40.00 °C"));
}