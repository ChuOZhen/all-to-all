// E2E integration tests for FFmpeg sidecar binary.
// These tests require a real FFmpeg binary in src-tauri/binaries/.
// Run with: cargo test --test audio_e2e -- --ignored
//
// They are #[ignore]'d to avoid CI failures when only placeholder
// binaries are present. CI environments should either:
//  1. Run scripts/create-placeholders.sh (build passes, tests skipped)
//  2. Run scripts/download-ffmpeg.sh (real binary, tests can run)

use std::io::Write;
use std::path::PathBuf;

/// Maximum acceptable file size for "real" FFmpeg (placeholder is ~11 bytes).
const MIN_REAL_BINARY_SIZE: u64 = 1_000_000; // 1 MB

/// Locate the FFmpeg sidecar binary path for the current platform.
fn ffmpeg_sidecar_path() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let binaries_dir = manifest_dir.join("binaries");

    #[cfg(target_os = "windows")]
    {
        binaries_dir.join("ffmpeg-x86_64-pc-windows-msvc.exe")
    }
    #[cfg(target_os = "linux")]
    {
        binaries_dir.join("ffmpeg-x86_64-unknown-linux-gnu")
    }
    #[cfg(target_os = "macos")]
    {
        binaries_dir.join("ffmpeg-x86_64-apple-darwin")
    }
}

/// Check if the sidecar binary is a real FFmpeg (not a placeholder).
fn is_real_ffmpeg(path: &std::path::Path) -> bool {
    if !path.exists() {
        return false;
    }
    path.metadata()
        .map(|m| m.len() > MIN_REAL_BINARY_SIZE)
        .unwrap_or(false)
}

/// Generate a minimal valid WAV file (1 second of 440Hz sine wave, 44100 Hz, mono, 16-bit).
/// Using a sine wave instead of silence to ensure encoders produce non-trivial output.
fn generate_test_wav(path: &std::path::Path) -> std::io::Result<()> {
    let sample_rate: u32 = 44100;
    let duration_secs: u32 = 1;
    let num_samples = sample_rate * duration_secs;
    let data_size = num_samples * 2; // 16-bit = 2 bytes per sample

    let file = std::fs::File::create(path)?;
    let mut w = std::io::BufWriter::new(file);

    // RIFF header
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_size).to_le_bytes())?;
    w.write_all(b"WAVE")?;

    // fmt chunk
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;       // chunk size
    w.write_all(&1u16.to_le_bytes())?;         // PCM format
    w.write_all(&1u16.to_le_bytes())?;         // mono
    w.write_all(&sample_rate.to_le_bytes())?;  // sample rate
    w.write_all(&(sample_rate * 2).to_le_bytes())?; // byte rate
    w.write_all(&2u16.to_le_bytes())?;         // block align
    w.write_all(&16u16.to_le_bytes())?;        // bits per sample

    // data chunk
    w.write_all(b"data")?;
    w.write_all(&data_size.to_le_bytes())?;

    // Write 440Hz sine wave at moderate amplitude
    let frequency: f64 = 440.0;
    let amplitude: f64 = 0.3 * 32767.0; // 30% volume to avoid clipping
    for i in 0..num_samples {
        let t = i as f64 / sample_rate as f64;
        let sample = (amplitude * (2.0 * std::f64::consts::PI * frequency * t).sin()) as i16;
        w.write_all(&sample.to_le_bytes())?;
    }

    w.flush()?;
    Ok(())
}

/// E2E: Verify the real FFmpeg binary exists and reports version.
#[test]
#[ignore = "Requires real FFmpeg binary (run: cargo test -- --ignored)"]
fn test_ffmpeg_binary_exists_and_version() {
    let ffmpeg_path = ffmpeg_sidecar_path();
    assert!(
        is_real_ffmpeg(&ffmpeg_path),
        "FFmpeg binary not found or is placeholder at: {:?}\n\
         Run scripts/download-ffmpeg.ps1 or .sh to install real binary.",
        ffmpeg_path
    );

    let output = std::process::Command::new(&ffmpeg_path)
        .arg("-version")
        .output()
        .expect("Failed to execute FFmpeg");

    assert!(output.status.success(), "FFmpeg -version failed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("ffmpeg version"),
        "Unexpected FFmpeg output: {}",
        stdout
    );
}

