//! The [`ClawAgent`] orchestrates the three phases of the autonomous coding loop:
//! plan → generate → verify.

use crate::core::{Generator, Plan, Planner, VerificationResult, Verifier};
use crate::error::MiniClawError;
use anyhow::Context;
use tracing::{info, warn};

/// The central orchestrator of the mini-claw agent loop.
///
/// Generic over the three phase implementations, making it trivial to swap backends.
///
/// # Example
/// ```rust,no_run
/// use mini_claw::{ClawAgent};
/// use mini_claw::backends::{MockPlanner, TemplateGenerator, RustVerifier};
///
/// let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier);
/// let code = agent.run("Create a fibonacci function").unwrap();
/// ```
pub struct ClawAgent<P: Planner, G: Generator, V: Verifier> {
    planner: P,
    generator: G,
    verifier: V,
}

impl<P: Planner, G: Generator, V: Verifier> ClawAgent<P, G, V> {
    /// Construct a new `ClawAgent` with the given backend implementations.
    pub fn new(planner: P, generator: G, verifier: V) -> Self {
        Self {
            planner,
            generator,
            verifier,
        }
    }

    /// Execute the full plan → generate → verify loop for `task`.
    ///
    /// Returns the generated (and verified) Rust source code on success.
    ///
    /// # Errors
    /// - [`MiniClawError::EmptyTask`] if `task` is empty or whitespace.
    /// - [`MiniClawError::VerificationFailed`] if the generated code does not pass verification.
    /// - Propagates any errors from the planner or generator.
    pub fn run(&self, task: &str) -> anyhow::Result<String> {
        // Validate input
        if task.trim().is_empty() {
            return Err(MiniClawError::EmptyTask.into());
        }

        info!("ClawAgent starting run for task: {:?}", &task[..task.len().min(80)]);

        // Phase 1: Plan
        let plan: Plan = self
            .planner
            .plan(task)
            .context("Planner phase failed")?;

        info!(
            "Plan created: {} steps, complexity={}",
            plan.steps.len(),
            plan.estimated_complexity
        );

        // Phase 2: Generate
        let code: String = self
            .generator
            .generate(&plan)
            .context("Generator phase failed")?;

        info!("Generated {} bytes of Rust code", code.len());

        // Phase 3: Verify
        let verification: VerificationResult = self
            .verifier
            .verify(&code)
            .context("Verifier phase failed")?;

        if !verification.success {
            let diag = verification.messages.join("\n");
            warn!("Verification failed:\n{}", diag);
            return Err(MiniClawError::VerificationFailed(diag).into());
        }

        info!("Verification passed — code is ready");
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backends::{MockPlanner, RustVerifier, TemplateGenerator};
    use crate::core::{Plan, VerificationResult, Verifier};

    fn make_agent() -> ClawAgent<MockPlanner, TemplateGenerator, RustVerifier> {
        ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier)
    }

    // UT-19
    #[test]
    fn test_claw_agent_new_constructs_successfully() {
        let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier);
        // Just asserting construction doesn't panic and can call run
        let _ = agent.run(""); // will error, but shouldn't panic
    }

    // UT-20
    #[test]
    fn test_claw_agent_run_returns_code_string() {
        let agent = make_agent();
        let result = agent.run("Create a function that returns the nth Fibonacci number");
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        let code = result.unwrap();
        assert!(!code.is_empty());
        assert!(code.contains("fn "), "expected 'fn ' in code");
        let code_lower = code.to_lowercase();
        assert!(
            code_lower.contains("fibonacci") || code_lower.contains("fib"),
            "expected fibonacci/fib in code"
        );
    }

    // UT-21
    #[test]
    fn test_claw_agent_run_empty_task() {
        let agent = make_agent();
        let result = agent.run("");
        assert!(result.is_err(), "expected Err for empty task");
        let display = format!("{}", result.unwrap_err());
        assert!(
            display.to_lowercase().contains("empty"),
            "expected 'empty' in error: {}",
            display
        );
    }

    // UT-22
    #[test]
    fn test_claw_agent_run_with_custom_mock_backends() {
        struct AlwaysFailVerifier;
        impl Verifier for AlwaysFailVerifier {
            fn verify(&self, _code: &str) -> anyhow::Result<VerificationResult> {
                Ok(VerificationResult {
                    success: false,
                    messages: vec!["always fails".into()],
                    output_path: None,
                })
            }
        }

        let agent = ClawAgent::new(
            MockPlanner,
            TemplateGenerator::new().unwrap(),
            AlwaysFailVerifier,
        );
        let result = agent.run("any task");
        assert!(result.is_err(), "expected Err from always-fail verifier");
        let display = format!("{}", result.unwrap_err());
        let display_lower = display.to_lowercase();
        assert!(
            display_lower.contains("verification failed") || display_lower.contains("always fails"),
            "expected verification failure message, got: {}",
            display
        );
    }
}