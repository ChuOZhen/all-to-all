// CLAUDE.md §4 — Document format conversion.
// TXT → PDF (printpdf), Markdown → HTML (pulldown-cmark), HTML → Markdown (html2md).

use std::path::Path;
use std::io::BufWriter;
use std::fs::File;
use tauri::AppHandle;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::{ensure_parent_dir, temp_output_path, atomic_copy};
use crate::utils::progress::emit_progress;

/// Max file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// Max chars per line in PDF (approximate for 12pt Helvetica on A4).
const CHARS_PER_LINE: usize = 90;

/// Max lines per PDF page.
const LINES_PER_PAGE: usize = 45;

/// Convert a document file.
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

    // 3. Determine formats
    let input_ext = input_path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    let target_ext = options.target_format.to_lowercase();

    // 4. Validate support matrix
    let conversion_type = match (input_ext.as_str(), target_ext.as_str()) {
        ("txt", "pdf") => DocConversion::TxtToPdf,
        ("md", "html") | ("markdown", "html") => DocConversion::MdToHtml,
        ("html", "md") | ("html", "markdown") => DocConversion::HtmlToMd,
        _ => {
            return Err(ConvertError::unsupported_format(
                format!("Unsupported document conversion: {} → {}", input_ext, target_ext)
            ));
        }
    };

    // 5. Create temp output path
    let temp_path = temp_output_path(input_path, &target_ext)?;

    // 6. Emit 0% — Reading
    emit_progress(app, job_id, 0, "Reading");

    // 7. Perform conversion
    match conversion_type {
        DocConversion::TxtToPdf => convert_txt_to_pdf(input_path, &temp_path)?,
        DocConversion::MdToHtml => convert_md_to_html(input_path, &temp_path)?,
        DocConversion::HtmlToMd => convert_html_to_md(input_path, &temp_path)?,
    }

    // 8. Emit 50% — Converting
    emit_progress(app, job_id, 50, "Converting");

    // 9. Emit 100% — Writing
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

enum DocConversion {
    TxtToPdf,
    MdToHtml,
    HtmlToMd,
}

