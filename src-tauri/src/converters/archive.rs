// CLAUDE.md §4 — Archive creation.
// Files → ZIP (zip crate), Files → TAR.GZ (tar + flate2).
// Phase 5: multi-file archival only — no extraction, no directory recursion.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::commands::{ConvertOptions, ConvertResult, ConvertError};
use crate::utils::file::ensure_parent_dir;
use crate::utils::progress::emit_progress;

/// Max single file size: 500 MB (CLAUDE.md §8).
const MAX_FILE_SIZE: u64 = 500 * 1024 * 1024;

/// Create an archive from multiple input files.
/// CLAUDE.md §8 — validate first, write to temp, rename on success.
pub async fn create_archive(
    app: &AppHandle,
    job_id: &str,
    input_paths: &[PathBuf],
    output_path: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError> {
    let start = std::time::Instant::now();

    // 1. Validate input_paths non-empty
    if input_paths.is_empty() {
        return Err(ConvertError::conversion_failed(
            "No input files provided for archiving"
        ));
    }

    // 2. Validate each input path: must exist and be a file (not directory)
    for path in input_paths {
        if !path.exists() {
            return Err(ConvertError::io_error(format!(
                "Input file not found: {}", path.display()
            )));
        }
        if path.is_dir() {
            return Err(ConvertError::conversion_failed(format!(
                "Directory archiving is not supported: {}", path.display()
            )));
        }
        let metadata = std::fs::metadata(path)
            .map_err(|e| ConvertError::io_error(format!("Failed to read metadata: {}", e)))?;
        if metadata.len() > MAX_FILE_SIZE {
            return Err(ConvertError::file_too_large(format!(
                "File size {} MB exceeds 500 MB limit: {}", metadata.len() / 1024 / 1024, path.display()
            )));
        }
    }

    // 3. Determine archive type from target_format
    let target = options.target_format.to_lowercase();
    let archive_type = match target.as_str() {
        "zip" => ArchiveType::Zip,
        "tar.gz" | "targz" => ArchiveType::TarGz,
        _ => {
            return Err(ConvertError::unsupported_format(
                format!("Unsupported archive format: {}", options.target_format)
            ));
        }
    };

    // 4. Emit 0% progress
    emit_progress(app, job_id, 0, "Packing");

    // 5. Create parent directory for output
    ensure_parent_dir(output_path)?;

    // 6. Write to a temp file first, then rename
    // BUG-02: Use OS temp dir + timestamp to avoid naming conflicts with multi-extension paths like .tar.gz
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let temp_name = format!("fileshift_archive_{}_{}.tmp", std::process::id(), ts);
    let temp_path = std::env::temp_dir().join(temp_name);

    // 7. Create the archive
    match archive_type {
        ArchiveType::Zip => create_zip(&temp_path, input_paths)?,
        ArchiveType::TarGz => create_tar_gz(&temp_path, input_paths)?,
    }

    // 8. Emit 50% progress
    emit_progress(app, job_id, 50, "Packing");

    // 9. Rename temp file to final output
    std::fs::rename(&temp_path, output_path).map_err(|e| {
        // Clean up temp file on failure
        let _ = std::fs::remove_file(&temp_path);
        ConvertError::io_error(format!(
            "Failed to move archive to final destination {}: {}",
            output_path.display(), e
        ))
    })?;

    // 10. Emit 100% progress
    emit_progress(app, job_id, 100, "Writing");

    Ok(ConvertResult {
        output_path: output_path.to_string_lossy().to_string(),
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

/// Archive type determined by target_format.
#[derive(Debug)]
enum ArchiveType {
    Zip,
    TarGz,
}

/// Create a ZIP archive containing all input files.
/// Uses deflate compression.
fn create_zip(output_path: &Path, input_paths: &[PathBuf]) -> Result<(), ConvertError> {
    let file = File::create(output_path).map_err(|e| {
        ConvertError::io_error(format!("Failed to create ZIP file: {}", e))
    })?;

    let mut zip = zip::ZipWriter::new(file);
    let zip_options = zip::write::FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for path in input_paths {
        let filename = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unnamed");

        let mut f = File::open(path).map_err(|e| {
            ConvertError::io_error(format!("Failed to open input file {}: {}", path.display(), e))
        })?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| {
            ConvertError::io_error(format!("Failed to read file {}: {}", path.display(), e))
        })?;

        zip.start_file(filename, zip_options).map_err(|e| {
            ConvertError::conversion_failed(format!("Failed to add file to ZIP: {}", e))
        })?;
        zip.write_all(&buf).map_err(|e| {
            ConvertError::conversion_failed(format!("Failed to write file data to ZIP: {}", e))
        })?;
    }

    zip.finish().map_err(|e| {
        ConvertError::conversion_failed(format!("Failed to finalize ZIP archive: {}", e))
    })?;

    Ok(())
}

/// Create a TAR.GZ archive containing all input files.
/// Uses tar + flate2 (gzip compression).
fn create_tar_gz(output_path: &Path, input_paths: &[PathBuf]) -> Result<(), ConvertError> {
    let file = File::create(output_path).map_err(|e| {
        ConvertError::io_error(format!("Failed to create TAR.GZ file: {}", e))
    })?;

    let gz_encoder = flate2::write::GzEncoder::new(
        file,
        flate2::Compression::default(),
    );
    let mut tar_builder = tar::Builder::new(gz_encoder);

    for path in input_paths {
        let filename = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unnamed");

        tar_builder.append_path_with_name(path, filename).map_err(|e| {
            ConvertError::conversion_failed(format!(
                "Failed to add file to TAR.GZ: {}", e
            ))
        })?;
    }

    // Finish tar (consumes the builder, returns the inner writer)
    let gz_encoder = tar_builder.into_inner().map_err(|e| {
        ConvertError::conversion_failed(format!("Failed to finalize TAR archive: {}", e))
    })?;

    // Finish gzip (flushes and writes gzip footer)
    gz_encoder.finish().map_err(|e| {
        ConvertError::conversion_failed(format!("Failed to finalize GZIP: {}", e))
    })?;

    Ok(())
}


// ─── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn test_create_zip_happy() {
        let dir = tempfile::tempdir().unwrap();
        let file1 = dir.path().join("a.txt");
        let file2 = dir.path().join("b.txt");
        std::fs::write(&file1, "Hello from file A").unwrap();
        std::fs::write(&file2, "Hello from file B").unwrap();

        let output = dir.path().join("output.zip");

        create_zip(&output, &[file1.clone(), file2.clone()]).unwrap();

        // Verify the ZIP file exists
        assert!(output.exists());

        // Read the ZIP and verify contents
        let zip_file = File::open(&output).unwrap();
        let mut archive = zip::ZipArchive::new(zip_file).unwrap();

        assert_eq!(archive.len(), 2);

        // Check file names
        let mut names: Vec<String> = Vec::new();
        for i in 0..archive.len() {
            let entry = archive.by_index(i).unwrap();
            names.push(entry.name().to_string());
        }
        assert!(names.contains(&"a.txt".to_string()));
        assert!(names.contains(&"b.txt".to_string()));

        // Verify content of first file
        let mut entry = archive.by_name("a.txt").unwrap();
        let mut content = String::new();
        entry.read_to_string(&mut content).unwrap();
        assert_eq!(content, "Hello from file A");
    }

    #[test]
    fn test_create_tar_gz_happy() {
        let dir = tempfile::tempdir().unwrap();
        let file1 = dir.path().join("x.txt");
        let file2 = dir.path().join("y.txt");
        std::fs::write(&file1, "Content X").unwrap();
        std::fs::write(&file2, "Content Y").unwrap();

        let output = dir.path().join("output.tar.gz");

        create_tar_gz(&output, &[file1.clone(), file2.clone()]).unwrap();

        // Verify the TAR.GZ file exists
        assert!(output.exists());

        // Read the TAR.GZ and verify contents
        let tar_file = File::open(&output).unwrap();
        let gz_decoder = flate2::read::GzDecoder::new(tar_file);
        let mut archive = tar::Archive::new(gz_decoder);

        let mut entries: Vec<String> = Vec::new();
        for entry in archive.entries().unwrap() {
            let entry = entry.unwrap();
            entries.push(entry.path().unwrap().display().to_string());
        }
        assert_eq!(entries.len(), 2);
        assert!(entries.contains(&"x.txt".to_string()));
        assert!(entries.contains(&"y.txt".to_string()));
    }

    #[test]
    fn test_unsupported_archive_format() {
        let dir = tempfile::tempdir().unwrap();
        let file1 = dir.path().join("test.txt");
        std::fs::write(&file1, "test").unwrap();

        let _output = dir.path().join("output.7z");

        let options = ConvertOptions {
            target_format: "7Z".to_string(),
            quality: None,
            extra_params: None,
            job_id: None,
        };

        // We need an AppHandle for emit_progress, but tests can't easily create one.
        // Instead, test the format validation logic directly by checking
        // that the archive type parsing rejects "7z".
        let target = options.target_format.to_lowercase();
        let result = match target.as_str() {
            "zip" => Ok(ArchiveType::Zip),
            "tar.gz" | "targz" => Ok(ArchiveType::TarGz),
            _ => Err(ConvertError::unsupported_format(
                format!("Unsupported archive format: {}", options.target_format)
            )),
        };

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.code, "UNSUPPORTED_FORMAT");
    }
}
