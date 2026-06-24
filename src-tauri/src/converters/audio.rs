// CLAUDE.md §4 / §8 — Audio converter via FFmpeg sidecar.
// Supports audio-to-audio conversion and video-to-GIF extraction.
// FFmpeg is invoked through tauri-plugin-shell sidecar.

use std::path::Path;
use std::time::Instant;
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;
use tauri_plugin_shell::process::CommandEvent;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::{temp_output_path, atomic_copy};
use crate::utils::progress::emit_progress;

/// Maximum input file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// Supported audio extensions (lowercase).
const AUDIO_EXTS: &[&str] = &["mp3", "wav", "flac", "aac", "ogg", "m4a", "opus"];

/// Supported video extensions (lowercase) — video input only converts to GIF.
const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "avi", "mov", "webm"];

/// Validate the input/output format pair.
/// Returns Ok(()) if the pair is supported, Err otherwise.
fn validate_conversion(input_ext: &str, target_format: &str) -> Result<(), ConvertError> {
    let input_lower = input_ext.to_lowercase();
    let target_lower = target_format.to_lowercase();

    let is_audio_input = AUDIO_EXTS.contains(&input_lower.as_str());
    let is_video_input = VIDEO_EXTS.contains(&input_lower.as_str());

    if !is_audio_input && !is_video_input {
        return Err(ConvertError::unsupported_format(format!(
            "Unsupported audio/video input format: .{}",
            input_ext
        )));
    }

    // Video inputs can only produce GIF
    if is_video_input && target_lower != "gif" {
        return Err(ConvertError::unsupported_format(format!(
            "Video input only supports GIF output, got: {}",
            target_format
        )));
    }

    // Audio inputs can only convert to other audio formats
    if is_audio_input && !AUDIO_EXTS.contains(&target_lower.as_str()) {
        return Err(ConvertError::unsupported_format(format!(
            "Audio input cannot convert to: {}",
            target_format
        )));
    }

    Ok(())
}

/// Build FFmpeg argument list for the conversion.
/// Returns a Vec<String> of command-line arguments (without the "ffmpeg" binary name).
fn build_ffmpeg_args(
    input_path: &str,
    output_path: &str,
    target_ext: &str,
    quality: Option<u32>,
) -> Vec<String> {
    if target_ext == "gif" {
        // Video → GIF: limit frame rate and width for reasonable file size
        vec![
            "-i".into(),
            input_path.into(),
            "-vf".into(),
            "fps=10,scale=480:-1:flags=lanczos".into(),
            "-y".into(),
            output_path.into(),
        ]
    } else {
        // Audio → Audio: simple transcoding with optional quality
        let mut args = vec!["-i".into(), input_path.into(), "-y".into()];

        // Apply quality as VBR quality level for MP3 (0=best, 9=worst)
        if target_ext == "mp3" {
            if let Some(q) = quality {
                // Map 1-100 quality to VBR 0-9 (inverse: higher quality → lower VBR number)
                let vbr = ((100 - q.min(100)) as f32 / 100.0 * 9.0).round() as u32;
                args.push("-q:a".into());
                args.push(vbr.to_string());
            }
        }

        args.push(output_path.into());
        args
    }
}

