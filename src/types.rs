//! Core types, configuration structs, enums, and error definitions for ImgForge.

use std::path::PathBuf;
use thiserror::Error;

/// Complete validated configuration for an ImgForge run.
#[derive(PartialEq, Debug, Clone)]
pub struct Config {
    /// Input file or directory path.
    pub input: PathBuf,
    /// Output directory path.
    pub output: PathBuf,
    /// List of image operations to apply in order.
    pub operations: Vec<Operation>,
    /// Optional suffix appended to output filename stem.
    pub suffix: Option<String>,
    /// Optional prefix prepended to output filename stem.
    pub prefix: Option<String>,
    /// Number of parallel worker threads.
    pub jobs: usize,
    /// Whether to traverse input directory recursively.
    pub recursive: bool,
}

/// A single image transformation operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// Resize the image to the given dimensions.
    Resize {
        width: u32,
        height: u32,
        /// When true, preserve the original aspect ratio (no upscaling).
        preserve_aspect: bool,
    },
    /// Generate a square thumbnail.
    Thumbnail {
        /// Side length of the square thumbnail in pixels.
        size: u32,
        /// How to handle non-square source images.
        mode: ThumbnailMode,
    },
    /// Encode as JPEG with the given quality (1–100).
    Compress {
        quality: u8,
    },
}

/// Strategy for producing a square thumbnail from a non-square image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumbnailMode {
    /// Resize to fit within the square, then pad/crop to exact size.
    Fit,
    /// Crop the center square from the source, then resize.
    CenterCrop,
}

/// Accumulated statistics for a processing run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessingStats {
    /// Number of images successfully processed.
    pub processed: usize,
    /// Number of files skipped (non-image, unreadable, etc.).
    pub skipped: usize,
    /// Number of images that failed processing.
    pub failed: usize,
    /// Total wall-clock duration of the run in milliseconds.
    pub duration_ms: u128,
}

/// All errors that can occur during an ImgForge operation.
#[derive(Debug, Error)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_resize_equality() {
        let a = Operation::Resize {
            width: 1920,
            height: 1080,
            preserve_aspect: true,
        };
        let b = Operation::Resize {
            width: 1920,
            height: 1080,
            preserve_aspect: true,
        };
        assert_eq!(a, b);

        let c = Operation::Resize {
            width: 800,
            height: 600,
            preserve_aspect: false,
        };
        assert_ne!(a, c);
    }

    #[test]
    fn test_operation_thumbnail_equality() {
        let fit = Operation::Thumbnail {
            size: 300,
            mode: ThumbnailMode::Fit,
        };
        let crop = Operation::Thumbnail {
            size: 300,
            mode: ThumbnailMode::CenterCrop,
        };
        assert_ne!(fit, crop);

        let crop2 = Operation::Thumbnail {
            size: 300,
            mode: ThumbnailMode::CenterCrop,
        };
        assert_eq!(crop, crop2);
    }

    #[test]
    fn test_processing_stats_default() {
        let stats = ProcessingStats::default();
        assert_eq!(stats.processed, 0);
        assert_eq!(stats.skipped, 0);
        assert_eq!(stats.failed, 0);
        assert_eq!(stats.duration_ms, 0);
    }

    #[test]
    fn test_forge_error_display_io() {
        let err = ForgeError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "file gone",
        ));
        let msg = err.to_string();
        assert!(msg.contains("IO error"), "Expected 'IO error' in: {msg}");
        assert!(msg.contains("file gone"), "Expected 'file gone' in: {msg}");
    }

    #[test]
    fn test_forge_error_display_invalid_argument() {
        let err = ForgeError::InvalidArgument("width must be > 0".to_string());
        assert_eq!(err.to_string(), "Invalid argument: width must be > 0");
    }

    #[test]
    fn test_forge_error_display_no_images_found() {
        let err = ForgeError::NoImagesFound;
        assert_eq!(err.to_string(), "No images found in input path");
    }

    #[test]
    fn test_forge_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        let forge_err = ForgeError::from(io_err);
        assert!(matches!(forge_err, ForgeError::Io(_)));
        assert!(forge_err.to_string().contains("denied"));
    }

    #[test]
    fn test_forge_error_from_image_error() {
        let result = image::load_from_memory(&[]);
        let image_err = result.unwrap_err();
        let forge_err = ForgeError::from(image_err);
        assert!(matches!(forge_err, ForgeError::Image(_)));
    }
}