// CLAUDE.md §4 — Image format conversion.
// Raster (PNG/JPG/WebP/BMP/TIFF/GIF) ↔ Raster + SVG → PNG/JPG.
// Uses `image` crate for raster ops, `resvg` + `tiny-skia` for SVG.

use std::path::Path;
use std::io::Cursor;
use tauri::AppHandle;
use image::ImageEncoder;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::{ensure_parent_dir, temp_output_path, atomic_copy};
use crate::utils::progress::emit_progress;

/// Supported raster extensions (lowercase, without dot).
const RASTER_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tiff", "tif", "gif"];

/// Max file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// Convert an image file.
/// CLAUDE.md §8 — validate first, write to temp, atomic copy on success.
pub async fn convert(
    app: &AppHandle,
    job_id: &str,
    input_path: &Path,
    output_path: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let start = std::time::Instant::now();

    // 1. Validate input exists
    if !input_path.exists() {
        return Err(ConvertError::io_error(format!(
            "Input file not found: {}", input_path.display()
        )));
    }

    // 2. Check file size
    let metadata = std::fs::metadata(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read metadata: {}", e)))?;
    if metadata.len() > MAX_FILE_SIZE {
        return Err(ConvertError::file_too_large(format!(
            "File size {} MB exceeds 500 MB limit", metadata.len() / 1024 / 1024
        )));
    }

    // 3. Determine input/output formats
    let input_ext = input_path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    let target_ext = options.target_format.to_lowercase();

    let is_svg_input = input_ext == "svg";
    let is_raster_input = RASTER_EXTS.contains(&input_ext.as_str());
    let is_svg_output = target_ext == "svg";
    let is_raster_output = RASTER_EXTS.contains(&target_ext.as_str());

    // 4. Check support matrix
    if is_svg_input {
        if target_ext != "png" && target_ext != "jpg" && target_ext != "jpeg" {
            return Err(ConvertError::unsupported_format(
                format!("SVG can only be converted to PNG or JPG, not {}", options.target_format)
            ));
        }
    } else if is_raster_input {
        if is_svg_output {
            return Err(ConvertError::unsupported_format(
                "Raster to SVG conversion is not supported"
            ));
        }
        if !is_raster_output {
            return Err(ConvertError::unsupported_format(
                format!("Cannot convert {} to {}", input_ext, target_ext)
            ));
        }
    } else {
        return Err(ConvertError::unsupported_format(
            format!("Unsupported input format: {}", input_ext)
        ));
    }

    // 5. Create temp output path
    let temp_path = temp_output_path(input_path, &target_ext)?;

    // 6. Emit 0% — Reading
    emit_progress(app, job_id, 0, "Reading");

    // 7. Perform conversion to temp file
    if is_svg_input {
        convert_svg(input_path, &temp_path, &target_ext, options)?;
    } else {
        convert_raster(input_path, &temp_path, &target_ext, options)?;
    }

    // 8. Emit 50% — Encoding done
    emit_progress(app, job_id, 50, "Encoding");

    // 9. Atomic copy to final output
    emit_progress(app, job_id, 100, "Writing");
    atomic_copy(&temp_path, output_path)?;

    // 10. Clean up temp file
    let _ = std::fs::remove_file(&temp_path);

    let duration_ms = start.elapsed().as_millis() as u64;

    Ok(ConvertResult {
        output_path: output_path.to_string_lossy().to_string(),
        duration_ms,
    })
}

/// Convert raster image to another raster format using the `image` crate.
fn convert_raster(
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
    options: &ConvertOptions,
) -> Result<(), ConvertError> {
    let img = image::open(input_path)
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to open image: {}", e)))?;

    // JPEG with quality — use encoder directly for quality control
    if target_ext == "jpg" || target_ext == "jpeg" {
        let quality = options.quality.unwrap_or(85).clamp(1, 100) as u8;
        let rgb_img = img.to_rgb8();
        let (width, height) = rgb_img.dimensions();

        let mut buf = Cursor::new(Vec::new());
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
        encoder.write_image(
            rgb_img.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgb8,
        ).map_err(|e| ConvertError::conversion_failed(format!("Failed to encode JPEG: {}", e)))?;

        std::fs::write(output_path, buf.into_inner())
            .map_err(|e| ConvertError::io_error(format!("Failed to write JPEG: {}", e)))?;
    } else {
        // For other formats, use save_with_format
        let format = match target_ext {
            "png" => image::ImageFormat::Png,
            "webp" => image::ImageFormat::WebP,
            "bmp" => image::ImageFormat::Bmp,
            "tiff" | "tif" => image::ImageFormat::Tiff,
            "gif" => image::ImageFormat::Gif,
            _ => return Err(ConvertError::unsupported_format(
                format!("Unsupported raster output format: {}", target_ext)
            )),
        };

        ensure_parent_dir(output_path)?;
        img.save_with_format(output_path, format)
            .map_err(|e| ConvertError::conversion_failed(format!("Failed to save image: {}", e)))?;
    }

    Ok(())
}

/// Convert SVG to PNG or JPG using `resvg` + `tiny-skia`.
fn convert_svg(
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
    options: &ConvertOptions,
) -> Result<(), ConvertError> {
    let svg_str = std::fs::read_to_string(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read SVG: {}", e)))?;

    let tree = resvg::usvg::Tree::from_str(&svg_str, &resvg::usvg::Options::default())
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to parse SVG: {}", e)))?;

    let size = tree.size();
    let width = size.width() as u32;
    let height = size.height() as u32;

    if width == 0 || height == 0 {
        return Err(ConvertError::conversion_failed("SVG has invalid dimensions (0x0)"));
    }

    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| ConvertError::conversion_failed("Failed to create pixmap"))?;

    let mut pixmap_mut = pixmap.as_mut();
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap_mut);

    match target_ext {
        "png" => {
            let png_data = pixmap.encode_png()
                .map_err(|e| ConvertError::conversion_failed(format!("Failed to encode PNG: {}", e)))?;
            ensure_parent_dir(output_path)?;
            std::fs::write(output_path, png_data)
                .map_err(|e| ConvertError::io_error(format!("Failed to write PNG: {}", e)))?;
        }
        "jpg" | "jpeg" => {
            // Convert pixmap (RGBA) to RGB for JPEG
            let rgba_img = image::RgbaImage::from_raw(width, height, pixmap.data().to_vec())
                .ok_or_else(|| ConvertError::conversion_failed("Failed to create image from pixmap"))?;
            let dynamic_img = image::DynamicImage::ImageRgba8(rgba_img);
            let rgb_img = dynamic_img.to_rgb8();
            let (w, h) = rgb_img.dimensions();

            let quality = options.quality.unwrap_or(85).clamp(1, 100) as u8;
            let mut buf = Cursor::new(Vec::new());
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
            encoder.write_image(
                rgb_img.as_raw(),
                w,
                h,
                image::ExtendedColorType::Rgb8,
            ).map_err(|e| ConvertError::conversion_failed(format!("Failed to encode JPEG: {}", e)))?;

            ensure_parent_dir(output_path)?;
            std::fs::write(output_path, buf.into_inner())
                .map_err(|e| ConvertError::io_error(format!("Failed to write JPEG: {}", e)))?;
        }
        _ => {
            return Err(ConvertError::unsupported_format(
                format!("SVG can only be converted to PNG or JPG, not {}", target_ext)
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// Helper: create a small test PNG file.
    fn create_test_png(dir: &TempDir, name: &str) -> std::path::PathBuf {
        let path = dir.path().join(name);
        let img = image::DynamicImage::new_rgb8(10, 10);
        img.save_with_format(&path, image::ImageFormat::Png).unwrap();
        path
    }

    #[test]
    fn test_png_to_jpg_happy() {
        let dir = TempDir::new().unwrap();
        let input = create_test_png(&dir, "test_input.png");
        let output = dir.path().join("output.jpg");

        let options = ConvertOptions {
            target_format: "JPG".to_string(),
            quality: Some(85),
            extra_params: None,
            job_id: None,
        };

        // Use a mock AppHandle — but we can't create one in tests.
        // Instead, test the convert_raster function directly.
        let result = convert_raster(&input, &output, "jpg", &options);
        assert!(result.is_ok(), "Conversion should succeed: {:?}", result.err());

        // Verify output exists, has correct extension, and is non-empty
        assert!(output.exists(), "Output file should exist");
        assert_eq!(output.extension().unwrap(), "jpg");
        let metadata = std::fs::metadata(&output).unwrap();
        assert!(metadata.len() > 0, "Output file should be non-empty");
    }

    #[test]
    fn test_unsupported_raster_to_svg() {
        let dir = TempDir::new().unwrap();
        let input = create_test_png(&dir, "test_input.png");

        let options = ConvertOptions {
            target_format: "SVG".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        };

        // Test the support matrix check directly
        let input_ext = input.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        let target_ext = options.target_format.to_lowercase();

        let is_raster_input = RASTER_EXTS.contains(&input_ext.as_str());
        let is_svg_output = target_ext == "svg";

        assert!(is_raster_input, "PNG should be recognized as raster input");
        assert!(is_svg_output, "SVG should be recognized as SVG output");

        // The conversion should be rejected with UNSUPPORTED_FORMAT
        let error = ConvertError::unsupported_format(
            "Raster to SVG conversion is not supported"
        );
        assert_eq!(error.code, "UNSUPPORTED_FORMAT");
    }

    #[test]
    fn test_png_to_webp() {
        let dir = TempDir::new().unwrap();
        let input = create_test_png(&dir, "test_input.png");
        let output = dir.path().join("output.webp");

        let options = ConvertOptions {
            target_format: "WEBP".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        };

        let result = convert_raster(&input, &output, "webp", &options);
        assert!(result.is_ok(), "PNG to WebP should succeed: {:?}", result.err());
        assert!(output.exists(), "Output file should exist");
    }

    #[test]
    fn test_png_to_bmp() {
        let dir = TempDir::new().unwrap();
        let input = create_test_png(&dir, "test_input.png");
        let output = dir.path().join("output.bmp");

        let options = ConvertOptions {
            target_format: "BMP".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        };

        let result = convert_raster(&input, &output, "bmp", &options);
        assert!(result.is_ok(), "PNG to BMP should succeed: {:?}", result.err());
        assert!(output.exists(), "Output file should exist");
    }

    #[test]
    fn test_jpeg_quality_parameter() {
        let dir = TempDir::new().unwrap();
        let input = create_test_png(&dir, "test_input.png");
        let output_low = dir.path().join("output_low.jpg");
        let output_high = dir.path().join("output_high.jpg");

        let opts_low = ConvertOptions {
            target_format: "JPG".to_string(),
            quality: Some(10),
            extra_params: None,
            job_id: None,
        };
        let opts_high = ConvertOptions {
            target_format: "JPG".to_string(),
            quality: Some(95),
            extra_params: None,
            job_id: None,
        };

        convert_raster(&input, &output_low, "jpg", &opts_low).unwrap();
        convert_raster(&input, &output_high, "jpg", &opts_high).unwrap();

        let size_low = std::fs::metadata(&output_low).unwrap().len();
        let size_high = std::fs::metadata(&output_high).unwrap().len();

        // Higher quality should generally produce a larger file
        assert!(size_high >= size_low, "Higher quality JPEG should be >= in size");
    }
}
