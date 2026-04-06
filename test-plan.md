

# ImgForge Test Specification

## Complete Test Plan — The Contract

---

## UNIT TESTS — `src/types.rs`

### Test 1: `test_operation_resize_equality`
- **Setup:** Create two `Operation::Resize { width: 1920, height: 1080, preserve_aspect: true }` values.
- **Action:** Compare with `==`.
- **Assertion:** They are equal. Also verify a third `Operation::Resize { width: 800, height: 600, preserve_aspect: false }` is NOT equal to the first.

### Test 2: `test_operation_thumbnail_equality`
- **Setup:** Create `Operation::Thumbnail { size: 300, mode: ThumbnailMode::Fit }` and `Operation::Thumbnail { size: 300, mode: ThumbnailMode::CenterCrop }`.
- **Action:** Compare with `==`.
- **Assertion:** They are NOT equal. Two identical `CenterCrop` variants ARE equal.

### Test 3: `test_processing_stats_default`
- **Setup:** Call `ProcessingStats::default()`.
- **Action:** Inspect all fields.
- **Assertion:** `processed == 0`, `skipped == 0`, `failed == 0`, `duration_ms == 0`.

### Test 4: `test_forge_error_display_io`
- **Setup:** Create `ForgeError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "file gone"))`.
- **Action:** Call `.to_string()`.
- **Assertion:** Result contains `"IO error"` and `"file gone"`.

### Test 5: `test_forge_error_display_invalid_argument`
- **Setup:** Create `ForgeError::InvalidArgument("width must be > 0".to_string())`.
- **Action:** Call `.to_string()`.
- **Assertion:** Result equals `"Invalid argument: width must be > 0"`.

### Test 6: `test_forge_error_display_no_images_found`
- **Setup:** Create `ForgeError::NoImagesFound`.
- **Action:** Call `.to_string()`.
- **Assertion:** Result equals `"No images found in input path"`.

### Test 7: `test_forge_error_from_io_error`
- **Setup:** Create `std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied")`.
- **Action:** Convert via `ForgeError::from(io_err)`.
- **Assertion:** Resulting variant matches `ForgeError::Io(_)` and `.to_string()` contains `"denied"`.

### Test 8: `test_forge_error_from_image_error`
- **Setup:** Attempt to decode a 0-byte buffer using `image::load_from_memory(&[])` to produce an `image::ImageError`.
- **Action:** Convert via `ForgeError::from(image_err)`.
- **Assertion:** Resulting variant matches `ForgeError::Image(_)`.

---

## UNIT TESTS — `src/operations.rs`

### Test 9: `test_resize_landscape_preserve_aspect`
- **Setup:** Create a `DynamicImage::new_rgba8(4000, 3000)` (4:3 landscape).
- **Action:** Call `resize(img, 1920, 1080, true)`.
- **Assertion:** Output width is `1440` and height is `1080` (aspect ratio preserved, fitted within 1920×1080 — the limiting dimension is height: 3000→1080 means scale factor 0.36, so 4000×0.36=1440). Alternatively, if the implementation uses `resize_to_fill` semantics with `nfit`: width ≤ 1920 AND height ≤ 1080, AND the original 4:3 aspect ratio is preserved (width as f64 / height as f64 - 4.0/3.0).abs() < 0.01.

### Test 10: `test_resize_portrait_preserve_aspect`
- **Setup:** Create `DynamicImage::new_rgba8(2000, 4000)` (1:2 portrait).
- **Action:** Call `resize(img, 1920, 1080, true)`.
- **Assertion:** Output height ≤ 1080, output width ≤ 1920. Width should be 540 and height 1080 (scale factor = 1080/4000 = 0.27, 2000×0.27=540). Aspect ratio 1:2 preserved: `(width as f64 * 2.0 - height as f64).abs() < 2.0`.

### Test 11: `test_resize_forced_no_preserve_aspect`
- **Setup:** Create `DynamicImage::new_rgba8(4000, 3000)`.
- **Action:** Call `resize(img, 800, 600, false)`.
- **Assertion:** Output dimensions are exactly `800 × 600`.

### Test 12: `test_resize_already_smaller_preserve_aspect`
- **Setup:** Create `DynamicImage::new_rgba8(100, 50)`.
- **Action:** Call `resize(img, 1920, 1080, true)`.
- **Assertion:** Output dimensions are `100 × 50` (image should NOT be upscaled when preserving aspect), OR if the implementation does upscale, dimensions must satisfy aspect ratio preservation and be ≤ 1920×1080. **Decision for coder:** images smaller than target MUST NOT be upscaled when `preserve_aspect: true`. Output is `100 × 50`.

