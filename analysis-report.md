# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Build a fast Rust CLI that pretty-prints JSON with syntax highlighting and --no-color flag

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
CLI tool (standalone binary, reads from stdin or file, writes to stdout)

**2. Target Language & Crates (exact versions)**  
- Rust 2021 edition, stable channel (MSRV 1.75)  
- `clap = { version = "4.5", features = ["derive", "env"] }`  
- `serde_json = "1.0"`  
- `owo-colors = "4.0"`  
- `is-terminal = "0.1"`  
- `anyhow = "1.0"` (for clean error handling)

**3. Scope Boundaries**  
**IS included:**  
- Positional argument for JSON file (optional, defaults to stdin)  
- Pretty-print with 2-space indentation  
- Syntax highlighting for JSON tokens (object keys, strings, numbers, booleans, null) using ANSI colors  
- `--no-color` flag + automatic detection via `is-terminal` (respects `NO_COLOR` env var)  
- Clear error messages and non-zero exit on invalid JSON  

**IS NOT included:**  
- JSON querying/transformation (not a jq replacement)  
- Custom themes or config files  
- Minify command  
- Output to file  
- Other input formats (only JSON)  
- Library or TUI mode  

**4. Concrete Acceptance Criteria**  
- `echo '{"foo": 42, "bar": "baz"}' | jp` produces correctly indented, syntax-highlighted JSON  
- `jp --no-color file.json` and `jp file.json | cat` produce plain text with no ANSI escape codes  
- Invalid JSON prints descriptive error to stderr and exits with code 1  
- `jp --help` displays clear usage with all flags documented  
- Binary named `jp`; runs efficiently on JSON ≥ 5 MB

**5. Assumptions**  
- Module structure: `src/main.rs` (CLI setup), `src/args.rs` (clap definitions), `src/formatter.rs` (colored pretty-printer using recursive value visitor + owo-colors)  
- 2-space indent is fixed (no config)  
- Colors use owo-colors `Style` constants (blue keys, green strings, yellow numbers, magenta bool/null)  
- No additional dependencies beyond the list above

Please confirm or modify any part of this specification before proceeding.