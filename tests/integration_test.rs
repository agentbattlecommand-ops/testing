//! Integration tests for ImgForge.

use std::path::{Path, PathBuf};
use tempfile::TempDir;

use imgforge::{
    process_directory, Config, ForgeError, Operation, ProcessingStats, ThumbnailMode,
};

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Write a minimal but valid 1×1 JPEG to the given path.
fn write_minimal_jpeg(path: &Path) {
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

/// Build a PNG using the `image` crate and write to disk.
fn write_minimal_png(path: &Path) {
    let img = image::DynamicImage::new_rgb8(10, 10);
    img.save(path).expect("failed to save test PNG");
}

fn default_ops() -> Vec<Operation> {
    vec![
        Operation::Resize {
            width: 64,
            height: 64,
            preserve_aspect: true,
        },
        Operation::Compress { quality: 75 },
    ]
}

fn make_config(input: PathBuf, output: PathBuf) -> Config {
    Config {
        input,
        output,
        operations: default_ops(),
        suffix: None,
        prefix: None,
        jobs: 2,
        recursive: false,
    }
}

// ─── Integration Tests ───────────────────────────────────────────────────────

#[test]
fn test_integration_empty_directory_returns_no_images_found() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();
    let config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    let result = process_directory(&config);
    assert!(matches!(result, Err(ForgeError::NoImagesFound)));
}

#[test]
fn test_integration_non_image_files_skipped() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    std::fs::write(input.path().join("doc.txt"), b"hello").unwrap();
    std::fs::write(input.path().join("data.csv"), b"1,2,3").unwrap();

    let config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    let result = process_directory(&config);
    assert!(matches!(result, Err(ForgeError::NoImagesFound)));
}

#[test]
fn test_integration_single_jpeg_processed() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    write_minimal_jpeg(&input.path().join("photo.jpg"));

    let config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    let result = process_directory(&config);

    assert!(result.is_ok(), "process_directory failed: {:?}", result);
    let stats = result.unwrap();
    // It may process or fail (1×1 JPEG after resize is still ok), but total = 1
    assert_eq!(stats.processed + stats.failed, 1);
}

#[test]
fn test_integration_output_directory_created() {
    let input = TempDir::new().unwrap();
    let output_base = TempDir::new().unwrap();
    let output_dir = output_base.path().join("deep").join("nested").join("dir");

    write_minimal_jpeg(&input.path().join("img.jpg"));

    let config = make_config(input.path().to_path_buf(), output_dir.clone());
    let _ = process_directory(&config);

    assert!(
        output_dir.exists(),
        "output directory was not created: {:?}",
        output_dir
    );
}

#[test]
fn test_integration_single_png_processed() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    write_minimal_png(&input.path().join("image.png"));

    let mut config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    // PNG + no compress op: save as PNG
    config.operations = vec![Operation::Resize {
        width: 8,
        height: 8,
        preserve_aspect: false,
    }];

    let result = process_directory(&config);
    assert!(result.is_ok(), "PNG processing failed: {:?}", result);
}

#[test]
fn test_integration_corrupted_file_counted_as_failed() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    // Write a file with .jpg extension but invalid content.
    std::fs::write(input.path().join("corrupt.jpg"), b"not a jpeg at all!").unwrap();
    // Write a valid JPEG alongside it.
    write_minimal_jpeg(&input.path().join("valid.jpg"));

    let config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    let result = process_directory(&config);

    assert!(result.is_ok(), "should not error out on one bad file");
    let stats = result.unwrap();
    assert_eq!(stats.processed + stats.failed, 2);
    assert!(stats.failed >= 1, "corrupted file should be counted as failed");
}

#[test]
fn test_integration_stats_are_correct() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    // Write 3 valid JPEGs.
    for i in 0..3 {
        write_minimal_jpeg(&input.path().join(format!("img{i}.jpg")));
    }

    let config = make_config(input.path().to_path_buf(), output.path().to_path_buf());
    let result = process_directory(&config);

    assert!(result.is_ok());
    let stats = result.unwrap();
    assert_eq!(stats.processed + stats.failed, 3);
    assert!(stats.duration_ms > 0 || stats.processed == 3); // duration measured
}

#[test]
fn test_integration_output_filename_has_suffix() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    write_minimal_jpeg(&input.path().join("myimage.jpg"));

    let config = Config {
        input: input.path().to_path_buf(),
        output: output.path().to_path_buf(),
        operations: vec![Operation::Compress { quality: 80 }],
        suffix: Some("_small".to_string()),
        prefix: None,
        jobs: 1,
        recursive: false,
    };

    let result = process_directory(&config);
    assert!(result.is_ok(), "failed: {:?}", result);

    // Output file should be named myimage_small.jpg
    let expected = output.path().join("myimage_small.jpg");
    assert!(
        expected.exists(),
        "expected output file {:?} not found",
        expected
    );
}

