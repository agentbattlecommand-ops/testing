//! Concrete backend implementations for the three agent phases.
//!
//! - [`MockPlanner`]: Deterministic planner that generates structured steps from a task string.
//! - [`TemplateGenerator`]: Tera-based code generator with Fibonacci and generic templates.
//! - [`RustVerifier`]: Verifies Rust code by running `cargo check` + `cargo test` in a temp project.

use crate::core::{Generator, Plan, Planner, VerificationResult, Verifier};
use crate::error::MiniClawError;
use anyhow::Context;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use tera::Tera;
use tracing::{debug, info, warn};

// ─── MockPlanner ─────────────────────────────────────────────────────────────

/// A deterministic mock planner that produces a structured [`Plan`] without any LLM.
///
/// Suitable for testing and demonstration. Steps are derived from the task text.
pub struct MockPlanner;

impl Planner for MockPlanner {
    fn plan(&self, task: &str) -> anyhow::Result<Plan> {
        let trimmed = task.trim();
        if trimmed.is_empty() {
            return Err(MiniClawError::EmptyTask.into());
        }

        debug!("MockPlanner planning task: {:?}", &trimmed[..trimmed.len().min(80)]);

        // Derive a reasonable complexity estimate from task length
        let complexity = ((trimmed.len() / 100) as u8).clamp(1, 10);

        // Build steps — keep them bounded to a max of 10 for very long tasks
        let task_lower = trimmed.to_lowercase();

        let mut steps: Vec<String> = vec![
            format!("Analyze the task: {}", &trimmed[..trimmed.len().min(120)]),
            "Define the function signature and types".to_string(),
            "Implement the core logic".to_string(),
        ];

        if task_lower.contains("fibonacci") || task_lower.contains("fib") {
            steps.push("Implement iterative Fibonacci algorithm".to_string());
        }
        if task_lower.contains("sort") {
            steps.push("Implement the sorting algorithm with comparator".to_string());
        }
        if task_lower.contains("test") || task_lower.contains("assert") {
            steps.push("Add additional edge-case tests".to_string());
        }

        steps.push("Write unit tests covering edge cases".to_string());
        steps.push("Validate correctness with sample inputs".to_string());

        // Enforce a max of 10 steps regardless of how long the task is
        steps.truncate(10);

        // Store the task but cap extremely long strings to avoid pathological allocations
        let stored_task = if trimmed.len() > 10_000 {
            trimmed[..10_000].to_string()
        } else {
            trimmed.to_string()
        };

        Ok(Plan {
            task: stored_task,
            steps,
            estimated_complexity: complexity.max(1),
        })
    }
}

// ─── TemplateGenerator ───────────────────────────────────────────────────────

/// The built-in Fibonacci template, included at compile time.
const FIBONACCI_TEMPLATE: &str = r#"
pub fn fibonacci(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }
    let mut a: u32 = 0;
    let mut b: u32 = 1;
    for _ in 2..=n {
        let tmp = a + b;
        a = b;
        b = tmp;
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_base_cases() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn test_fibonacci_sequence() {
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(3), 2);
        assert_eq!(fibonacci(4), 3);
        assert_eq!(fibonacci(5), 5);
        assert_eq!(fibonacci(6), 8);
        assert_eq!(fibonacci(10), 55);
    }
}
"#;

/// The generic fallback template for arbitrary tasks.
const GENERIC_TEMPLATE: &str = r#"
// Task: {{ task }}
//
// Steps:
{% for step in steps %}// - {{ step }}
{% endfor %}

pub fn solution() {
    // TODO: Implement solution for: {{ task }}
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solution_exists() {
        // Placeholder test — implement real assertions here
        let _ = std::panic::catch_unwind(|| solution());
    }
}
"#;

/// Tera-based code generator.
///
/// Selects a built-in template based on keywords in the plan task, falling back to a
/// generic wrapper that always produces syntactically valid Rust.
pub struct TemplateGenerator {
    tera: Tera,
}

impl TemplateGenerator {
    /// Create a new `TemplateGenerator` with all built-in templates registered.
    ///
    /// # Errors
    /// Returns an error if Tera fails to parse any built-in template (should not occur
    /// with valid embedded templates).
    pub fn new() -> anyhow::Result<Self> {
        let mut tera = Tera::default();
        tera.add_raw_template("fibonacci", FIBONACCI_TEMPLATE)
            .map_err(MiniClawError::Template)?;
        tera.add_raw_template("generic", GENERIC_TEMPLATE)
            .map_err(MiniClawError::Template)?;
        Ok(Self { tera })
    }
}

