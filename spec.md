**ImgForge Technical Specification**

**1. Project Name and Description**  
**Project Name:** `imgforge`  
**Description:** High-performance Rust CLI for parallel batch processing of JPEG/PNG/WebP images with resize, thumbnail, and JPEG compression using Rayon.

**2. Architecture Overview**

**Modules & Responsibilities:**
- `src/lib.rs` — Public re-exports and crate-level documentation
- `src/main.rs` — Binary entry point, calls CLI parser and processor
- `src/cli.rs` — Clap argument definition and validation
- `src/types.rs` — All public types, config structs, enums, and custom error
- `src/operations.rs` — Pure image transformation functions (resize, thumbnail, compress)
- `src/processor.rs` — Directory traversal, task creation, Rayon parallel execution, progress reporting, and statistics

**Data Flow (Text Diagram):**
```
main.rs
  ↓
cli::parse() → types::Config
  ↓
processor::process_directory(config)
  ↓
walkdir → filter by extension → Vec<ImageTask>
  ↓ (rayon::ParallelIterator)
  ├─→ load image (with orientation correction)
  ├─→ operations::apply_operations() 
  └─→ save to output dir with optional prefix/suffix
  ↓
indicatif ProgressBar + Final ProcessingStats
```

**Key Abstractions:**
- `Config` — complete validated configuration
- `Operation` enum — represents one transformation
- `ImageTask` — input path + output path + list of operations
- `ProcessingStats` — processed, skipped, failed counts + duration
- `ForgeError` — custom error type

**3. Tech Stack (exact versions & features)**

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
rayon = "1.10"
image = { version = "0.25", features = ["jpeg", "png", "webp"] }
anyhow = "1.0"
thiserror = "1.0"
indicatif = "0.17"
walkdir = "2.5"

[dev-dependencies]
tempfile = "3.10"
```

**4. Module Structure (exact file paths)**

```
src/
├── lib.rs
├── main.rs
├── cli.rs
├── types.rs
├── operations.rs
├── processor.rs
tests/
└── integration_test.rs
```

`src/lib.rs` MUST contain:
```rust
pub mod cli;
pub mod types;
pub mod operations;
pub mod processor;

pub use crate::types::{Config, Operation, ThumbnailMode, ForgeError, ProcessingStats};
pub use crate::processor::process_directory;
```

**5. Public API (exact signatures)**

**In `src/types.rs`:**
```rust
#[derive(Debug, Clone)]
pub struct Config {
    pub input: PathBuf,
    pub output: PathBuf,
    pub operations: Vec<Operation>,
    pub suffix: Option<String>,
    pub prefix: Option<String>,
    pub jobs: usize,
    pub recursive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    Resize { width: u32, height: u32, preserve_aspect: bool },
    Thumbnail { size: u32, mode: ThumbnailMode },
    Compress { quality: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThumbnailMode {
    Fit,      // resize then crop to square
    CenterCrop,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessingStats {
    pub processed: usize,
    pub skipped: usize,
    pub failed: usize,
    pub duration_ms: u128,
}

#[derive(Debug, thiserror::Error)]
pub enum ForgeError { ... } // see section 6
```

**In `src/operations.rs`:**
```rust
pub fn apply_operations(img: DynamicImage, ops: &[Operation]) -> Result<DynamicImage, ForgeError>;
pub fn resize(img: DynamicImage, width: u32, height: u32, preserve_aspect: bool) -> DynamicImage;
pub fn thumbnail(img: DynamicImage, size: u32, mode: ThumbnailMode) -> DynamicImage;
pub fn compress(img: DynamicImage, quality: u8) -> Result<Vec<u8>, ForgeError>;
```

**In `src/processor.rs`:**
```rust
pub fn process_directory(config: &Config) -> Result<ProcessingStats, ForgeError>;
```

**In `src/cli.rs`:**
```rust
#[derive(Parser)]
pub struct CliArgs { ... }

pub fn parse() -> Result<Config, ForgeError>;
```

**6. Error Handling**

All public functions in `processor` and `operations` return `Result<T, ForgeError>`.

**Exact `ForgeError` variants in `types.rs`:**
```rust
#[derive(Debug, thiserror::Error)]
pub enum ForgeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Walkdir error: {0}")]
    WalkDir(#[from] walkdir::Error),
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),
    #[error("No images found in input path")]
    NoImagesFound,
    #[error("Failed to create output directory: {0}")]
    OutputDirCreation(String),
}
```

`main.rs` converts `ForgeError` to `anyhow::Result` only at the top level for clean exit codes.

**7. Success Criteria (Concrete Acceptance Tests)**

1. **Single file resize**: `imgforge -i test.jpg -o out/ --resize 1920x1080` produces `out/test.jpg` with width ≤ 1920, height ≤ 1080, aspect ratio preserved, JPEG quality 85.
2. **Thumbnail generation**: `imgforge -i test.png -o out/ --thumb 300` produces `out/test_thumb.png` exactly 300x300 using CenterCrop mode.
3. **Batch processing**: Running on directory with 100 JPEGs completes with correct `ProcessingStats` and visible progress bar.
4. **Default behavior**: No operation flags → applies resize(1920x1080, preserve), thumbnail(300, CenterCrop), quality 85.
5. **Parallel performance**: 1000 JPEGs (avg 4MB) processed in <25s on 16-core machine (verified via integration test with `rayon::current_num_threads()`).
6. **EXIF orientation**: Image with EXIF rotation 90° is correctly rotated before processing.

All structs used in tests (`Config`, `Operation`, `ProcessingStats`) derive `PartialEq, Eq`.

**8. Edge Cases to Handle**

1. **Corrupted image**: Must be counted in `stats.failed`, logged, and not halt processing.
2. **Non-image files**: Files without `.jpg/.jpeg/.png/.webp` (case-insensitive) must be skipped silently.
3. **Zero-byte or unreadable files**: Gracefully skipped with warning.
4. **Output directory does not exist**: Must be created recursively.
5. **Input is a single file vs directory**: Both must work; `--recursive` only affects directories.
6. **Invalid dimensions** (`--resize 0x0` or `--thumb 0`): CLI must reject with `InvalidArgument`.
7. **Quality out of range**: `--quality 0` or `101` must be rejected during parsing.
8. **Permission errors**: Must convert to `ForgeError::Io` and exit with code 1 only on critical failures.

**Additional Non-Negotiable Requirements:**
- All image loading must use `image::io::Reader::open().with_guessed_format()?.decode()` to properly handle EXIF orientation.
- Progress bar must be updated using `indicatif::ProgressBar::new()` with `ParallelIterator`.
- Output filenames: `{prefix}{stem}{suffix}.{ext}` (suffix defaults to `_processed` if not specified).
- Project must compile with `cargo check` and pass all unit + integration tests.

This document is the **single source of truth**. The Coder must implement the codebase exactly as specified. No additional modules or files may be created beyond those listed.