/// E2E: Convert WAV → MP3 using the real FFmpeg binary.
/// Validates that the sidecar binary can perform actual audio conversion
/// with the same argument structure that the converter uses.
#[test]
#[ignore = "Requires real FFmpeg binary (run: cargo test -- --ignored)"]
fn test_e2e_wav_to_mp3_conversion() {
    let ffmpeg_path = ffmpeg_sidecar_path();
    if !is_real_ffmpeg(&ffmpeg_path) {
        eprintln!(
            "SKIP: Real FFmpeg not found at {:?}. \
             Run scripts/download-ffmpeg.ps1 or .sh",
            ffmpeg_path
        );
        return;
    }

    let temp_dir = std::env::temp_dir().join("fileshift_e2e_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let input_wav = temp_dir.join("test_input.wav");
    let output_mp3 = temp_dir.join("test_output.mp3");

    // Clean up any previous test artifacts
    std::fs::remove_file(&output_mp3).ok();

    // Generate test WAV file
    generate_test_wav(&input_wav).expect("Failed to generate test WAV");
    assert!(input_wav.exists(), "Test WAV was not created");

    // Build the same arguments the converter uses:
    // ffmpeg -i input.wav -y -q:a 1 output.mp3
    let result = std::process::Command::new(&ffmpeg_path)
        .args([
            "-i",
            &input_wav.to_string_lossy(),
            "-y",
            "-q:a",
            "1", // VBR quality (high quality)
            &output_mp3.to_string_lossy(),
        ])
        .output()
        .expect("Failed to execute FFmpeg");

    assert!(
        result.status.success(),
        "FFmpeg conversion failed.\nstderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );

    // Verify output
    assert!(output_mp3.exists(), "Output MP3 file was not created");
    let output_size = output_mp3.metadata().map(|m| m.len()).unwrap_or(0);
    assert!(output_size > 0, "Output MP3 file is empty (0 bytes)");

    // MP3 file should be at least 1KB for 1 second of audio
    assert!(
        output_size > 1024,
        "Output MP3 file suspiciously small: {} bytes",
        output_size
    );

    // Clean up
    std::fs::remove_file(&input_wav).ok();
    std::fs::remove_file(&output_mp3).ok();
}

/// E2E: Convert WAV → FLAC (lossless) to verify multi-format support.
#[test]
#[ignore = "Requires real FFmpeg binary (run: cargo test -- --ignored)"]
fn test_e2e_wav_to_flac_conversion() {
    let ffmpeg_path = ffmpeg_sidecar_path();
    if !is_real_ffmpeg(&ffmpeg_path) {
        eprintln!(
            "SKIP: Real FFmpeg not found at {:?}",
            ffmpeg_path
        );
        return;
    }

    let temp_dir = std::env::temp_dir().join("fileshift_e2e_test");
    std::fs::create_dir_all(&temp_dir).ok();

    let input_wav = temp_dir.join("flac_test_input.wav");
    let output_flac = temp_dir.join("flac_test_output.flac");
    std::fs::remove_file(&output_flac).ok();

    generate_test_wav(&input_wav).expect("Failed to generate WAV");

    // ffmpeg -i input.wav -y output.flac
    let result = std::process::Command::new(&ffmpeg_path)
        .args([
            "-i",
            &input_wav.to_string_lossy(),
            "-y",
            &output_flac.to_string_lossy(),
        ])
        .output()
        .expect("Failed to execute FFmpeg");

    assert!(
        result.status.success(),
        "FFmpeg WAV→FLAC failed.\nstderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(output_flac.exists(), "FLAC output was not created");
    assert!(
        output_flac.metadata().unwrap().len() > 0,
        "FLAC output is empty"
    );

    // Clean up
    std::fs::remove_file(&input_wav).ok();
    std::fs::remove_file(&output_flac).ok();
}

/// E2E: Verify FFmpeg supports all audio codecs used by the app.
/// Tests that the binary has the necessary encoders/decoders.
#[test]
#[ignore = "Requires real FFmpeg binary (run: cargo test -- --ignored)"]
fn test_e2e_ffmpeg_codec_support() {
    let ffmpeg_path = ffmpeg_sidecar_path();
    if !is_real_ffmpeg(&ffmpeg_path) {
        eprintln!("SKIP: Real FFmpeg not found");
        return;
    }

    // Check encoders
    let output = std::process::Command::new(&ffmpeg_path)
        .args(["-encoders"])
        .output()
        .expect("Failed to execute FFmpeg");

    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify required audio encoders are available
    for codec in ["mp3", "flac", "aac", "libvorbis"] {
        assert!(
            stdout.to_lowercase().contains(codec),
            "FFmpeg missing encoder for: {}",
            codec
        );
    }
}
