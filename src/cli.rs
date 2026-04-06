//! CLI argument parsing and validation for ImgForge.

use clap::Parser;
use std::path::PathBuf;

use crate::types::{Config, ForgeError, Operation, ThumbnailMode};

/// High-performance parallel batch image processor.
#[derive(Debug, Parser)]
#[command(name = "imgforge", author, version, about)]
pub struct CliArgs {
    /// Input image file or directory.
    #[arg(short = 'i', long = "input", value_name = "PATH")]
    pub input: PathBuf,

    /// Output directory.
    #[arg(short = 'o', long = "output", value_name = "PATH")]
    pub output: PathBuf,

    /// Resize to WxH (e.g. 1920x1080). Preserves aspect ratio by default.
    #[arg(long = "resize", value_name = "WxH")]
    pub resize: Option<String>,

    /// Generate a square thumbnail of the given side length (e.g. 300).
    #[arg(long = "thumb", value_name = "N")]
    pub thumb: Option<u32>,

    /// JPEG compression quality (1–100).
    #[arg(long = "quality", value_name = "N")]
    pub quality: Option<u8>,

    /// Optional filename suffix (default: `_processed`).
    #[arg(long = "suffix", value_name = "SUFFIX")]
    pub suffix: Option<String>,

    /// Optional filename prefix.
    #[arg(long = "prefix", value_name = "PREFIX")]
    pub prefix: Option<String>,

    /// Number of parallel jobs (default: available parallelism).
    #[arg(long = "jobs", value_name = "N")]
    pub jobs: Option<usize>,

    /// Traverse input directory recursively.
    #[arg(long = "recursive", default_value_t = false)]
    pub recursive: bool,
}

/// Parse command-line arguments and convert to a validated [`Config`].
///
/// Returns [`ForgeError::InvalidArgument`] if any argument fails validation.
pub fn parse() -> Result<Config, ForgeError> {
    let args = CliArgs::parse();
    args_to_config(args)
}

/// Convert [`CliArgs`] to a validated [`Config`].
///
/// Separated from [`parse`] to allow testing without touching the real argv.
pub fn args_to_config(args: CliArgs) -> Result<Config, ForgeError> {
    // Validate and collect operations.
    let mut operations: Vec<Operation> = Vec::new();
    let mut has_explicit_ops = false;

    if let Some(ref resize_str) = args.resize {
        has_explicit_ops = true;
        let (w, h) = parse_dimensions(resize_str)?;
        operations.push(Operation::Resize {
            width: w,
            height: h,
            preserve_aspect: true,
        });
    }

    if let Some(thumb_size) = args.thumb {
        has_explicit_ops = true;
        if thumb_size == 0 {
            return Err(ForgeError::InvalidArgument(
                "thumbnail size must be > 0".to_string(),
            ));
        }
        operations.push(Operation::Thumbnail {
            size: thumb_size,
            mode: ThumbnailMode::CenterCrop,
        });
    }

    if let Some(quality) = args.quality {
        has_explicit_ops = true;
        if quality == 0 || quality > 100 {
            return Err(ForgeError::InvalidArgument(
                "quality must be between 1 and 100".to_string(),
            ));
        }
        operations.push(Operation::Compress { quality });
    }

    // Default operations when no flags provided.
    if !has_explicit_ops {
        operations.push(Operation::Resize {
            width: 1920,
            height: 1080,
            preserve_aspect: true,
        });
        operations.push(Operation::Thumbnail {
            size: 300,
            mode: ThumbnailMode::CenterCrop,
        });
        operations.push(Operation::Compress { quality: 85 });
    }

    let jobs = args.jobs.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    });

    Ok(Config {
        input: args.input,
        output: args.output,
        operations,
        suffix: args.suffix,
        prefix: args.prefix,
        jobs,
        recursive: args.recursive,
    })
}