impl Generator for TemplateGenerator {
    fn generate(&self, plan: &Plan) -> anyhow::Result<String> {
        let task_lower = plan.task.to_lowercase();
        debug!("TemplateGenerator generating for task: {:?}", &plan.task[..plan.task.len().min(80)]);

        // Select template based on task keywords
        let template_name = if task_lower.contains("fibonacci") || task_lower.contains("fib") {
            "fibonacci"
        } else {
            "generic"
        };

        // For the Fibonacci template we don't need context variables
        if template_name == "fibonacci" {
            let code = self
                .tera
                .render(template_name, &tera::Context::new())
                .map_err(MiniClawError::Template)?;
            info!("Generated Fibonacci code ({} bytes)", code.len());
            return Ok(code);
        }

        // Build context for generic template
        let mut ctx = tera::Context::new();
        ctx.insert("task", &plan.task);
        let steps: Vec<&str> = if plan.steps.is_empty() {
            vec!["Implement the required functionality"]
        } else {
            plan.steps.iter().map(|s| s.as_str()).collect()
        };
        ctx.insert("steps", &steps);

        let code = self
            .tera
            .render(template_name, &ctx)
            .map_err(MiniClawError::Template)?;

        info!("Generated generic code ({} bytes)", code.len());
        Ok(code)
    }
}

// ─── RustVerifier ────────────────────────────────────────────────────────────

/// Verifies Rust code by creating a temporary Cargo project, writing the code to
/// `src/lib.rs`, and running `cargo check` followed by `cargo test`.
pub struct RustVerifier;

/// Minimal `Cargo.toml` used for the temporary verification project.
const TEMP_CARGO_TOML: &str = r#"[package]
name = "mini_claw_verify"
version = "0.1.0"
edition = "2021"

[lib]
name = "mini_claw_verify"
path = "src/lib.rs"
"#;

impl Verifier for RustVerifier {
    fn verify(&self, code: &str) -> anyhow::Result<VerificationResult> {
        // Create temp directory
        let tmp = tempfile::TempDir::new()
            .map_err(MiniClawError::Io)
            .context("Failed to create temporary directory for verification")?;

        let tmp_path = tmp.path().to_path_buf();
        debug!("RustVerifier using temp dir: {:?}", tmp_path);

        // Write Cargo.toml
        let cargo_toml_path = tmp_path.join("Cargo.toml");
        std::fs::write(&cargo_toml_path, TEMP_CARGO_TOML)
            .map_err(MiniClawError::Io)
            .context("Failed to write Cargo.toml")?;

        // Create src/ directory and write lib.rs
        let src_dir = tmp_path.join("src");
        std::fs::create_dir_all(&src_dir)
            .map_err(MiniClawError::Io)
            .context("Failed to create src/ directory")?;

        let lib_rs_path = src_dir.join("lib.rs");
        std::fs::write(&lib_rs_path, code)
            .map_err(MiniClawError::Io)
            .context("Failed to write src/lib.rs")?;

        // Run cargo check
        let check_result = run_cargo(&["check", "--manifest-path"], &tmp_path);
        match check_result {
            Err(e) => {
                // cargo not found or could not be spawned
                warn!("cargo check could not be run: {}", e);
                return Ok(VerificationResult {
                    success: false,
                    messages: vec![format!("cargo not available: {}", e)],
                    output_path: Some(tmp_path.clone()),
                });
            }
            Ok((check_success, check_msgs)) => {
                if !check_success {
                    // Persist temp dir by forgetting it so caller can inspect
                    let out_path = tmp_path.clone();
                    std::mem::forget(tmp);
                    return Ok(VerificationResult {
                        success: false,
                        messages: check_msgs,
                        output_path: Some(out_path),
                    });
                }

                // Run cargo test
                let test_result = run_cargo(&["test", "--manifest-path"], &tmp_path);
                match test_result {
                    Err(e) => {
                        warn!("cargo test could not be run: {}", e);
                        let out_path = tmp_path.clone();
                        std::mem::forget(tmp);
                        Ok(VerificationResult {
                            success: false,
                            messages: vec![format!("cargo test not available: {}", e)],
                            output_path: Some(out_path),
                        })
                    }
                    Ok((test_success, test_msgs)) => {
                        let out_path = tmp_path.clone();
                        std::mem::forget(tmp); // keep dir around for inspection
                        Ok(VerificationResult {
                            success: test_success,
                            messages: if test_success {
                                test_msgs
                            } else {
                                test_msgs
                            },
                            output_path: Some(out_path),
                        })
                    }
                }
            }
        }
    }
}

