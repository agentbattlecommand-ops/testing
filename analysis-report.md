# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Create a high-performance Rust CLI that processes images in parallel (resize, compress, thumbnail) using rayon

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
A command-line interface (CLI) tool. Single binary (`imgforge`) that supports both single-file and directory-based batch processing.

**2. Target Language & Key Crates (with versions)**  
- Rust 2021 edition (stable channel)  
- `clap = "4.5"` (derive API)  
- `rayon = "1.10"` (parallel processing)  
- `image = "0.25"` (core image operations)  
- `anyhow = "1.0"` + `thiserror = "1.0"` (error handling)  
- `indicatif = "0.17"` (progress bar)  
- `walkdir = "2.5"` (directory traversal)

**3. Scope Boundaries**

**In Scope:**
- JPEG, PNG, and WebP input formats
- Three operations: resize (with aspect-ratio preservation or forced), thumbnail generation (centered crop or fit), JPEG compression (quality level)
- Parallel processing of all images using Rayon
- Recursive directory scanning with glob-style extension filter
- Output to target directory with optional filename suffix/prefix

**Out of Scope:**
- Video, GIF, or RAW formats
- GPU acceleration, TUI, REST API, or library mode
- Complex filters, color correction, or watermarking
- Live preview or interactive mode

**4. Concrete Acceptance Criteria**
- CLI must accept `--input/-i`, `--output/-o`, `--resize WxH`, `--thumb NxN`, `--quality 1-100`, `--jobs` (default = `available_parallelism()`)
- Must process 1000 JPEGs (avg 4MB) in <25 seconds on a 16-core machine using Rayon, with visible progress bar
- Output images must be correctly resized/thumbnail-compressed with proper EXIF orientation handling and no corruption
- Must skip corrupted files gracefully, print summary statistics, and exit with code 0 unless critical failure occurs
- Project must contain clean module structure: `src/main.rs`, `src/cli.rs`, `src/processor.rs`, `src/operations.rs`, `src/types.rs` with full unit tests for core operations

**5. Explicit Assumptions**
- Default behavior when no operation flags given: resize to 1920x1080 (keep aspect), generate 300x300 thumbnail, JPEG quality 85
- Users will build with Rust 1.75+
- Input images are ≤ 100 MB each and output directory is writable
- No requirement to preserve non-orientation EXIF metadata

This specification is now unambiguous and ready for confirmation.