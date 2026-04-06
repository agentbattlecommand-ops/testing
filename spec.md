**Technical Specification: mini-claw**

**1. Project Name and one-line description**  
**Project Name:** mini-claw  
**Description:** A minimal, trait-based autonomous coding agent framework in Rust implementing a plan → generate → verify loop with mock/template backends and a CLI.

**2. Architecture Overview**  
**Modules & Responsibilities:**
- `core`: Defines the three core traits (`Planner`, `Generator`, `Verifier`) and data structures (`Plan`, `VerificationResult`).
- `backends`: Concrete implementations (`MockPlanner`, `TemplateGenerator`, `RustVerifier`).
- `agent`: `ClawAgent` orchestrator that composes the three phases.
- `config`: Loads `MiniClaw.toml` using serde + toml.
- `error`: Custom error type.
- `cli`: Clap command definitions and execution logic.

**Text Data Flow Diagram:**
```
User Input (task string)
        ↓
ClawAgent::run() / CLI
        ↓
Planner::plan(task) → Plan
        ↓
Generator::generate(plan) → Rust code (String)
        ↓
Verifier::verify(code) → VerificationResult
        ↓
(if success) Final code + report
(if failure) Error with diagnostics
```

**Key Abstractions:**
- All three phases are public traits with exact method signatures.
- `ClawAgent<P, G, V>` is generic over the three traits for easy extension.
- Verification uses a temporary Cargo project + `cargo check` + `cargo test`.
- Configuration selects backends via `MiniClaw.toml`.

**3. Tech Stack (exact versions)**
```toml
[package]
name = "mini-claw"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[lib]
name = "mini_claw"
path = "src/lib.rs"

[[bin]]
name = "mini-claw-cli"
path = "src/main.rs"

[dependencies]
clap = { version = "4.5", features = ["derive"] }
tokio = { version = "1.38", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
anyhow = "1.0"
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
tera = "1.19"
tempfile = "3.10"
```

**4. Module Structure (exact file paths)**
```
src/lib.rs                    — public API + re-exports + mod declarations
src/core.rs                   — traits and data structures
src/backends.rs               — MockPlanner, TemplateGenerator, RustVerifier
src/agent.rs                  — ClawAgent orchestrator
src/config.rs                 — MiniClaw.toml loading
src/error.rs                  — MiniClawError enum
src/main.rs                   — CLI entry point (binary)
tests/integration_test.rs     — integration tests
```

`src/lib.rs` MUST contain:
```rust
pub mod core;
pub mod backends;
pub mod agent;
pub mod config;
pub mod error;

pub use crate::core::{Planner, Generator, Verifier, Plan, VerificationResult};
pub use crate::agent::ClawAgent;
pub use crate::config::load_config;
pub use crate::error::MiniClawError;
```

**5. Public API — exact signatures**

```rust
// src/core.rs
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub task: String,
    pub steps: Vec<String>,
    pub estimated_complexity: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerificationResult {
    pub success: bool,
    pub messages: Vec<String>,
    pub output_path: Option<std::path::PathBuf>,
}

pub trait Planner {
    fn plan(&self, task: &str) -> anyhow::Result<Plan>;
}

pub trait Generator {
    fn generate(&self, plan: &Plan) -> anyhow::Result<String>;
}

pub trait Verifier {
    fn verify(&self, code: &str) -> anyhow::Result<VerificationResult>;
}

// src/agent.rs
pub struct ClawAgent<P: Planner, G: Generator, V: Verifier> {
    planner: P,
    generator: G,
    verifier: V,
}

impl<P: Planner, G: Generator, V: Verifier> ClawAgent<P, G, V> {
    pub fn new(planner: P, generator: G, verifier: V) -> Self;
    pub fn run(&self, task: &str) -> anyhow::Result<String>; // returns final code
}

// src/backends.rs
pub struct MockPlanner;
pub struct TemplateGenerator { tera: tera::Tera }
pub struct RustVerifier;

impl Planner for MockPlanner { ... }
impl Generator for TemplateGenerator { ... }
impl Verifier for RustVerifier { ... }
```

**6. Error Handling**
```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum MiniClawError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("Template error: {0}")]
    Template(#[from] tera::Error),
    #[error("Verification failed: {0}")]
    VerificationFailed(String),
    #[error("Syntax error: {0}")]
    SyntaxError(String),
    #[error("Backend error: {0}")]
    Backend(String),
    #[error("Empty task provided")]
    EmptyTask,
}

pub type Result<T> = std::result::Result<T, MiniClawError>;
```
All public methods on traits and `ClawAgent::run` return `anyhow::Result<T>` (with `.map_err(|e| MiniClawError::Backend(e.to_string()))?` conversion where needed).

**7. Success Criteria (concrete acceptance tests)**

1. **Full run on Fibonacci**: `mini-claw-cli run "Create a function that returns the nth Fibonacci number"` must return code containing `pub fn fibonacci(n: u32) -> u32` with correct iterative implementation, a `#[test]` function, `VerificationResult::success == true`, and the file must compile and pass `cargo test`.
2. **Plan phase**: `ClawAgent::run` with `MockPlanner` on any task produces a `Plan` with at least 3 steps and `estimated_complexity` between 1-10.
3. **Template fallback**: `TemplateGenerator` with a missing template falls back to a comment-containing wrapper and still produces valid Rust.
4. **Config driven**: `MiniClaw.toml` with `backend = "mock"` correctly constructs `ClawAgent<MockPlanner, TemplateGenerator, RustVerifier>`.
5. **CLI roundtrip**: `cargo test --test integration_test` must pass a test that executes the full loop via the library API and asserts the generated fibonacci function returns correct values (0, 1, 1, 2, 3, 5, ...).
6. **Verification success path**: `RustVerifier` creates a temporary Cargo project, writes the code to `src/lib.rs`, runs `cargo check` and `cargo test`, and returns success when both pass.

**8. Edge Cases to handle**
1. Empty or whitespace-only task → `MiniClawError::EmptyTask`.
2. Generated code with syntax errors → `VerificationResult::success = false` with error messages from `cargo check`.
3. Missing `MiniClaw.toml` → load defaults (`MockPlanner`, `TemplateGenerator`, `RustVerifier`).
4. Temporary directory creation fails (permissions) → `MiniClawError::Io`.
5. Very long task (> 10k characters) → must not panic; truncate plan steps reasonably.
6. `cargo` not present in PATH during verification → clear error message in `VerificationResult`.
7. Malformed TOML in config → `MiniClawError::Toml` with original message.

This specification is the single source of truth. The Coder MUST implement exactly the modules, traits, function signatures, error variants, and behavior described above. No additional files or renamed modules are allowed. `src/lib.rs` must declare exactly the modules listed. All structs used in tests must derive `PartialEq, Eq` where compared.