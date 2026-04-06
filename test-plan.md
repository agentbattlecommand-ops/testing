

# mini-claw Test Plan — Complete Contract

This document is the authoritative test contract. Every test specified below MUST pass before the implementation is considered complete.

---

## Unit Tests (in `src/core.rs` — `#[cfg(test)] mod tests`)

### UT-01: `test_plan_struct_creation_and_equality`
- **Setup:** Create two identical `Plan` structs: `Plan { task: "test".into(), steps: vec!["step1".into()], estimated_complexity: 3 }`
- **Action:** Compare them with `==`
- **Assertion:** They are equal. Also verify `Clone` works: `plan.clone() == plan`.

### UT-02: `test_plan_serialization_roundtrip`
- **Setup:** Create `Plan { task: "Build a greeter".into(), steps: vec!["Define function".into(), "Add greeting logic".into(), "Write tests".into()], estimated_complexity: 5 }`
- **Action:** Serialize to TOML string with `toml::to_string(&plan).unwrap()`, then deserialize back with `toml::from_str::<Plan>(&serialized).unwrap()`
- **Assertion:** Deserialized plan equals the original plan exactly.

### UT-03: `test_plan_debug_format`
- **Setup:** Create `Plan { task: "x".into(), steps: vec![], estimated_complexity: 1 }`
- **Action:** `format!("{:?}", plan)`
- **Assertion:** Output contains `"Plan"`, `"task"`, and `"estimated_complexity"`.

### UT-04: `test_verification_result_success`
- **Setup:** Create `VerificationResult { success: true, messages: vec!["All tests passed".into()], output_path: Some(PathBuf::from("/tmp/test")) }`
- **Action:** Read fields directly
- **Assertion:** `result.success == true`, `result.messages.len() == 1`, `result.output_path.is_some()`

### UT-05: `test_verification_result_failure`
- **Setup:** Create `VerificationResult { success: false, messages: vec!["error[E0308]: mismatched types".into(), "aborting due to previous error".into()], output_path: None }`
- **Action:** Read fields
- **Assertion:** `result.success == false`, `result.messages.len() == 2`, `result.output_path.is_none()`

### UT-06: `test_verification_result_equality`
- **Setup:** Two identical `VerificationResult { success: true, messages: vec![], output_path: None }`
- **Action:** `==`
- **Assertion:** Equal. Two differing (one with `success: false`) are not equal.

---

## Unit Tests (in `src/backends.rs` — `#[cfg(test)] mod tests`)

### UT-07: `test_mock_planner_returns_valid_plan`
- **Setup:** `let planner = MockPlanner;`
- **Action:** `planner.plan("Create a function that returns the nth Fibonacci number")`
- **Assertion:** `Result` is `Ok`. The returned `Plan` has: `plan.task == "Create a function that returns the nth Fibonacci number"`, `plan.steps.len() >= 3`, `plan.estimated_complexity >= 1 && plan.estimated_complexity <= 10`.

### UT-08: `test_mock_planner_preserves_task_text`
- **Setup:** `let planner = MockPlanner;`
- **Action:** `planner.plan("Implement bubble sort")`
- **Assertion:** `plan.task == "Implement bubble sort"`