### Test 13: `test_resize_square_image`
- **Setup:** Create `DynamicImage::new_rgba8(3000, 3000)`.
- **Action:** Call `resize(img, 1920, 1080, true)`.
- **Assertion:** Output is `1080 × 1080` (height is limiting, scale = 0.36, 3000×0.36=1080).

### Test 14: `test_thumbnail_fit_landscape`
- **Setup:** Create `DynamicImage::new_rgba8(4000, 3000)`.
- **Action:** Call `thumbnail(img, 300, ThumbnailMode::Fit)`.
- **Assertion:** Output dimensions are exactly `300 × 300`.

### Test 15: `test_thumbnail_fit_portrait`
- **Setup:** Create `DynamicImage::new_rgba8(2000, 4000)`.
- **Action:** Call `thumbnail(img, 300, ThumbnailMode::Fit)`.
- **Assertion:** Output dimensions are exactly `300 × 300`.

### Test 16: `test_thumbnail_center_crop_landscape`
- **Setup:** Create `DynamicImage::new_rgba8(4000, 3000)`.
- **Action:** Call `thumbnail(img, 300, ThumbnailMode::CenterCrop)`.
- **Assertion:** Output dimensions are exactly `300 × 300`.

### Test 17: `test_thumbnail_center_crop_square`
- **Setup:** Create `DynamicImage::new_rgba8(1000, 1000)`.
- **Action:** Call `thumbnail(img, 250, ThumbnailMode::CenterCrop)`.
- **Assertion:** Output dimensions are exactly `250 × 250`.

### Test 18: `test_thumbnail_small_image`
- **Setup:** Create `DynamicImage::new_rgba8(50, 50)`.
- **Action:** Call `thumbnail(img, 300, ThumbnailMode::Fit)`.
- **Assertion:** Output dimensions are exactly `300 × 300` (thumbnails always produce the exact requested size, even if upscaling is needed).

### Test 19: `test_compress_valid_quality`
- **Setup:** Create `DynamicImage::new_rgb8(100, 100)`. Fill with non-uniform pixel data (e.g., gradient or checkerboard) to ensure a meaningful JPEG.
- **Action:** Call `compress(img, 85)`.
- **Assertion:** Returns `Ok(bytes)` where `bytes.len() > 0`. The bytes must be a valid JPEG: `bytes[0] == 0xFF && bytes[1] == 0xD8` (JPEG magic bytes).

### Test 20: `test_compress_minimum_quality`
- **Setup:** Create `DynamicImage::new_rgb8(100, 100)` with some pixel data.
- **Action:** Call `compress(img.clone(), 1)`.
- **Assertion:** Returns `Ok(bytes_low)`. Also call `compress(img, 95)` → `Ok(bytes_high)`. Assert `bytes_low.len() < bytes_high.len()` (lower quality = smaller file).

### Test 21: `test_compress_quality_100`
- **Setup:** Create `DynamicImage::new_rgb8(100, 100)`.
- **Action:** Call `compress(img, 100)`.
- **Assertion:** Returns `Ok(bytes)` with valid JPEG magic bytes.

### Test 22: `test_apply_operations_empty_list`
- **Setup:** Create `DynamicImage::new_rgba8(500, 400)`.
- **Action:** Call `apply_operations(img, &[])`.
- **Assertion:** Returns `Ok(result)` with dimensions `500 × 400` (identity — no operations applied).

### Test 23: `test_apply_operations_resize_then_thumbnail`
- **Setup:** Create `DynamicImage::new_rgba8(4000, 3000)`. Define ops: `[Operation::Resize { width: 1920, height: 1080, preserve_aspect: true }, Operation::Thumbnail { size: 300, mode: ThumbnailMode::CenterCrop }]`.
- **Action:** Call `apply_operations(img, &ops)`.
- **Assertion:** Returns `Ok(result)` with dimensions exactly `300 × 300`.

### Test 24: `test_apply_operations_single_resize`
- **Setup:** Create `DynamicImage::new_rgba8(2000, 1000)`. Define ops: `[Operation::Resize { width: 800, height: 600, false }]`.
- **Action:** Call `apply_operations(img, &ops)`.
- **Assertion:** Returns `Ok(result)` with dimensions `800 × 600`.

