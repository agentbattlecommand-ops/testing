//! Pure image transformation functions: resize, thumbnail, compress.

use image::{DynamicImage, GenericImageView, imageops::FilterType};
use std::io::Cursor;

use crate::types::{ForgeError, Operation, ThumbnailMode};

/// Apply a sequence of operations to an image in order.
///
/// Returns the transformed image, or a [`ForgeError`] if any operation fails.
pub fn apply_operations(
    img: DynamicImage,
    ops: &[Operation],
) -> Result<DynamicImage, ForgeError> {
    let mut current = img;
    for op in ops {
        current = match op {
            Operation::Resize {
                width,
                height,
                preserve_aspect,
            } => resize(current, *width, *height, *preserve_aspect),
            Operation::Thumbnail { size, mode } => thumbnail(current, *size, *mode),
            Operation::Compress { quality } => {
                let bytes = compress(current, *quality)?;
                image::load_from_memory(&bytes)?
            }
        };
    }
    Ok(current)
}

/// Resize an image to the target dimensions.
///
/// When `preserve_aspect` is `true`, the image is scaled to fit within
/// `width × height` without upscaling and without changing the aspect ratio.
/// When `false`, the image is resized to exactly `width × height`.
pub fn resize(img: DynamicImage, width: u32, height: u32, preserve_aspect: bool) -> DynamicImage {
    if preserve_aspect {
        let (orig_w, orig_h) = img.dimensions();

        // Never upscale when preserving aspect ratio.
        if orig_w <= width && orig_h <= height {
            return img;
        }

        let scale_w = width as f64 / orig_w as f64;
        let scale_h = height as f64 / orig_h as f64;
        let scale = scale_w.min(scale_h);

        let new_w = ((orig_w as f64 * scale).round() as u32).max(1);
        let new_h = ((orig_h as f64 * scale).round() as u32).max(1);

        img.resize(new_w, new_h, FilterType::Lanczos3)
    } else {
        img.resize_exact(width, height, FilterType::Lanczos3)
    }
}

/// Generate a square thumbnail of exactly `size × size` pixels.
///
/// [`ThumbnailMode::Fit`] scales to fill the square then crops the excess.
/// [`ThumbnailMode::CenterCrop`] crops the largest centered square from the
/// source first, then scales to the target size.
pub fn thumbnail(img: DynamicImage, size: u32, mode: ThumbnailMode) -> DynamicImage {
    match mode {
        ThumbnailMode::Fit => {
            // Scale the image to fill size×size (may upscale), then crop center.
            let (orig_w, orig_h) = img.dimensions();

            let scale_w = size as f64 / orig_w as f64;
            let scale_h = size as f64 / orig_h as f64;
            // Use the larger scale so the image covers the full square.
            let scale = scale_w.max(scale_h);

            let scaled_w = ((orig_w as f64 * scale).round() as u32).max(1);
            let scaled_h = ((orig_h as f64 * scale).round() as u32).max(1);

            let scaled = img.resize_exact(scaled_w, scaled_h, FilterType::Lanczos3);
            crop_center(scaled, size, size)
        }
        ThumbnailMode::CenterCrop => {
            let (orig_w, orig_h) = img.dimensions();
            // Crop the largest centered square first.
            let square_size = orig_w.min(orig_h);
            let cropped = crop_center(img, square_size, square_size);
            // Then resize to the target thumbnail size.
            cropped.resize_exact(size, size, FilterType::Lanczos3)
        }
    }
}

/// Crop the center of an image to exactly `crop_w × crop_h`.
fn crop_center(img: DynamicImage, crop_w: u32, crop_h: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    let x = if w > crop_w { (w - crop_w) / 2 } else { 0 };
    let y = if h > crop_h { (h - crop_h) / 2 } else { 0 };
    let actual_w = crop_w.min(w);
    let actual_h = crop_h.min(h);
    img.crop_imm(x, y, actual_w, actual_h)
}

