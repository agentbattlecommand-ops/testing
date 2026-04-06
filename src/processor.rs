//! Directory traversal, task creation, parallel execution, and statistics.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use walkdir::WalkDir;

use crate::operations::apply_operations;
use crate::types::{Config, ForgeError, ProcessingStats};

/// Represents a single image processing task.
#[derive(PartialEq, Debug, Clone)]
pub struct ImageTask {
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub operations: Vec<crate::types::Operation>,
}

/// The set of image file extensions we support (lowercase).
const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp"];

/// Process all images in/at `config.input`, writing results to `config.output`.
///
/// Returns a [`ProcessingStats`] summary or a [`ForgeError`] on critical failure.
pub fn process_directory(config: &Config) -> Result<ProcessingStats, ForgeError> {
    let start = Instant::now();

    // Create output directory if it does not exist.
    if !config.output.exists() {
        std::fs::create_dir_all(&config.output).map_err(|e| {
            ForgeError::OutputDirCreation(format!("{}: {}", config.output.display(), e))
        })?;
    }

    // Collect all image tasks.
    let tasks = collect_tasks(config)?;

    if tasks.is_empty() {
        return Err(ForgeError::NoImagesFound);
    }

    let total = tasks.len() as u64;
    let pb = build_progress_bar(total);

    let processed = Arc::new(AtomicUsize::new(0));
    let failed = Arc::new(AtomicUsize::new(0));
    let skipped = Arc::new(AtomicUsize::new(0));

    // Configure Rayon thread pool size if jobs is specified.
    rayon::ThreadPoolBuilder::new()
        .num_threads(config.jobs)
        .build_global()
        .ok(); // It's fine if a global pool is already set.

    tasks.par_iter().for_each(|task| {
        match process_single_task(task) {
            Ok(_) => {
                processed.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => {
                eprintln!("WARN: failed to process {:?}: {}", task.input_path, e);
                failed.fetch_add(1, Ordering::Relaxed);
            }
        }
        pb.inc(1);
    });

    pb.finish_with_message("Done");

    let duration_ms = start.elapsed().as_millis();

    Ok(ProcessingStats {
        processed: processed.load(Ordering::Relaxed),
        skipped: skipped.load(Ordering::Relaxed),
        failed: failed.load(Ordering::Relaxed),
        duration_ms,
    })
}

/// Collect all [`ImageTask`]s from the input path (file or directory).
fn collect_tasks(config: &Config) -> Result<Vec<ImageTask>, ForgeError> {
    let mut tasks = Vec::new();

    if config.input.is_file() {
        if is_supported_image(&config.input) {
            let out_path = output_path_for(&config.input, &config.output, &config.suffix, &config.prefix);
            tasks.push(ImageTask {
                input_path: config.input.clone(),
                output_path: out_path,
                operations: config.operations.clone(),
            });
        }
        // Single file that isn't an image: return empty (will become NoImagesFound)
        return Ok(tasks);
    }

    // Directory traversal.
    let walker = if config.recursive {
        WalkDir::new(&config.input)
    } else {
        WalkDir::new(&config.input).max_depth(1)
    };

    for entry_result in walker {
        let entry = entry_result?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if !is_supported_image(path) {
            continue;
        }
        let out_path = output_path_for(path, &config.output, &config.suffix, &config.prefix);
        tasks.push(ImageTask {
            input_path: path.to_path_buf(),
            output_path: out_path,
            operations: config.operations.clone(),
        });
    }

    Ok(tasks)
}

/// Process a single [`ImageTask`]: load, transform, save.
fn process_single_task(task: &ImageTask) -> Result<(), ForgeError> {
    // Load image — guess format from content, not extension.
    let img = image::io::Reader::open(&task.input_path)
        .map_err(ForgeError::Io)?
        .with_guessed_format()
        .map_err(ForgeError::Io)?
        .decode()
        .map_err(ForgeError::Image)?;

    // Apply all operations.
    let result = apply_operations(img, &task.operations)?;

    // Ensure output parent directory exists.
    if let Some(parent) = task.output_path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(ForgeError::Io)?;
        }
    }

    // Save result. If the last operation is Compress, we already have JPEG bytes;
    // otherwise save in the detected format.
    let has_compress = task
        .operations
        .iter()
        .any(|op| matches!(op, crate::types::Operation::Compress { .. }));

    if has_compress {
        // Re-encode as JPEG using the quality from the last Compress operation.
        let quality = task.operations.iter().rev().find_map(|op| {
            if let crate::types::Operation::Compress { quality } = op {
                Some(*quality)
            } else {
                None
            }
        }).unwrap_or(85);
        let bytes = crate::operations::compress(result, quality)?;
        // Force .jpg extension.
        let out_path = task.output_path.with_extension("jpg");
        std::fs::write(&out_path, &bytes).map_err(ForgeError::Io)?;
    } else {
        result.save(&task.output_path).map_err(ForgeError::Image)?;
    }

    Ok(())
}