/// Parse a dimension string in the form `WxH` or `WXH`.
fn parse_dimensions(s: &str) -> Result<(u32, u32), ForgeError> {
    let lower = s.to_lowercase();
    let parts: Vec<&str> = lower.splitn(2, 'x').collect();
    if parts.len() != 2 {
        return Err(ForgeError::InvalidArgument(format!(
            "invalid dimensions '{}': expected WxH format",
            s
        )));
    }
    let w: u32 = parts[0].trim().parse().map_err(|_| {
        ForgeError::InvalidArgument(format!("invalid width in '{}'", s))
    })?;
    let h: u32 = parts[1].trim().parse().map_err(|_| {
        ForgeError::InvalidArgument(format!("invalid height in '{}'", s))
    })?;
    if w == 0 || h == 0 {
        return Err(ForgeError::InvalidArgument(format!(
            "dimensions must be > 0, got {}x{}",
            w, h
        )));
    }
    Ok((w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Config, ForgeError> {
        let cli = CliArgs::try_parse_from(args).map_err(|e| {
            ForgeError::InvalidArgument(e.to_string())
        })?;
        args_to_config(cli)
    }

    #[test]
    fn test_cli_parse_resize_flag() {
        let config = parse_args(&[
            "imgforge", "-i", "input/", "-o", "output/", "--resize", "1920x1080",
        ])
        .expect("parse failed");
        assert_eq!(config.input, PathBuf::from("input/"));
        assert_eq!(config.output, PathBuf::from("output/"));
        assert_eq!(config.operations.len(), 1);
        assert_eq!(
            config.operations[0],
            Operation::Resize {
                width: 1920,
                height: 1080,
                preserve_aspect: true,
            }
        );
    }

    #[test]
    fn test_cli_parse_thumbnail_flag() {
        let config = parse_args(&[
            "imgforge", "-i", "photo.jpg", "-o", "out/", "--thumb", "300",
        ])
        .expect("parse failed");
        assert!(config.operations.contains(&Operation::Thumbnail {
            size: 300,
            mode: ThumbnailMode::CenterCrop,
        }));
    }

    #[test]
    fn test_cli_parse_quality_flag() {
        let config = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--quality", "75",
        ])
        .expect("parse failed");
        assert!(config.operations.contains(&Operation::Compress { quality: 75 }));
    }

    #[test]
    fn test_cli_parse_all_flags_combined() {
        let config = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/",
            "--resize", "800x600",
            "--thumb", "150",
            "--quality", "90",
            "--jobs", "4",
        ])
        .expect("parse failed");
        assert_eq!(config.operations.len(), 3);
        assert_eq!(config.jobs, 4);
        assert!(config.operations.contains(&Operation::Resize {
            width: 800,
            height: 600,
            preserve_aspect: true,
        }));
        assert!(config.operations.contains(&Operation::Thumbnail {
            size: 150,
            mode: ThumbnailMode::CenterCrop,
        }));
        assert!(config.operations.contains(&Operation::Compress { quality: 90 }));
    }

    #[test]
    fn test_cli_default_operations_when_no_flags() {
        let config = parse_args(&["imgforge", "-i", "in/", "-o", "out/"])
            .expect("parse failed");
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

    #[test]
    fn test_cli_reject_quality_zero() {
        let result = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--quality", "0",
        ]);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("quality") || msg.contains("1") || msg.contains("100"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn test_cli_reject_quality_above_100() {
        let result = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--quality", "101",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_reject_resize_zero_dimension() {
        let result = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--resize", "0x1080",
        ]);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("0") || msg.contains("dimension") || msg.contains("invalid"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn test_cli_reject_resize_both_zero() {
        let result = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--resize", "0x0",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_reject_thumb_zero() {
        let result = parse_args(&[
            "imgforge", "-i", "in/", "-o", "out/", "--thumb", "0",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_missing_input() {
        let result = CliArgs::try_parse_from(["imgforge", "-o", "out/"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_missing_output() {
        let result = CliArgs::try_parse_from(["imgforge", "-i", "in/"]);
        assert!(result.is_err());
    }
}