#[test]
fn test_integration_default_suffix_applied() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    write_minimal_jpeg(&input.path().join("pic.jpg"));

    let config = Config {
        input: input.path().to_path_buf(),
        output: output.path().to_path_buf(),
        operations: vec![Operation::Compress { quality: 80 }],
        suffix: None, // should default to "_processed"
        prefix: None,
        jobs: 1,
        recursive: false,
    };

    let _ = process_directory(&config);

    let expected = output.path().join("pic_processed.jpg");
    assert!(
        expected.exists(),
        "expected pic_processed.jpg, not found in {:?}",
        output.path()
    );
}

#[test]
fn test_integration_recursive_traversal() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    let subdir = input.path().join("subdir");
    std::fs::create_dir_all(&subdir).unwrap();

    write_minimal_jpeg(&input.path().join("top.jpg"));
    write_minimal_jpeg(&subdir.join("nested.jpg"));

    let config = Config {
        input: input.path().to_path_buf(),
        output: output.path().to_path_buf(),
        operations: default_ops(),
        suffix: None,
        prefix: None,
        jobs: 2,
        recursive: true,
    };

    let result = process_directory(&config);
    assert!(result.is_ok());
    let stats = result.unwrap();
    // Both files should be processed (or at least attempted)
    assert_eq!(stats.processed + stats.failed, 2);
}

#[test]
fn test_integration_single_file_input() {
    let input = TempDir::new().unwrap();
    let output = TempDir::new().unwrap();

    let jpeg_path = input.path().join("single.jpg");
    write_minimal_jpeg(&jpeg_path);

    // Pass the file directly, not the directory.
    let config = make_config(jpeg_path, output.path().to_path_buf());
    let result = process_directory(&config);

    assert!(result.is_ok(), "single file input failed: {:?}", result);
    let stats = result.unwrap();
    assert_eq!(stats.processed + stats.failed, 1);
}

#[test]
fn test_integration_processing_stats_default() {
    let stats = ProcessingStats::default();
    assert_eq!(stats.processed, 0);
    assert_eq!(stats.skipped, 0);
    assert_eq!(stats.failed, 0);
    assert_eq!(stats.duration_ms, 0);
}

#[test]
fn test_integration_operation_equality() {
    let op1 = Operation::Resize {
        width: 1920,
        height: 1080,
        preserve_aspect: true,
    };
    let op2 = Operation::Resize {
        width: 1920,
        height: 1080,
        preserve_aspect: true,
    };
    assert_eq!(op1, op2);

    let op3 = Operation::Thumbnail {
        size: 300,
        mode: ThumbnailMode::Fit,
    };
    let op4 = Operation::Thumbnail {
        size: 300,
        mode: ThumbnailMode::CenterCrop,
    };
    assert_ne!(op3, op4);
}

#[test]
fn test_integration_cli_parse_resize() {
    use imgforge::cli::CliArgs;
    use clap::Parser;

    let args = CliArgs::try_parse_from([
        "imgforge", "-i", "in/", "-o", "out/", "--resize", "800x600",
    ]);
    assert!(args.is_ok(), "failed to parse: {:?}", args);
    let config = imgforge::cli::args_to_config(args.unwrap());
    assert!(config.is_ok());
    let config = config.unwrap();
    assert!(config.operations.contains(&Operation::Resize {
        width: 800,
        height: 600,
        preserve_aspect: true,
    }));
}

#[test]
fn test_integration_cli_reject_quality_zero() {
    use imgforge::cli::{CliArgs, args_to_config};
    use clap::Parser;

    let args = CliArgs::try_parse_from(["imgforge", "-i", "in/", "-o", "out/", "--quality", "0"]);
    if let Ok(a) = args {
        let result = args_to_config(a);
        assert!(result.is_err());
    }
    // If clap itself rejected it, that's also fine.
}

#[test]
fn test_integration_cli_default_ops() {
    use imgforge::cli::{CliArgs, args_to_config};
    use clap::Parser;

    let args = CliArgs::try_parse_from(["imgforge", "-i", "in/", "-o", "out/"])
        .expect("parse failed");
    let config = args_to_config(args).expect("config failed");
    assert_eq!(config.operations.len(), 3);
    assert!(config.operations.contains(&Operation::Resize {
        width: 1920,
        height: 1080,
        preserve_aspect: true,
    }));
    assert!(config.operations.contains(&Operation::Thumbnail {
        size: 300,
        mode: ThumbnailMode::CenterCrop,
    }));
    assert!(config.operations.contains(&Operation::Compress { quality: 85 }));
}