/// CLAUDE.md §5 — Audio/video converter entry point.
/// Uses FFmpeg sidecar to perform audio-to-audio or video-to-GIF conversion.
pub async fn convert(
    app: &AppHandle,
    job_id: &str,
    input: &Path,
    output: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let start = Instant::now();

    // Determine extensions
    let input_ext = input
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let target_ext = options.target_format.to_lowercase();

    // Validate format pair
    validate_conversion(&input_ext, &options.target_format)?;

    // Validate file size
    let metadata = std::fs::metadata(input)
        .map_err(|e| ConvertError::io_error(format!("Cannot read input file: {}", e)))?;
    if metadata.len() > MAX_FILE_SIZE {
        return Err(ConvertError::file_too_large(format!(
            "Input file is {} MB, max is {} MB",
            metadata.len() / (1024 * 1024),
            MAX_FILE_SIZE / (1024 * 1024)
        )));
    }

    emit_progress(app, job_id, 0, "Preparing FFmpeg conversion");

    // Prepare temp output and build arguments
    let temp_path = temp_output_path(input, &target_ext)?;
    let input_str = input.to_string_lossy().to_string();
    let temp_str = temp_path.to_string_lossy().to_string();

    let args = build_ffmpeg_args(&input_str, &temp_str, &target_ext, options.quality);

    emit_progress(app, job_id, 50, "Converting with FFmpeg");

    // Execute FFmpeg via sidecar
    let sidecar_cmd = app.shell().sidecar("ffmpeg").map_err(|e| {
        ConvertError::engine_missing(format!(
            "FFmpeg sidecar not found. Ensure ffmpeg binary is in src-tauri/binaries/: {}",
            e
        ))
    })?;

    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let (mut rx, _child) = sidecar_cmd
        .args(&arg_refs)
        .spawn()
        .map_err(|e| ConvertError::conversion_failed(format!("Failed to start FFmpeg: {}", e)))?;

    // Wait for FFmpeg to complete
    let mut exit_code: Option<i32> = None;
    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Error(err) => {
                let _ = std::fs::remove_file(&temp_path);
                return Err(ConvertError::conversion_failed(format!(
                    "FFmpeg process error: {}",
                    err
                )));
            }
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
            }
            // Stdout/Stderr events are ignored — we only care about exit code
            _ => {}
        }
    }

    // Check exit status
    match exit_code {
        Some(0) => {}
        Some(code) => {
            let _ = std::fs::remove_file(&temp_path);
            return Err(ConvertError::conversion_failed(format!(
                "FFmpeg exited with code {}",
                code
            )));
        }
        None => {
            let _ = std::fs::remove_file(&temp_path);
            return Err(ConvertError::conversion_failed(
                "FFmpeg was terminated by signal",
            ));
        }
    }

    // Verify output was created
    if !temp_path.exists() {
        return Err(ConvertError::conversion_failed(
            "FFmpeg completed but output file was not created",
        ));
    }

    // Atomic copy to final destination
    atomic_copy(&temp_path, output)?;

    // Clean up temp file
    let _ = std::fs::remove_file(&temp_path);

    let duration_ms = start.elapsed().as_millis() as u64;
    emit_progress(app, job_id, 100, "Done");

    Ok(ConvertResult {
        output_path: output.to_string_lossy().to_string(),
        duration_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Validation tests ──

    #[test]
    fn test_validate_audio_to_audio_ok() {
        assert!(validate_conversion("mp3", "wav").is_ok());
        assert!(validate_conversion("wav", "flac").is_ok());
        assert!(validate_conversion("flac", "mp3").is_ok());
        assert!(validate_conversion("aac", "ogg").is_ok());
        assert!(validate_conversion("m4a", "opus").is_ok());
    }

    #[test]
    fn test_validate_video_to_gif_ok() {
        assert!(validate_conversion("mp4", "gif").is_ok());
        assert!(validate_conversion("mkv", "gif").is_ok());
        assert!(validate_conversion("avi", "gif").is_ok());
        assert!(validate_conversion("mov", "gif").is_ok());
        assert!(validate_conversion("webm", "gif").is_ok());
    }

    #[test]
    fn test_validate_unsupported_input_format() {
        let err = validate_conversion("png", "mp3").unwrap_err();
        assert_eq!(err.code, "UNSUPPORTED_FORMAT");
    }

    #[test]
    fn test_validate_video_to_non_gif_unsupported() {
        let err = validate_conversion("mp4", "mp3").unwrap_err();
        assert_eq!(err.code, "UNSUPPORTED_FORMAT");
    }

    #[test]
    fn test_validate_audio_to_video_unsupported() {
        let err = validate_conversion("mp3", "mp4").unwrap_err();
        assert_eq!(err.code, "UNSUPPORTED_FORMAT");
    }

    // ── Argument building tests ──

    #[test]
    fn test_build_args_audio_basic() {
        let args = build_ffmpeg_args("input.wav", "output.mp3", "mp3", None);
        assert!(args.contains(&"-i".to_string()));
        assert!(args.contains(&"input.wav".to_string()));
        assert!(args.contains(&"-y".to_string()));
        assert!(args.contains(&"output.mp3".to_string()));
        // No quality flag when quality is None
        assert!(!args.contains(&"-q:a".to_string()));
    }

    #[test]
    fn test_build_args_audio_with_quality() {
        let args = build_ffmpeg_args("input.wav", "output.mp3", "mp3", Some(85));
        assert!(args.contains(&"-q:a".to_string()));
        // Quality 85 → VBR ~1 (high quality)
        let q_idx = args.iter().position(|a| a == "-q:a").unwrap();
        let vbr_val: u32 = args[q_idx + 1].parse().unwrap();
        assert!(vbr_val <= 2, "High quality should map to low VBR number");
    }

    #[test]
    fn test_build_args_video_to_gif() {
        let args = build_ffmpeg_args("input.mp4", "output.gif", "gif", None);
        assert!(args.contains(&"-vf".to_string()));
        let vf_idx = args.iter().position(|a| a == "-vf").unwrap();
        assert!(args[vf_idx + 1].contains("fps=10"));
        assert!(args[vf_idx + 1].contains("scale=480"));
        assert!(args[vf_idx + 1].contains("lanczos"));
    }
}

