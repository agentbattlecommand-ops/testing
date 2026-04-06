//! Core traits and data structures for the mini-claw agent framework.
//!
//! This module defines the three phases of the autonomous coding loop:
//! [`Planner`], [`Generator`], and [`Verifier`], along with the data types
//! [`Plan`] and [`VerificationResult`] that flow between them.

use std::path::PathBuf;

/// Represents a structured plan produced by the [`Planner`] phase.
///
/// Contains the original task description, an ordered list of steps,
/// and an estimated complexity score (1–10).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    /// The original task string provided by the user.
    pub task: String,
    /// Ordered list of steps to accomplish the task.
    pub steps: Vec<String>,
    /// Estimated complexity score in the range 1–10.
    pub estimated_complexity: u8,
}

/// The result of running the [`Verifier`] phase on generated code.
#[derive(Debug, Clone, PartialEq)]
pub struct VerificationResult {
    /// Whether verification (compilation + tests) succeeded.
    pub success: bool,
    /// Human-readable messages from the verification process (compiler output, test results).
    pub messages: Vec<String>,
    /// Path to the temporary output directory used during verification, if available.
    pub output_path: Option<PathBuf>,
}

/// Trait for the planning phase: converts a task description into a [`Plan`].
pub trait Planner {
    /// Analyze `task` and produce a structured [`Plan`].
    ///
    /// # Errors
    /// Returns [`anyhow::Error`] (wrapping [`crate::error::MiniClawError`]) on failure,
    /// e.g., when `task` is empty.
    fn plan(&self, task: &str) -> anyhow::Result<Plan>;
}

/// Trait for the code generation phase: converts a [`Plan`] into Rust source code.
pub trait Generator {
    /// Generate Rust source code from `plan`.
    ///
    /// # Errors
    /// Returns [`anyhow::Error`] on template or backend failure.
    fn generate(&self, plan: &Plan) -> anyhow::Result<String>;
}

/// Trait for the verification phase: compiles and tests generated Rust code.
pub trait Verifier {
    /// Verify that `code` is valid Rust and that its tests pass.
    ///
    /// Returns `Ok(VerificationResult)` even when verification finds errors —
    /// the inner `success` field indicates pass/fail.
    ///
    /// # Errors
    /// Returns `Err` only on infrastructure failures (e.g., cannot create temp dir).
    fn verify(&self, code: &str) -> anyhow::Result<VerificationResult>;
}

#[cfg(test)]
mod tests {
    use super::*;

    // UT-01
    #[test]
    fn test_plan_struct_creation_and_equality() {
        let plan1 = Plan {
            task: "test".into(),
            steps: vec!["step1".into()],
            estimated_complexity: 3,
        };
        let plan2 = Plan {
            task: "test".into(),
            steps: vec!["step1".into()],
            estimated_complexity: 3,
        };
        assert_eq!(plan1, plan2);
        assert_eq!(plan1.clone(), plan1);
    }

    // UT-02
    #[test]
    fn test_plan_serialization_roundtrip() {
        let plan = Plan {
            task: "Build a greeter".into(),
            steps: vec![
                "Define function".into(),
                "Add greeting logic".into(),
                "Write tests".into(),
            ],
            estimated_complexity: 5,
        };
        let serialized = toml::to_string(&plan).unwrap();
        let deserialized: Plan = toml::from_str(&serialized).unwrap();
        assert_eq!(deserialized, plan);
    }

    // UT-03
    #[test]
    fn test_plan_debug_format() {
        let plan = Plan {
            task: "x".into(),
            steps: vec![],
            estimated_complexity: 1,
        };
        let debug = format!("{:?}", plan);
        assert!(debug.contains("Plan"));
        assert!(debug.contains("task"));
        assert!(debug.contains("estimated_complexity"));
    }

    // UT-04
    #[test]
    fn test_verification_result_success() {
        let result = VerificationResult {
            success: true,
            messages: vec!["All tests passed".into()],
            output_path: Some(PathBuf::from("/tmp/test")),
        };
        assert_eq!(result.success, true);
        assert_eq!(result.messages.len(), 1);
        assert!(result.output_path.is_some());
    }

    // UT-05
    #[test]
    fn test_verification_result_failure() {
        let result = VerificationResult {
            success: false,
            messages: vec![
                "error[E0308]: mismatched types".into(),
                "aborting due to previous error".into(),
            ],
            output_path: None,
        };
        assert_eq!(result.success, false);
        assert_eq!(result.messages.len(), 2);
        assert!(result.output_path.is_none());
    }

    // UT-06
    #[test]
    fn test_verification_result_equality() {
        let r1 = VerificationResult {
            success: true,
            messages: vec![],
            output_path: None,
        };
        let r2 = VerificationResult {
            success: true,
            messages: vec![],
            output_path: None,
        };
        assert_eq!(r1, r2);

        let r3 = VerificationResult {
            success: false,
            messages: vec![],
            output_path: None,
        };
        assert_ne!(r1, r3);
    }
}