---

## UNIT TESTS — `src/cli.rs`

### Test 25: `test_cli_parse_resize_flag`
- **Setup:** Simulate args: `["imgforge", "-i", "input/", "-o", "output/", "--resize", "1920x1080"]`.
- **Action:** Parse using clap's `CliArgs::try_parse_from(args)`, then convert to `Config`.
- **Assertion:** `config.operations` contains exactly one `Operation::Resize { width: 1920, height: 1080, preserve_aspect: true }`. `config.input` is `PathBuf::from("input/")`. `config.output` is `PathBuf::from("output/")`.

### Test 26: `test_cli_parse_thumbnail_flag`
- **Setup:** Simulate args: `["imgforge", "-i", "photo.jpg", "-o", "out/", "--thumb", "300"]`.
- **Action:** Parse `CliArgs`.
- **Assertion:** `config.operations` contains `Operation::Thumbnail { size: 300, mode: ThumbnailMode::CenterCrop }`.

### Test 27: `test_cli_parse_quality_flag`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--quality", "75"]`.
- **Action:** Parse `CliArgs`.
- **Assertion:** `config.operations` contains `Operation::Compress { quality: 75 }`.

### Test 28: `test_cli_parse_all_flags_combined`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--resize", "800x600", "--thumb", "150", "--quality", "90", "--jobs", "4"]`.
- **Action:** Parse to `Config`.
- **Assertion:** `config.operations.len() == 3`. `config.jobs == 4`. Operations contain Resize(800, 600, true), Thumbnail(150, CenterCrop), Compress(90).

### Test 29: `test_cli_default_operations_when_no_flags`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/"]`.
- **Action:** Parse to `Config`.
- **Assertion:** `config.operations` contains exactly three operations: `Resize { width: 1920, height: 1080, preserve_aspect: true }`, `Thumbnail { size: 300, mode: ThumbnailMode::CenterCrop }`, and `Compress { quality: 85 }`.

### Test 30: `test_cli_reject_quality_zero`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--quality", "0"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns an error. The error (whether clap error or `ForgeError::InvalidArgument`) message contains text indicating quality must be between 1 and 100.

### Test 31: `test_cli_reject_quality_above_100`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--quality", "101"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns an error indicating invalid quality range.

### Test 32: `test_cli_reject_resize_zero_dimension`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--resize", "0x1080"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns error matching `ForgeError::InvalidArgument` or clap validation error. The message mentions invalid dimensions.

### Test 33: `test_cli_reject_resize_both_zero`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--resize", "0x0"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns error.

### Test 34: `test_cli_reject_thumb_zero`
- **Setup:** Simulate args: `["imgforge", "-i", "in/", "-o", "out/", "--thumb", "0"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns error.

### Test 35: `test_cli_missing_input`
- **Setup:** Simulate args: `["imgforge", "-o", "out/"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns error (clap requires `-i`).

### Test 36: `test_cli_missing_output`
- **Setup:** Simulate args: `["imgforge", "-i", "in/"]`.
- **Action:** Attempt parse.
- **Assertion:** Returns error (clap requires `-o`).

---

## UNIT TESTS — `src/processor.rs` (logic tests with temp dirs)

### Test 37: `test_process_directory_empty_dir`
- **Setup:** Create a `tempfile::TempDir`. Create a `Config` pointing `input` to this empty dir, `output` to another tempdir, with default operations.
- **Action:** Call `process_directory(&config)`.
- **Assertion:** Returns `Err(ForgeError::NoImagesFound)`.

### Test 38: `test_process_directory_no_matching_extensions`
- **Setup:** Create a tempdir with files: `readme.txt`, `data.csv`, `notes.md`.
- **Action:** Call `process_directory(&config)`.
- **Assertion:** Returns `Err(ForgeError::NoImagesFound)`.

### Test 39: `test_process_directory_creates_output_dir`
- **Setup:** Create a tempdir for input with one valid JPEG (see helper below). Set output to `tempdir/nonexistent/subdir/`.
- **Action:** Call `process_directory(&config)`.
- **Assertion:** Returns `Ok(stats)`. The output directory now exists (`std::fs::metadata(output_path).is_ok()`). `stats.processed >= 1`.

### Test 40: `test_process_directory_single_jpeg`
- **Setup:** Create a tempdir. Write a minimal valid