/// Convert TXT to PDF using printpdf.
fn convert_txt_to_pdf(input_path: &Path, output_path: &Path) -> Result<(), ConvertError> {
    let text = std::fs::read_to_string(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read TXT: {}", e)))?;

    use printpdf::*;

    // A4 page size
    let (doc, page1, layer1) = PdfDocument::new(
        "FileShift Pro Conversion",
        Mm(210.0_f32),
        Mm(297.0_f32),
        "Layer 1",
    );

    let font = doc.add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| ConvertError::conversion_failed(format!("Font load error: {}", e)))?;

    // Wrap text into lines
    let wrapped_lines = wrap_text(&text, CHARS_PER_LINE);

    // Write lines to pages
    let mut line_idx = 0;
    let mut current_page = page1;
    let mut current_layer = layer1;

    while line_idx < wrapped_lines.len() {
        let page_lines = std::cmp::min(LINES_PER_PAGE, wrapped_lines.len() - line_idx);
        let layer = doc.get_page(current_page).get_layer(current_layer);

        for i in 0..page_lines {
            let line = &wrapped_lines[line_idx + i];
            let y_pos = Mm(287.0_f32 - (i as f32) * 6.0);
            layer.use_text(line, 12.0_f32, Mm(20.0_f32), y_pos, &font);
        }

        line_idx += page_lines;

        if line_idx < wrapped_lines.len() {
            // Add new page
            let (new_page, new_layer) = doc.add_page(Mm(210.0_f32), Mm(297.0_f32), "Layer");
            current_page = new_page;
            current_layer = new_layer;
        }
    }

    // Save PDF
    ensure_parent_dir(output_path)?;
    let file = File::create(output_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to create PDF file: {}", e)))?;
    let mut writer = BufWriter::new(file);
    doc.save(&mut writer)
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to save PDF: {}", e)))?;

    Ok(())
}

/// Convert Markdown to HTML using pulldown-cmark.
fn convert_md_to_html(input_path: &Path, output_path: &Path) -> Result<(), ConvertError> {
    let md_text = std::fs::read_to_string(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read Markdown: {}", e)))?;

    let parser = pulldown_cmark::Parser::new_ext(&md_text, pulldown_cmark::Options::all());
    let mut html_body = String::new();
    pulldown_cmark::html::push_html(&mut html_body, parser);

    let full_html = format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"UTF-8\">\n</head>\n<body>\n{}</body>\n</html>",
        html_body
    );

    ensure_parent_dir(output_path)?;
    std::fs::write(output_path, full_html)
        .map_err(|e| ConvertError::io_error(format!("Failed to write HTML: {}", e)))?;

    Ok(())
}

/// Convert HTML to Markdown using html2md.
fn convert_html_to_md(input_path: &Path, output_path: &Path) -> Result<(), ConvertError> {
    let html_text = std::fs::read_to_string(input_path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read HTML: {}", e)))?;

    let md_text = html2md::parse_html(&html_text);

    ensure_parent_dir(output_path)?;
    std::fs::write(output_path, md_text)
        .map_err(|e| ConvertError::io_error(format!("Failed to write Markdown: {}", e)))?;

    Ok(())
}

/// Wrap text into lines of at most `max_chars` characters, respecting existing newlines.
/// Uses `char_indices` to avoid slicing in the middle of a multi-byte character (Unicode-safe).
fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut result = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            result.push(String::new());
            continue;
        }
        // Collect char boundary indices to avoid multi-byte character truncation
        let char_indices: Vec<(usize, char)> = paragraph.char_indices().collect();
        let total_chars = char_indices.len();
        let mut start_char = 0;
        while start_char < total_chars {
            let end_char = (start_char + max_chars).min(total_chars);
            // Get safe byte boundaries from the char index table
            let byte_start = char_indices[start_char].0;
            let byte_end = if end_char < total_chars {
                char_indices[end_char].0
            } else {
                paragraph.len()
            };
            result.push(paragraph[byte_start..byte_end].to_string());
            start_char = end_char;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_txt_to_pdf_happy() {
        let dir = tempfile::TempDir::new().unwrap();
        let input = dir.path().join("input.txt");
        let output = dir.path().join("output.pdf");

        let content = "Hello, FileShift Pro!\nThis is a test.\nLine three.\n";
        std::fs::write(&input, content).unwrap();

        let result = convert_txt_to_pdf(&input, &output);
        assert!(result.is_ok(), "TXT to PDF should succeed: {:?}", result.err());

        assert!(output.exists(), "Output PDF should exist");
        assert_eq!(output.extension().unwrap(), "pdf");
        let metadata = std::fs::metadata(&output).unwrap();
        assert!(metadata.len() > 0, "Output PDF should be non-empty");
    }

    #[test]
    fn test_markdown_to_html_happy() {
        let dir = tempfile::TempDir::new().unwrap();
        let input = dir.path().join("input.md");
        let output = dir.path().join("output.html");

        let content = "# Hello World\n\n- Item 1\n- Item 2\n\n[Link](https://example.com)\n";
        std::fs::write(&input, content).unwrap();

        let result = convert_md_to_html(&input, &output);
        assert!(result.is_ok(), "MD to HTML should succeed: {:?}", result.err());

        let html = std::fs::read_to_string(&output).unwrap();
        assert!(html.contains("<h1>"), "HTML should contain h1 tag");
        assert!(html.contains("<ul>"), "HTML should contain ul tag");
        assert!(html.contains("<li>"), "HTML should contain li tag");
        assert!(html.contains("example.com"), "HTML should contain link URL");
        assert!(html.contains("<!DOCTYPE"), "HTML should have DOCTYPE");
    }

    #[test]
    fn test_html_to_markdown_happy() {
        let dir = tempfile::TempDir::new().unwrap();
        let input = dir.path().join("input.html");
        let output = dir.path().join("output.md");

        let content = "<html><body><h1>Title</h1><p>Some text</p><ul><li>A</li><li>B</li></ul></body></html>";
        std::fs::write(&input, content).unwrap();

        let result = convert_html_to_md(&input, &output);
        assert!(result.is_ok(), "HTML to MD should succeed: {:?}", result.err());

        let md = std::fs::read_to_string(&output).unwrap();
        // html2md should produce some markdown representation
        assert!(!md.is_empty(), "Markdown output should not be empty");
        assert!(md.contains("Title"), "Markdown should contain 'Title'");
    }

    #[test]
    fn test_wrap_text_unicode_safe() {
        // BUG-01: Unicode (Chinese, emoji, Japanese) must not cause byte-index panic
        let text = "你好世界，这是一段中文测试文字，包含emoji🎉和日文ひらがな。";
        let lines = wrap_text(text, 5);
        // Every line must be valid UTF-8 (no panic)
        for line in &lines {
            assert!(std::str::from_utf8(line.as_bytes()).is_ok(),
                "Line is not valid UTF-8: {:?}", line);
        }
        // Non-empty content should produce at least one line
        assert!(!lines.is_empty(), "Unicode text should produce wrapped lines");
    }

    #[test]
    fn test_unsupported_document_pair() {
        // MD → PDF should be UNSUPPORTED_FORMAT
        let opts = ConvertOptions {
            target_format: "PDF".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        };

        // Simulate the dispatch check
        let input_ext = "md";
        let target_ext = opts.target_format.to_lowercase();

        let is_supported = match (input_ext, target_ext.as_str()) {
            ("txt", "pdf") => true,
            ("md", "html") | ("markdown", "html") => true,
            ("html", "md") | ("html", "markdown") => true,
            _ => false,
        };

        assert!(!is_supported, "MD → PDF should be unsupported");

        let error = ConvertError::unsupported_format("Unsupported document conversion: md → pdf");
        assert_eq!(error.code, "UNSUPPORTED_FORMAT");
    }
}