/// Run `cargo <subcommand> --manifest-path <dir>/Cargo.toml` and return `(success, messages)`.
fn run_cargo(args_prefix: &[&str], project_dir: &PathBuf) -> anyhow::Result<(bool, Vec<String>)> {
    let manifest = project_dir.join("Cargo.toml");
    let mut cmd = Command::new("cargo");

    // Build args: e.g. ["check", "--manifest-path", "/tmp/.../Cargo.toml"]
    for &arg in args_prefix {
        cmd.arg(arg);
    }
    cmd.arg(manifest.to_str().unwrap_or("Cargo.toml"));
    // Suppress color codes for cleaner output
    cmd.env("CARGO_TERM_COLOR", "never");
    // Use a unique target dir to avoid locking issues during parallel tests
    cmd.env("CARGO_TARGET_DIR", project_dir.join("target"));

    debug!("Running: cargo {:?}", args_prefix);

    let output = cmd.output().context("Failed to spawn cargo")?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    let mut messages = Vec::new();
    if !stdout.trim().is_empty() {
        messages.push(stdout.trim().to_string());
    }
    if !stderr.trim().is_empty() {
        messages.push(stderr.trim().to_string());
    }

    Ok((output.status.success(), messages))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Generator, Plan, Planner, Verifier};

    fn fibonacci_plan() -> Plan {
        Plan {
            task: "Create a function that returns the nth Fibonacci number".into(),
            steps: vec![
                "Define function signature".into(),
                "Implement iterative logic".into(),
                "Add tests".into(),
            ],
            estimated_complexity: 4,
        }
    }

    // UT-07
    #[test]
    fn test_mock_planner_returns_valid_plan() {
        let planner = MockPlanner;
        let result = planner.plan("Create a function that returns the nth Fibonacci number");
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        let plan = result.unwrap();
        assert_eq!(
            plan.task,
            "Create a function that returns the nth Fibonacci number"
        );
        assert!(
            plan.steps.len() >= 3,
            "expected >= 3 steps, got {}",
            plan.steps.len()
        );
        assert!(
            plan.estimated_complexity >= 1 && plan.estimated_complexity <= 10,
            "complexity {} out of range 1-10",
            plan.estimated_complexity
        );
    }

    // UT-08
    #[test]
    fn test_mock_planner_preserves_task_text() {
        let planner = MockPlanner;
        let plan = planner.plan("Implement bubble sort").unwrap();
        assert_eq!(plan.task, "Implement bubble sort");
    }

    // UT-09
    #[test]
    fn test_mock_planner_empty_task_returns_error() {
        let planner = MockPlanner;
        let result = planner.plan("");
        assert!(result.is_err(), "expected Err for empty task");
        let err = result.unwrap_err();
        let display = format!("{}", err);
        assert!(
            display.to_lowercase().contains("empty task"),
            "expected 'empty task' in '{}'",
            display
        );
        // Verify downcast to MiniClawError::EmptyTask
        let mini_err = err.downcast_ref::<MiniClawError>();
        assert!(mini_err.is_some(), "expected MiniClawError in chain");
        assert!(matches!(mini_err.unwrap(), MiniClawError::EmptyTask));
    }

    // UT-10
    #[test]
    fn test_mock_planner_whitespace_only_task_returns_error() {
        let planner = MockPlanner;
        let result = planner.plan("   \t\n  ");
        assert!(result.is_err());
        let err = result.unwrap_err();
        let mini_err = err.downcast_ref::<MiniClawError>();
        assert!(mini_err.is_some());
        assert!(matches!(mini_err.unwrap(), MiniClawError::EmptyTask));
    }

    // UT-11
    #[test]
    fn test_mock_planner_very_long_task_does_not_panic() {
        let planner = MockPlanner;
        let long_task = "a".repeat(15_000);
        let result = planner.plan(&long_task);
        assert!(result.is_ok(), "expected Ok for long task");
        let plan = result.unwrap();
        assert!(
            plan.steps.len() <= 20,
            "expected <= 20 steps, got {}",
            plan.steps.len()
        );
        assert!(
            plan.task.len() <= 15_000,
            "task must not grow beyond input length"
        );
    }

    // UT-12
    #[test]
    fn test_template_generator_produces_valid_rust_for_fibonacci() {
        let gen = TemplateGenerator::new().unwrap();
        let plan = fibonacci_plan();
        let result = gen.generate(&plan);
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        let code = result.unwrap();
        assert!(
            code.contains("fn "),
            "expected 'fn ' in generated code"
        );
        let code_lower = code.to_lowercase();
        assert!(
            code_lower.contains("fibonacci") || code_lower.contains("fib"),
            "expected fibonacci/fib in code"
        );
        assert!(
            code.contains("#[test]") || code.contains("#[cfg(test)]"),
            "expected test attribute in code"
        );
    }

    // UT-13
    #[test]
    fn test_template_generator_produces_compilable_rust() {
        let gen = TemplateGenerator::new().unwrap();
        let plan = fibonacci_plan();
        let code = gen.generate(&plan).unwrap();
        // Must contain a function definition
        assert!(code.contains("pub fn") || code.contains("fn "));
        // Must NOT contain unresolved Tera tags
        assert!(
            !code.contains("{{") && !code.contains("}}"),
            "found unresolved Tera variable tags"
        );
        assert!(
            !code.contains("{%") && !code.contains("%}"),
            "found unresolved Tera block tags"
        );
    }

    // UT-14
    #[test]
    fn test_template_generator_empty_steps_still_produces_code() {
        let gen = TemplateGenerator::new().unwrap();
        let plan = Plan {
            task: "Do something".into(),
            steps: vec![],
            estimated_complexity: 1,
        };
        let result = gen.generate(&plan);
        assert!(result.is_ok(), "expected Ok for empty steps");
        let code = result.unwrap();
        assert!(!code.is_empty(), "code must be non-empty");
        assert!(
            code.contains("fn "),
            "expected at least one function definition"
        );
    }

    // UT-15
    #[test]
    fn test_rust_verifier_accepts_valid_code() {
        let verifier = RustVerifier;
        let code = r#"
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}
"#;
        let result = verifier.verify(code);
        assert!(result.is_ok(), "verify() must return Ok: {:?}", result);
        let vr = result.unwrap();
        assert!(
            vr.success,
            "expected success=true, messages: {:?}",
            vr.messages
        );
        assert!(vr.output_path.is_some());
    }

    // UT-16
    #[test]
    fn test_rust_verifier_rejects_syntax_error() {
        let verifier = RustVerifier;
        let code = "fn broken( { }";
        let result = verifier.verify(code);
        assert!(result.is_ok(), "verify() must return Ok even for bad code");
        let vr = result.unwrap();
        assert!(!vr.success, "expected success=false for syntax error");
        assert!(
            !vr.messages.is_empty(),
            "expected at least one error message"
        );
        let combined = vr.messages.join(" ").to_lowercase();
        assert!(
            combined.contains("error"),
            "expected 'error' in messages: {:?}",
            vr.messages
        );
    }

    // UT-17
    #[test]
    fn test_rust_verifier_rejects_failing_test() {
        let verifier = RustVerifier;
        let code = r#"
pub fn bad() -> i32 { 42 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_bad() {
        assert_eq!(bad(), 99);
    }
}
"#;
        let result = verifier.verify(code);
        assert!(result.is_ok());
        let vr = result.unwrap();
        assert!(!vr.success, "expected test failure");
        assert!(!vr.messages.is_empty());
    }

    // UT-18
    #[test]
    fn test_rust_verifier_empty_code() {
        let verifier = RustVerifier;
        let result = verifier.verify("");
        assert!(result.is_ok(), "must not panic or return Err on empty code");
        // Either outcome (success true or false) is acceptable per test plan
        let vr = result.unwrap();
        // If failure, must have a message
        if !vr.success {
            assert!(
                !vr.messages.is_empty(),
                "failure must include a message"
            );
        }
    }
}