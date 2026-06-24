// CLAUDE.md §4 — Multiple images → PDF.
// Uses printpdf with embedded_images feature (image 0.24 via printpdf::image_crate).
// Each image gets its own A4 page, centered and fit with margins.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::{ensure_parent_dir, temp_output_path, atomic_copy};
use crate::utils::progress::emit_progress;

/// Max single image file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// A4 page dimensions in mm.
const A4_W: f32 = 210.0;
const A4_H: f32 = 297.0;

/// Page margin in mm.
const MARGIN: f32 = 10.0;

/// DPI used by printpdf for image rendering (default 300).
const DPI: f32 = 300.0;

/// Supported raster image extensions (lowercase).
const SUPPORTED_IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "bmp", "tiff", "tif", "gif",
];

/// Convert multiple images into a single PDF.
/// CLAUDE.md §8 — validate first, write to temp, atomic copy on success.
pub async fn convert_images_to_pdf(
    app: &AppHandle,
    job_id: &str,
    input_paths: &[PathBuf],
    output_path: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let start = std::time::Instant::now();

    // 1. Validate target format is PDF
    if options.target_format.to_lowercase() != "pdf" {
        return Err(ConvertError::unsupported_format(
            format!("Expected target format PDF, got: {}", options.target_format)
        ));
    }

    // 2. Validate input_paths non-empty
    if input_paths.is_empty() {
        return Err(ConvertError::conversion_failed(
            "No input images provided"
        ));
    }

    // 3. Validate each input path
    for path in input_paths {
        if !path.exists() {
            return Err(ConvertError::io_error(format!(
                "Input file not found: {}", path.display()
            )));
        }
        if path.is_dir() {
            return Err(ConvertError::conversion_failed(format!(
                "Directory input is not supported: {}", path.display()
            )));
        }

        let ext = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        if !SUPPORTED_IMAGE_EXTS.contains(&ext.as_str()) {
            return Err(ConvertError::unsupported_format(
                format!("Unsupported image format for PDF: .{} (SVG is not supported)", ext)
            ));
        }

        let metadata = std::fs::metadata(path)
            .map_err(|e| ConvertError::io_error(format!("Failed to read metadata: {}", e)))?;
        if metadata.len() > MAX_FILE_SIZE {
            return Err(ConvertError::file_too_large(format!(
                "Image size {} MB exceeds 500 MB limit: {}",
                metadata.len() / 1024 / 1024, path.display()
            )));
        }
    }

    // 4. Create temp output path
    let temp_path = temp_output_path(output_path, "pdf")?;

    // 5. Emit 0% — Reading
    emit_progress(app, job_id, 0, "Reading");

    // 6. Generate the PDF
    generate_pdf(&temp_path, input_paths, app, job_id)?;

    // 7. Emit 100% — Writing
    emit_progress(app, job_id, 100, "Writing");

    // 8. Atomic copy to output
    atomic_copy(&temp_path, output_path)?;

    // 9. Clean up temp file
    let _ = std::fs::remove_file(&temp_path);

    Ok(ConvertResult {
        output_path: output_path.to_string_lossy().to_string(),
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

/// Generate a PDF from multiple images using printpdf.
/// Uses printpdf's built-in image_crate (image 0.24) to decode images.
fn generate_pdf(
    output_path: &Path,
    input_paths: &[PathBuf],
    app: &AppHandle,
    job_id: &str,
) -> Result<(), ConvertError> {
    use printpdf::*;

    let n = input_paths.len();

    // Create PDF document with first page
    let (doc, page1, layer1) = PdfDocument::new(
        "FileShift Pro Image to PDF",
        Mm(A4_W),
        Mm(A4_H),
        "Layer 1",
    );

    // Process first image on the initial page
    let first_path = &input_paths[0];
    let img = open_image(first_path)?;
    let current_layer = doc.get_page(page1).get_layer(layer1);
    place_image_on_layer(&current_layer, &img);

    // Emit progress after first image
    let progress = (1.0 / n as f32 * 100.0) as u8;
    emit_progress(app, job_id, progress, "Converting");

    // Process remaining images — each on a new page
    for (i, path) in input_paths.iter().enumerate().skip(1) {
        let img = open_image(path)?;

        let (new_page, new_layer) = doc.add_page(Mm(A4_W), Mm(A4_H), "Layer");
        let layer = doc.get_page(new_page).get_layer(new_layer);
        place_image_on_layer(&layer, &img);

        // Emit progress
        let progress = ((i + 1) as f32 / n as f32 * 100.0) as u8;
        emit_progress(app, job_id, progress, "Converting");
    }

    // Save PDF to temp file
    ensure_parent_dir(output_path)?;
    let file = File::create(output_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to create PDF file: {}", e)))?;
    let mut writer = BufWriter::new(file);
    doc.save(&mut writer)
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to save PDF: {}", e)))?;

    Ok(())
}

/// Open an image file using printpdf's bundled image_crate (image 0.24).
fn open_image(path: &Path) -> Result<printpdf::image_crate::DynamicImage, ConvertError> {
    use printpdf::image_crate::io::Reader as ImageReader;

    let reader = ImageReader::open(path)
        .map_err(|e| ConvertError::io_error(format!("Failed to open image {}: {}", path.display(), e)))?;
    let reader = reader.with_guessed_format()
        .map_err(|e| ConvertError::io_error(format!("Failed to guess image format: {}", e)))?;
    let img = reader.decode()
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to decode image {}: {}", path.display(), e)))?;
    Ok(img)
}

/// Place an image on a PDF layer, fit to A4 content area with margins, centered.
/// Uses ImageTransform with calculated scale to fit while preserving aspect ratio.
fn place_image_on_layer(
    layer: &printpdf::PdfLayerReference,
    img: &printpdf::image_crate::DynamicImage,
) {
    use printpdf::*;

    let pdf_image = Image::from_dynamic_image(img);

    let img_w_px = img.width() as f32;
    let img_h_px = img.height() as f32;

    // Convert pixel dimensions to mm at 300 DPI
    let img_w_mm = img_w_px / DPI * 25.4;
    let img_h_mm = img_h_px / DPI * 25.4;

    // Available content area (A4 minus margins)
    let avail_w = A4_W - 2.0 * MARGIN;
    let avail_h = A4_H - 2.0 * MARGIN;

    // Calculate scale to fit within content area while preserving aspect ratio
    let scale_w = avail_w / img_w_mm;
    let scale_h = avail_h / img_h_mm;
    let scale = scale_w.min(scale_h).min(1.0); // Don't upscale beyond original

    // Scaled dimensions
    let scaled_w_mm = img_w_mm * scale;
    let scaled_h_mm = img_h_mm * scale;

    // Center on page
    let translate_x = (A4_W - scaled_w_mm) / 2.0;
    let translate_y = (A4_H - scaled_h_mm) / 2.0;

    pdf_image.add_to_layer(
        layer.clone(),
        ImageTransform {
            translate_x: Some(Mm(translate_x)),
            translate_y: Some(Mm(translate_y)),
            scale_x: Some(scale),
            scale_y: Some(scale),
            dpi: Some(DPI),
            ..Default::default()
        },
    );
}


// ─── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Create a small test PNG image using printpdf's bundled image_crate.
    fn create_test_png(path: &Path) {
        use printpdf::image_crate::{ImageBuffer, RgbaImage};
        let img: RgbaImage = ImageBuffer::from_fn(100, 80, |_x, _y| {
            printpdf::image_crate::Rgba([255, 0, 0, 255])
        });
        img.save(path).unwrap();
    }

    #[test]
    fn test_single_image_to_pdf_happy() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("test.png");
        create_test_png(&input);

        let output = dir.path().join("output.pdf");

        // Test the core PDF generation (without AppHandle/progress events)
        let result = generate_pdf_direct(&output, &[input.clone().into()]);
        assert!(result.is_ok(), "Single image to PDF should succeed: {:?}", result.err());

        assert!(output.exists(), "Output PDF should exist");
        let metadata = std::fs::metadata(&output).unwrap();
        assert!(metadata.len() > 0, "Output PDF should be non-empty");

        // Verify PDF header
        let bytes = std::fs::read(&output).unwrap();
        assert!(&bytes[..5] == b"%PDF-", "File should start with %PDF- header");
    }

    #[test]
    fn test_multiple_images_to_pdf_happy() {
        let dir = tempfile::tempdir().unwrap();
        let input1 = dir.path().join("img1.png");
        let input2 = dir.path().join("img2.png");
        create_test_png(&input1);
        create_test_png(&input2);

        let output = dir.path().join("multi.pdf");

        let result = generate_pdf_direct(&output, &[input1.clone().into(), input2.clone().into()]);
        assert!(result.is_ok(), "Multiple images to PDF should succeed: {:?}", result.err());

        assert!(output.exists(), "Output PDF should exist");
        let metadata = std::fs::metadata(&output).unwrap();
        assert!(metadata.len() > 0, "Output PDF should be non-empty");

        let bytes = std::fs::read(&output).unwrap();
        assert!(&bytes[..5] == b"%PDF-", "File should start with %PDF- header");
    }

    #[test]
    fn test_unsupported_svg_to_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let svg_path = dir.path().join("test.svg");
        std::fs::write(&svg_path, "<svg></svg>").unwrap();

        let ext = svg_path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        assert!(!SUPPORTED_IMAGE_EXTS.contains(&ext.as_str()), "SVG should not be in supported list");

        let error = ConvertError::unsupported_format(
            format!("Unsupported image format for PDF: .{} (SVG is not supported)", ext)
        );
        assert_eq!(error.code, "UNSUPPORTED_FORMAT");
    }

    // ── Helper: direct PDF generation without AppHandle (for unit tests) ──

    /// Generate PDF directly without progress events (test helper).
    fn generate_pdf_direct(output_path: &Path, input_paths: &[PathBuf]) -> Result<(), ConvertError> {
        use printpdf::*;

        let (doc, page1, layer1) = PdfDocument::new(
            "FileShift Pro Image to PDF",
            Mm(A4_W),
            Mm(A4_H),
            "Layer 1",
        );

        let first_path = &input_paths[0];
        let img = open_image(first_path)?;
        let current_layer = doc.get_page(page1).get_layer(layer1);
        place_image_on_layer(&current_layer, &img);

        for path in input_paths.iter().skip(1) {
            let img = open_image(path)?;
            let (new_page, new_layer) = doc.add_page(Mm(A4_W), Mm(A4_H), "Layer");
            let layer = doc.get_page(new_page).get_layer(new_layer);
            place_image_on_layer(&layer, &img);
        }

        ensure_parent_dir(output_path)?;
        let file = File::create(output_path)
            .map_err(|e| ConvertError::io_error(format!("Failed to create PDF file: {}", e)))?;
        let mut writer = BufWriter::new(file);
        doc.save(&mut writer)
            .map_err(|e| ConvertError::conversion_failed(format!("Failed to save PDF: {}", e)))?;

        Ok(())
    }
}