/// Derive the output file path for a given input path.
///
/// Output filename format: `{prefix}{stem}{suffix}.{ext}`.
/// If no suffix is provided, `_processed` is used.
fn output_path_for(
    input: &Path,
    output_dir: &Path,
    suffix: &Option<String>,
    prefix: &Option<String>,
) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let ext = input
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("jpg");

    let suffix_str = suffix.as_deref().unwrap_or("_processed");
    let prefix_str = prefix.as_deref().unwrap_or("");

    let filename = format!("{}{}{}.{}", prefix_str, stem, suffix_str, ext);
    output_dir.join(filename)
}

/// Check whether a file path has a supported image extension.
fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// Build and configure the progress bar.
fn build_progress_bar(total: u64) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
        )
        .unwrap_or_else(|_| ProgressStyle::default_bar())
        .progress_chars("#>-"),
    );
    pb
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Operation, ThumbnailMode};
    use std::io::Write;
    use tempfile::TempDir;

    /// Build a minimal Config for testing.
    fn test_config(input: PathBuf, output: PathBuf) -> Config {
        Config {
            input,
            output,
            operations: vec![
                Operation::Resize {
                    width: 64,
                    height: 64,
                    preserve_aspect: true,
                },
                Operation::Compress { quality: 75 },
            ],
            suffix: None,
            prefix: None,
            jobs: 2,
            recursive: false,
        }
    }

    /// Write a minimal valid JPEG (3×3 white pixels) to disk.
    fn write_minimal_jpeg(path: &Path) {
        // A known-good minimal JPEG file for a 1x1 white pixel.
        let jpeg_bytes: &[u8] = &[
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01,
            0x01, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xDB, 0x00, 0x43,
            0x00, 0x08, 0x06, 0x06, 0x07, 0x06, 0x05, 0x08, 0x07, 0x07, 0x07, 0x09,
            0x09, 0x08, 0x0A, 0x0C, 0x14, 0x0D, 0x0C, 0x0B, 0x0B, 0x0C, 0x19, 0x12,
            0x13, 0x0F, 0x14, 0x1D, 0x1A, 0x1F, 0x1E, 0x1D, 0x1A, 0x1C, 0x1C, 0x20,
            0x24, 0x2E, 0x27, 0x20, 0x22, 0x2C, 0x23, 0x1C, 0x1C, 0x28, 0x37, 0x29,
            0x2C, 0x30, 0x31, 0x34, 0x34, 0x34, 0x1F, 0x27, 0x39, 0x3D, 0x38, 0x32,
            0x3C, 0x2E, 0x33, 0x34, 0x32, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x01,
            0x00, 0x01, 0x01, 0x01, 0x11, 0x00, 0xFF, 0xC4, 0x00, 0x1F, 0x00, 0x00,
            0x01, 0x05, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
            0x09, 0x0A, 0x0B, 0xFF, 0xC4, 0x00, 0xB5, 0x10, 0x00, 0x02, 0x01, 0x03,
            0x03, 0x02, 0x04, 0x03, 0x05, 0x05, 0x04, 0x04, 0x00, 0x00, 0x01, 0x7D,
            0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06,
            0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xA1, 0x08,
            0x23, 0x42, 0xB1, 0xC1, 0x15, 0x52, 0xD1, 0xF0, 0x24, 0x33, 0x62, 0x72,
            0x82, 0x09, 0x0A, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x25, 0x26, 0x27, 0x28,
            0x29, 0x2A, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45,
            0x46, 0x47, 0x48, 0x49, 0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59,
            0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x73, 0x74, 0x75,
            0x76, 0x77, 0x78, 0x79, 0x7A, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
            0x8A, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4,
            0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7,
            0xB8, 0xB9, 0xBA, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA,
            0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xE1, 0xE2, 0xE3,
            0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5,
            0xF6, 0xF7, 0xF8, 0xF9, 0xFA, 0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00,
            0x00, 0x3F, 0x00, 0xFB, 0xD5, 0xFF, 0xD9,
        ];
        std::fs::write(path, jpeg_bytes).expect("failed to write test JPEG");
    }

    #[test]
    fn test_process_directory_empty_dir() {
        let input_dir = TempDir::new().unwrap();
        let output_dir = TempDir::new().unwrap();
        let config = test_config(input_dir.path().to_path_buf(), output_dir.path().to_path_buf());
        let result = process_directory(&config);
        assert!(matches!(result, Err(ForgeError::NoImagesFound)));
    }

    #[test]
    fn test_process_directory_no_matching_extensions() {
        let input_dir = TempDir::new().unwrap();
        let output_dir = TempDir::new().unwrap();

        std::fs::write(input_dir.path().join("readme.txt"), b"hello").unwrap();
        std::fs::write(input_dir.path().join("data.csv"), b"a,b").unwrap();
        std::fs::write(input_dir.path().join("notes.md"), b"# notes").unwrap();

        let config = test_config(input_dir.path().to_path_buf(), output_dir.path().to_path_buf());
        let result = process_directory(&config);
        assert!(matches!(result, Err(ForgeError::NoImagesFound)));
    }

    #[test]
    fn test_process_directory_creates_output_dir() {
        let input_dir = TempDir::new().unwrap();
        let output_base = TempDir::new().unwrap();
        let output_dir = output_base.path().join("nonexistent").join("subdir");

        write_minimal_jpeg(&input_dir.path().join("test.jpg"));

        let config = test_config(input_dir.path().to_path_buf(), output_dir.clone());
        let result = process_directory(&config);

        assert!(result.is_ok(), "process_directory failed: {:?}", result);
        assert!(
            std::fs::metadata(&output_dir).is_ok(),
            "output dir was not created"
        );
        let stats = result.unwrap();
        assert!(stats.processed >= 1);
    }

    #[test]
    fn test_process_directory_single_jpeg() {
        let input_dir = TempDir::new().unwrap();
        let output_dir = TempDir::new().unwrap();

        write_minimal_jpeg(&input_dir.path().join("photo.jpg"));

        let config = test_config(input_dir.path().to_path_buf(), output_dir.path().to_path_buf());
        let result = process_directory(&config);

        assert!(result.is_ok(), "failed: {:?}", result);
        let stats = result.unwrap();
        assert_eq!(stats.processed + stats.failed, 1);
    }

    #[test]
    fn test_output_path_for_default_suffix() {
        let input = Path::new("/tmp/foo/image.jpg");
        let output_dir = Path::new("/tmp/out");
        let out = output_path_for(input, output_dir, &None, &None);
        assert_eq!(out, PathBuf::from("/tmp/out/image_processed.jpg"));
    }

    #[test]
    fn test_output_path_for_custom_suffix() {
        let input = Path::new("/tmp/photo.png");
        let output_dir = Path::new("/out");
        let out = output_path_for(input, output_dir, &Some("_thumb".to_string()), &None);
        assert_eq!(out, PathBuf::from("/out/photo_thumb.png"));
    }

    #[test]
    fn test_is_supported_image() {
        assert!(is_supported_image(Path::new("test.jpg")));
        assert!(is_supported_image(Path::new("test.JPEG")));
        assert!(is_supported_image(Path::new("test.PNG")));
        assert!(is_supported_image(Path::new("test.webp")));
        assert!(!is_supported_image(Path::new("test.txt")));
        assert!(!is_supported_image(Path::new("test.gif")));
        assert!(!is_supported_image(Path::new("noextension")));
    }
}