// CLAUDE.md §5 — IPC Command Contract.
// Image + Data + Document + Archive + Images-to-PDF + Audio/Video conversion engines wired in.

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

/// CLAUDE.md §5 — ConvertOptions (shared between frontend and backend).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertOptions {
    pub target_format: String,
    pub quality: Option<u32>,
    pub extra_params: Option<std::collections::HashMap<String, String>>,
    pub job_id: Option<String>,
}

/// CLAUDE.md §5 — ConvertResult.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertResult {
    pub output_path: String,
    pub duration_ms: u64,
}

/// CLAUDE.md §5 — ConvertError with standard codes.
#[derive(Debug, Serialize)]
pub struct ConvertError {
    pub code: String,
    pub message: String,
}

impl ConvertError {
    pub fn unsupported_format(msg: impl Into<String>) -> Self {
        Self { code: "UNSUPPORTED_FORMAT".to_string(), message: msg.into() }
    }

    /// ENGINE_MISSING — used when a required system dependency (e.g. FFmpeg, LibreOffice) is not found.
    pub fn engine_missing(msg: impl Into<String>) -> Self {
        Self { code: "ENGINE_MISSING".to_string(), message: msg.into() }
    }

    pub fn io_error(msg: impl Into<String>) -> Self {
        Self { code: "IO_ERROR".to_string(), message: msg.into() }
    }

    pub fn conversion_failed(msg: impl Into<String>) -> Self {
        Self { code: "CONVERSION_FAILED".to_string(), message: msg.into() }
    }

    pub fn file_too_large(msg: impl Into<String>) -> Self {
        Self { code: "FILE_TOO_LARGE".to_string(), message: msg.into() }
    }
}

/// File metadata returned by get_file_info.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub path: String,
}

/// Get file metadata (name, size, path) from an absolute file path.
/// Used by the frontend after Tauri native drag-and-drop to populate the queue.
#[tauri::command]
pub async fn get_file_info(path: String) -> Result<FileInfo, ConvertError> {
    let metadata = std::fs::metadata(&path)
        .map_err(|e| ConvertError::io_error(format!("Failed to read file metadata for {}: {}", path, e)))?;

    let name = Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.to_string())
        .unwrap_or_else(|| path.clone());

    Ok(FileInfo {
        name,
        size: metadata.len(),
        path,
    })
}

/// Image extensions (lowercase) that the image converter handles.
const IMAGE_INPUT_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "bmp", "tiff", "tif", "gif", "svg",
];

/// Data/code extensions (lowercase) that the data converter handles.
const DATA_INPUT_EXTS: &[&str] = &[
    "json", "csv", "yaml", "yml", "toml", "xml", "base64", "b64",
];

/// Document extensions (lowercase) that the document converter handles.
const DOCUMENT_INPUT_EXTS: &[&str] = &["txt", "md", "markdown", "html"];

/// Audio extensions (lowercase) that the audio converter handles.
const AUDIO_INPUT_EXTS: &[&str] = &["mp3", "wav", "flac", "aac", "ogg", "m4a", "opus"];

/// Video extensions (lowercase) that the audio converter handles (video → GIF only).
const VIDEO_INPUT_EXTS: &[&str] = &["mp4", "mkv", "avi", "mov", "webm"];

/// CLAUDE.md §5 — Standard convert_file command.
/// Dispatches to the appropriate converter based on input file extension.
#[tauri::command]
pub async fn convert_file(
    app: tauri::AppHandle,
    input_path: String,
    output_path: String,
    options: ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let input = Path::new(&input_path);
    let output = Path::new(&output_path);
    let job_id = options.job_id.as_deref().unwrap_or(&input_path);

    // Determine input category by extension
    let input_ext = input.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    if IMAGE_INPUT_EXTS.contains(&input_ext.as_str()) {
        // Route to image converter
        crate::converters::image::convert(&app, job_id, input, output, &options).await
    } else if DATA_INPUT_EXTS.contains(&input_ext.as_str()) {
        // Route to data converter
        crate::converters::data::convert(&app, job_id, input, output, &options).await
    } else if DOCUMENT_INPUT_EXTS.contains(&input_ext.as_str()) {
        // Route to document converter
        crate::converters::document::convert(&app, job_id, input, output, &options).await
    } else if AUDIO_INPUT_EXTS.contains(&input_ext.as_str())
        || VIDEO_INPUT_EXTS.contains(&input_ext.as_str())
    {
        // Route to audio/video converter (FFmpeg sidecar)
        crate::converters::audio::convert(&app, job_id, input, output, &options).await
    } else {
        Err(ConvertError::unsupported_format(
            format!("Unsupported input format: .{}", input_ext)
        ))
    }
}

/// CLAUDE.md §5 — create_archive command (Phase 5).
/// Creates a ZIP or TAR.GZ archive from multiple input files.
#[tauri::command]
pub async fn create_archive(
    app: tauri::AppHandle,
    input_paths: Vec<String>,
    output_path: String,
    options: ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let input: Vec<std::path::PathBuf> = input_paths.into_iter().map(PathBuf::from).collect();
    let output = Path::new(&output_path);
    let job_id = options.job_id.as_deref().unwrap_or("archive");

    crate::converters::archive::create_archive(&app, job_id, &input, output, &options).await
}

/// CLAUDE.md §5 — convert_images_to_pdf command (Phase 6).
/// Converts multiple images into a single PDF file.
#[tauri::command]
pub async fn convert_images_to_pdf(
    app: tauri::AppHandle,
    input_paths: Vec<String>,
    output_path: String,
    options: ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let input: Vec<PathBuf> = input_paths.into_iter().map(PathBuf::from).collect();
    let output = Path::new(&output_path);
    let job_id = options.job_id.as_deref().unwrap_or("image_to_pdf");

    crate::converters::image_to_pdf::convert_images_to_pdf(&app, job_id, &input, output, &options).await
}