/// Encode an image as JPEG with the given quality (1–100).
///
/// Returns the raw JPEG bytes on success.
pub fn compress(img: DynamicImage, quality: u8) -> Result<Vec<u8>, ForgeError> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Jpeg)
        .map_err(ForgeError::Image)?;
    // image crate ignores quality in write_to; use JpegEncoder directly.
    let rgb = img.to_rgb8();
    let mut out = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    encoder
        .encode_image(&rgb)
        .map_err(ForgeError::Image)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;

    // Helper: create a DynamicImage filled with a simple gradient.
    fn make_rgb(w: u32, h: u32) -> DynamicImage {
        let mut img = image::RgbImage::new(w, h);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgb([
                (x % 256) as u8,
                (y % 256) as u8,
                ((x + y) % 256) as u8,
            ]);
        }
        DynamicImage::ImageRgb8(img)
    }

    #[test]
    fn test_resize_landscape_preserve_aspect() {
        let img = DynamicImage::new_rgba8(4000, 3000);
        let out = resize(img, 1920, 1080, true);
        let (w, h) = out.dimensions();
        assert!(w <= 1920, "width {w} > 1920");
        assert!(h <= 1080, "height {h} > 1080");
        let ratio = w as f64 / h as f64;
        let expected_ratio = 4000.0_f64 / 3000.0_f64;
        assert!(
            (ratio - expected_ratio).abs() < 0.02,
            "aspect ratio {ratio} differs from {expected_ratio}"
        );
    }

    #[test]
    fn test_resize_portrait_preserve_aspect() {
        let img = DynamicImage::new_rgba8(2000, 4000);
        let out = resize(img, 1920, 1080, true);
        let (w, h) = out.dimensions();
        assert!(w <= 1920, "width {w} > 1920");
        assert!(h <= 1080, "height {h} > 1080");
        // 1:2 ratio: width * 2 ≈ height
        assert!(
            (w as f64 * 2.0 - h as f64).abs() < 2.0,
            "1:2 aspect ratio not preserved: {w}x{h}"
        );
    }

    #[test]
    fn test_resize_forced_no_preserve_aspect() {
        let img = DynamicImage::new_rgba8(4000, 3000);
        let out = resize(img, 800, 600, false);
        assert_eq!(out.dimensions(), (800, 600));
    }

    #[test]
    fn test_resize_already_smaller_preserve_aspect() {
        let img = DynamicImage::new_rgba8(100, 50);
        let out = resize(img, 1920, 1080, true);
        assert_eq!(out.dimensions(), (100, 50));
    }

    #[test]
    fn test_resize_square_image() {
        let img = DynamicImage::new_rgba8(3000, 3000);
        let out = resize(img, 1920, 1080, true);
        let (w, h) = out.dimensions();
        // scale = 1080/3000 = 0.36, so 3000*0.36 = 1080
        assert_eq!(w, 1080, "expected 1080 got {w}");
        assert_eq!(h, 1080, "expected 1080 got {h}");
    }

    #[test]
    fn test_thumbnail_fit_landscape() {
        let img = DynamicImage::new_rgba8(4000, 3000);
        let out = thumbnail(img, 300, ThumbnailMode::Fit);
        assert_eq!(out.dimensions(), (300, 300));
    }

    #[test]
    fn test_thumbnail_fit_portrait() {
        let img = DynamicImage::new_rgba8(2000, 4000);
        let out = thumbnail(img, 300, ThumbnailMode::Fit);
        assert_eq!(out.dimensions(), (300, 300));
    }

    #[test]
    fn test_thumbnail_center_crop_landscape() {
        let img = DynamicImage::new_rgba8(4000, 3000);
        let out = thumbnail(img, 300, ThumbnailMode::CenterCrop);
        assert_eq!(out.dimensions(), (300, 300));
    }

    #[test]
    fn test_thumbnail_center_crop_square() {
        let img = DynamicImage::new_rgba8(1000, 1000);
        let out = thumbnail(img, 250, ThumbnailMode::CenterCrop);
        assert_eq!(out.dimensions(), (250, 250));
    }

    #[test]
    fn test_thumbnail_small_image() {
        let img = DynamicImage::new_rgba8(50, 50);
        let out = thumbnail(img, 300, ThumbnailMode::Fit);
        assert_eq!(out.dimensions(), (300, 300));
    }

    #[test]
    fn test_compress_valid_quality() {
        let img = make_rgb(100, 100);
        let result = compress(img, 85);
        assert!(result.is_ok(), "compress returned error: {:?}", result);
        let bytes = result.unwrap();
        assert!(!bytes.is_empty());
        assert_eq!(bytes[0], 0xFF, "JPEG magic byte 0");
        assert_eq!(bytes[1], 0xD8, "JPEG magic byte 1");
    }

    #[test]
    fn test_compress_minimum_quality() {
        let img = make_rgb(100, 100);
        let bytes_low = compress(img.clone(), 1).expect("compress q=1 failed");
        let bytes_high = compress(img, 95).expect("compress q=95 failed");
        assert!(
            bytes_low.len() < bytes_high.len(),
            "low quality ({}) should be smaller than high quality ({})",
            bytes_low.len(),
            bytes_high.len()
        );
    }

    #[test]
    fn test_compress_quality_100() {
        let img = make_rgb(100, 100);
        let result = compress(img, 100);
        assert!(result.is_ok());
        let bytes = result.unwrap();
        assert_eq!(bytes[0], 0xFF);
        assert_eq!(bytes[1], 0xD8);
    }

    #[test]
    fn test_apply_operations_empty_list() {
        let img = DynamicImage::new_rgba8(500, 400);
        let result = apply_operations(img, &[]);
        assert!(result.is_ok());
        let out = result.unwrap();
        assert_eq!(out.dimensions(), (500, 400));
    }

    #[test]
    fn test_apply_operations_resize_then_thumbnail() {
        let img = DynamicImage::new_rgba8(4000, 3000);
        let ops = vec![
            Operation::Resize {
                width: 1920,
                height: 1080,
                preserve_aspect: true,
            },
            Operation::Thumbnail {
                size: 300,
                mode: ThumbnailMode::CenterCrop,
            },
        ];
        let result = apply_operations(img, &ops);
        assert!(result.is_ok(), "apply_operations failed: {:?}", result);
        let out = result.unwrap();
        assert_eq!(out.dimensions(), (300, 300));
    }

    #[test]
    fn test_apply_operations_single_resize() {
        let img = DynamicImage::new_rgba8(2000, 1000);
        let ops = vec![Operation::Resize {
            width: 800,
            height: 600,
            preserve_aspect: false,
        }];
        let result = apply_operations(img, &ops);
        assert!(result.is_ok());
        let out = result.unwrap();
        assert_eq!(out.dimensions(), (800, 600));
    }
}