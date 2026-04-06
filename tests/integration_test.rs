//! Integration tests for the mini-claw library API.
//!
//! These tests exercise the full plan → generate → verify loop end-to-end
//! without going through the CLI binary.

use mini_claw::backends::{MockPlanner, RustVerifier, TemplateGenerator};
use mini_claw::{ClawAgent, Plan, VerificationResult};

// ─── Helper ──────────────────────────────────────────────────────────────────

fn fibonacci_agent() -> ClawAgent<MockPlanner, TemplateGenerator, RustVerifier> {
    ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier)
}

// ─── INT-01 ───────────────────────────────────────────────────────────────────

/// Full Fibonacci loop via library API.
#[test]
fn test_full_fibonacci_loop_via_library_api() {
    let agent = fibonacci_agent();
    let result = agent.run("Create a function that returns the nth Fibonacci number");
    assert!(
        result.is_ok(),
        "Expected Ok from full loop, got: {:?}",
        result
    );

    let code = result.unwrap();
    assert!(!code.is_empty(), "Generated code must not be empty");

    // Must contain a public fibonacci function
    assert!(
        code.contains("pub fn fibonacci") || code.contains("pub fn fib"),
        "Expected 'pub fn fibonacci' or 'pub fn fib' in:\n{}",
        code
    );

    // Must contain test infrastructure
    assert!(
        code.contains("#[test]") || code.contains("#[cfg(test)]"),
        "Expected test attributes in:\n{}",
        code
    );

    // The agent has already verified the code (RustVerifier ran cargo check + cargo test).
    // We confirm the code is non-trivial by checking a key structural element.
    assert!(
        code.contains("fn "),
        "Expected at least one function definition"
    );
}

// ─── INT-02 ───────────────────────────────────────────────────────────────────

/// Full loop with an invalid (empty) task.
#[test]
fn test_full_loop_with_invalid_task() {
    let agent = fibonacci_agent();
    let result = agent.run("");
    assert!(result.is_err(), "Expected Err for empty task");
    let display = format!("{}", result.unwrap_err());
    assert!(
        display.to_lowercase().contains("empty"),
        "Expected 'empty' in error message: {}",
        display
    );
}

// ─── INT-03 ───────────────────────────────────────────────────────────────────

/// Whitespace-only task is rejected.
#[test]
fn test_full_loop_whitespace_task_rejected() {
    let agent = fibonacci_agent();
    let result = agent.run("   \t\n ");
    assert!(result.is_err(), "Expected Err for whitespace task");
}

// ─── INT-04 ───────────────────────────────────────────────────────────────────

/// The planner alone produces a plan with the required properties.
#[test]
fn test_plan_phase_produces_valid_plan() {
    use mini_claw::Planner;
    let planner = MockPlanner;
    let plan = planner
        .plan("Create a function that returns the nth Fibonacci number")
        .unwrap();
    assert_eq!(
        plan.task,
        "Create a function that returns the nth Fibonacci number"
    );
    assert!(plan.steps.len() >= 3, "expected >= 3 steps");
    assert!(
        (1..=10).contains(&plan.estimated_complexity),
        "complexity {} out of range",
        plan.estimated_complexity
    );
}

// ─── INT-05 ───────────────────────────────────────────────────────────────────

/// The generator produces code containing a Fibonacci function that can be verified.
#[test]
fn test_generate_phase_produces_fibonacci_code() {
    use mini_claw::{Generator, Planner};
    let planner = MockPlanner;
    let gen = TemplateGenerator::new().unwrap();
    let plan = planner
        .plan("Create a function that returns the nth Fibonacci number")
        .unwrap();
    let code = gen.generate(&plan).unwrap();

    let code_lower = code.to_lowercase();
    assert!(
        code_lower.contains("fibonacci") || code_lower.contains("fib"),
        "expected fibonacci in generated code"
    );
    assert!(
        !code.contains("{{"),
        "found unresolved Tera tags in generated code"
    );
}

// ─── INT-06 ───────────────────────────────────────────────────────────────────

/// The verifier accepts known-good Rust code.
#[test]
fn test_verifier_accepts_simple_valid_code() {
    use mini_claw::Verifier;
    let verifier = RustVerifier;
    let code = r#"
pub fn hello() -> &'static str {
    "hello"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hello() {
        assert_eq!(hello(), "hello");
    }
}
"#;
    let result = verifier.verify(code).unwrap();
    assert!(
        result.success,
        "expected success=true, messages: {:?}",
        result.messages
    );
    assert!(result.output_path.is_some());
}

// ─── INT-07 ───────────────────────────────────────────────────────────────────

/// The verifier rejects code with a syntax error.
#[test]
fn test_verifier_rejects_syntax_error() {
    use mini_claw::Verifier;
    let verifier = RustVerifier;
    let code = "fn bad_syntax( -> { !!!";
    let result = verifier.verify(code).unwrap();
    assert!(!result.success, "expected success=false for bad syntax");
    assert!(!result.messages.is_empty());
}

// ─── INT-08 ───────────────────────────────────────────────────────────────────

/// Config loading works end-to-end.
#[test]
fn test_config_loading_end_to_end() {
    use mini_claw::load_config;
    use std::io::Write;

    let mut f = tempfile::NamedTempFile::new().unwrap();
    write!(
        f,
        r#"
[agent]
backend = "mock"

[planner]
max_steps = 7
"#
    )
    .unwrap();
    f.flush().unwrap();

    let config = load_config(f.path()).unwrap();
    assert_eq!(config.agent.backend, "mock");
    assert_eq!(config.planner.max_steps, 7);
}

// ─── INT-09 ───────────────────────────────────────────────────────────────────

/// Config loading returns defaults for a missing file.
#[test]
fn test_config_loading_missing_file_defaults() {
    use mini_claw::load_config;
    let config = load_config("/tmp/definitely_does_not_exist_mini_claw_xyz987.toml").unwrap();
    assert_eq!(config.agent.backend, "mock");
}

// ─── INT-10 ───────────────────────────────────────────────────────────────────

/// Plan struct serializes and deserializes correctly (TOML round-trip).
#[test]
fn test_plan_toml_roundtrip() {
    let plan = Plan {
        task: "Build a greeter".into(),
        steps: vec!["Step 1".into(), "Step 2".into()],
        estimated_complexity: 3,
    };
    let serialized = toml::to_string(&plan).unwrap();
    let deserialized: Plan = toml::from_str(&serialized).unwrap();
    assert_eq!(plan, deserialized);
}

// ─── INT-11 ───────────────────────────────────────────────────────────────────

/// VerificationResult equality semantics.
#[test]
fn test_verification_result_equality_integration() {
    let r1 = VerificationResult {
        success: true,
        messages: vec!["ok".into()],
        output_path: None,
    };
    let r2 = r1.clone();
    assert_eq!(r1, r2);

    let r3 = VerificationResult {
        success: false,
        messages: vec!["ok".into()],
        output_path: None,
    };
    assert_ne!(r1, r3);
}

// ─── INT-12 ───────────────────────────────────────────────────────────────────

/// Very long task does not panic and produces a reasonable plan.
#[test]
fn test_long_task_does_not_panic() {
    use mini_claw::Planner;
    let planner = MockPlanner;
    let long_task = "b".repeat(20_000);
    let result = planner.plan(&long_task);
    assert!(result.is_ok());
    let plan = result.unwrap();
    assert!(plan.steps.len() <= 20);
    assert!(plan.task.len() <= 20_000);
}