### UT-09: `test_mock_planner_empty_task_returns_error`
- **Setup:** `let planner = MockPlanner;`
- **Action:** `planner.plan("")`
- **Assertion:** `Result` is `Err`. The error chain (via `anyhow`'s `downcast_ref`) contains `MiniClawError::EmptyTask`. The display string contains `"Empty task"` (case-insensitive match acceptable).

### UT-10: `test_mock_planner_whitespace_only_task_returns_error`
- **Setup:** `let planner = MockPlanner;`
- **Action:** `planner.plan("   \t\n  ")`
- **Assertion:** `Result` is `Err` with `MiniClawError::EmptyTask` in the chain.

### UT-11: `test_mock_planner_very_long_task_does_not_panic`
- **Setup:** `let planner = MockPlanner; let long_task = "a".repeat(15_000);`
- **Action:** `planner.plan(&long_task)`
- **Assertion:** Does not panic. `Result` is `Ok`. `plan.steps.len() <= 20` (reasonable truncation). `plan.task.len() <= 15_000` (may be original or truncated, but must not grow).

### UT-12: `test_template_generator_produces_valid_rust_for_fibonacci`
- **Setup:** `let gen = TemplateGenerator::new().unwrap();` and create `plan = Plan { task: "Create a function that returns the nth Fibonacci number".into(), steps: vec!["Define function signature".into(), "Implement iterative logic".into(), "Add tests".into()], estimated_complexity: 4 }`
- **Action:** `gen.generate(&plan)`
- **Assertion:** `Result` is `Ok`. The returned `String` contains `"fn "` (a function definition). The string contains `"fibonacci"` or `"fib"`. The string contains `"#[test]"` or `"#[cfg(test)]"`.

### UT-13: `test_template_generator_produces_compilable_rust`
- **Setup:** Same as UT-12.
- **Action:** `let code = gen.generate(&plan).unwrap();`
- **Assertion:** The code string starts with or contains `pub fn` or `fn `. Does NOT contain template placeholders like `{{ }}` or `{% %}` (i.e., all Tera tags resolved).

### UT-14: `test_template_generator_empty_steps_still_produces_code`
- **Setup:** `Plan { task: "Do something".into(), steps: vec![], estimated_complexity: 1 }`
- **Action:** `gen.generate(&plan)`
- **Assertion:** `Result` is `Ok`. Code is a non-empty string. Contains at least `fn ` (a fallback wrapper).

### UT-15: `test_rust_verifier_accepts_valid_code`
- **Setup:** `let verifier = RustVerifier;` and valid Rust code:
```rust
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
```
- **Action:** `verifier.verify(code)`
- **Assertion:** `Result` is `Ok`. `result.success == true`. `result.output_path.is_some()`. `result.messages` is empty or contains only success-related messages.

### UT-16: `test_rust_verifier_rejects_syntax_error`
- **Setup:** `let verifier = RustVerifier;` and invalid code: `let code = "fn broken( { }";`
- **Action:** `verifier.verify(code)`
- **Assertion:** `Result` is `Ok` (verification ran successfully, it just found errors). `result.success == false`. `result.messages.len() >= 1`. At least one message contains `"error"` (from rustc output).

### UT-17: `test_rust_verifier_rejects_failing_test`
- **Setup:**
```rust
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
```
- **Action:** `verifier.verify(code)`
- **Assertion:** `Result` is `Ok`. `result.success == false`. Messages contain something indicating test failure.

### UT-18: `test_rust_verifier_empty_code`
- **Setup:** `let code = "";`
- **Action:** `verifier.verify(code)`
- **Assertion:** `Result` is `Ok`. `result.success == true` (empty Rust file is technically valid) OR `result.success == false` with a meaningful message. Either is acceptable — the key constraint is NO PANIC.

---

## Unit Tests (in `src/agent.rs` — `#[cfg(test)] mod tests`)

### UT-19: `test_claw_agent_new_constructs_successfully`
- **Setup:** `let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier);`
- **Action:** Construction itself
- **Assertion:** No panic. The agent is usable (can call methods on it).

### UT-20: `test_claw_agent_run_returns_code_string`
- **Setup:** `let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier);`
- **Action:** `agent.run("Create a function that returns the nth Fibonacci number")`
- **Assertion:** `Result` is `Ok`. Returned string is non-empty. Contains `"fn "`. Contains `"fibonacci"` or `"fib"` (case-insensitive acceptable).

### UT-21: `test_claw_agent_run_empty_task`
- **Setup:** Same agent as UT-19.
- **Action:** `agent.run("")`
- **Assertion:** `Result` is `Err`. Error message contains `"Empty task"` or `"empty"` (case-insensitive).

### UT-22: `test_claw_agent_run_with_custom_mock_backends`
- **Setup:** Create a custom struct `AlwaysFailVerifier` that implements `Verifier` and returns `VerificationResult { success: false, messages: vec!["always fails".into()], output_path: None }`. Build agent: `ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), AlwaysFailVerifier);`
- **Action:** `agent.run("any task")`
- **Assertion:** `Result` is `Err`. The error message contains `"Verification failed"` or `"always fails"` — proving the agent propagates verification failures.

---

## Unit Tests (in `src/config.rs` — `#[cfg(test)] mod tests`)

### UT-23: `test_load_config_valid_toml`
- **Setup:** Write a temp file containing:
```toml
[agent]
backend = "mock"

[planner]
max_steps = 10
```
- **Action:** `load_config(path_to_temp_file)`
- **Assertion:** `Result` is `Ok`. Config struct has `backend == "mock"` (or equivalent field).

### UT-24: `test_load_config_missing_file_returns_defaults`
- **Setup:** A path that does not exist: `/tmp/nonexistent_mini_claw_test_config_12345.toml`
- **Action:** `load_config(path)`
- **Assertion:** `Result` is `Ok`. Returns a default configuration (backend is `"mock"` or `"template"` — whatever the default is).

### UT-25: `test_load_config_malformed_toml_returns_error`
- **Setup:** Write a temp file containing: `[agent\nbackend = !!!`
- **Action:** `load_config(path_to_temp_file)`
- **Assertion:** `Result` is `Err`. The error chain contains `MiniClawError::Toml`. Display string contains the word `"TOML"` or `"parse"` or `"expected"`.

### UT-26: `test_load_config_empty_file_returns_defaults`
- **Setup:** Write an empty temp file.
- **Action:** `load_config(path_to_temp_file)`
- **Assertion:** `Result` is `Ok`. Returns default configuration. No panic.

---

## Error Handling Tests (in `src/error.rs` — `#[cfg(test)] mod tests`)

### ERR-01: `test_error_empty_task_display`
- **Setup:** `let err = MiniClawError::EmptyTask;`
- **Action:** `format!("{}", err)`
- **Assertion:** String equals `"Empty task provided"` exactly.

### ERR-02: `test_error_io_variant_from_std_io`
- **Setup:** `let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone"); let err: MiniClawError = io_err.into();`
- **Action:** `format!("{}", err)`
- **Assertion:** Contains `"IO error"` and `"file gone"`. Matches pattern `MiniClawError::Io(_)`.

### ERR-03: `test_error_verification_failed_display`
- **Setup:** `let err = MiniClawError::VerificationFailed("cargo test returned exit code 101".into());`
- **Action:** `format!("{}", err)`
- **Assertion:** Contains `"Verification failed"` and `"cargo test returned exit code 101"`.

### ERR-04: `test_error_syntax_error_display`
- **Setup:** `let err = MiniClawError::SyntaxError("unexpected token `{`".into());`
- **Action:** `format!("{}", err)`
- **Assertion:** Contains `"Syntax error"` and `"unexpected token"`.

### ERR-05: `test_error_backend_display`
- **Setup:** `let err = MiniClawError::Backend("template engine crashed".into());`
- **Action:** `format!("{}", err)`
- **Assertion:** Contains `"Backend error"` and `"template engine crashed"`.

### ERR-06: `test_error_toml_from_deserialization`
- **Setup:** `let result = toml::from_str::<std::collections::HashMap<String, String>>("invalid = [[[");` Extract the error `e`. `let err: MiniClawError = e.into();`
- **Action:** `matches!(err, MiniClawError::Toml(_))` and `format!("{}", err)`
- **Assertion:** `matches!` is `true`. Display contains `"TOML error"`.

### ERR-07: `test_error_template_variant_exists`
- **Setup:** Create a `tera::Error` by rendering an invalid template. `let err: MiniClawError = tera_err.into();`
- **Action:** `matches!(err, MiniClawError::Template(_))`
- **Assertion:** `true`. Display contains `"Template error"`.

---

## Integration Tests (in `tests/integration_test.rs`)

### INT-01: `test_full_fibonacci_loop_via_library_api`
- **Setup:**
```rust
use mini_claw::{ClawAgent, Plan, VerificationResult};
use mini_claw::backends::{MockPlanner, TemplateGenerator, RustVerifier};
```
Build: `let agent = ClawAgent::new(MockPlanner, TemplateGenerator::new().unwrap(), RustVerifier);`
- **Action:** `let code = agent.run("Create a function that returns the nth Fibonacci number").unwrap();`
- **Assertion:**
  - `code.contains("pub fn fibonacci")` or `code.contains("pub fn fib")`
  - `code.contains("#[test]")` or `code.contains("#[cfg(test)]")`
  - Code is non-empty
  - The generated code, when written to a temp Cargo project and run with `cargo test`, passes (i.e., the full verification has already been done by the agent, but we double-check here by asserting `VerificationResult::success`).

### INT-02: `test_full_loop_with_invalid_task`
- **Setup:** Same agent construction as INT-01.
- **Action:** `let result = agent.run("");`
- **