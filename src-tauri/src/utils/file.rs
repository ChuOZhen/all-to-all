// CLAUDE.md §2 / §8 — File utilities.
// Path helpers, temp directory management, atomic copy.

use std::fs;
use std::path::{Path, PathBuf};
use crate::commands::ConvertError;

/// Ensure the parent directory of `path` exists, creating it if needed.
pub fn ensure_parent_dir(path: &Path) -> Result<(), ConvertError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|e| {
                ConvertError::io_error(format!("Failed to create directory {}: {}", parent.display(), e))
            })?;
        }
    }
    Ok(())
}

/// Generate a temporary output path in the OS temp directory.
/// Uses the input file's stem + process ID to avoid collisions.
pub fn temp_output_path(input_path: &Path, target_ext: &str) -> Result<PathBuf, ConvertError> {
    let stem = input_path.file_stem()
        .ok_or_else(|| ConvertError::io_error("Invalid input file name: no file stem"))?;
    let temp_dir = std::env::temp_dir();
    let temp_file = temp_dir.join(format!(
        "{}__{}.{}",
        stem.to_string_lossy(),
        std::process::id(),
        target_ext
    ));
    Ok(temp_file)
}

/// Atomically copy a file: first copy to a temp file in the same directory,
/// then rename to overwrite the destination. Ensures partial writes don't
/// corrupt the output file.
pub fn atomic_copy(from: &Path, to: &Path) -> Result<(), ConvertError> {
    ensure_parent_dir(to)?;

    // Write to a temporary file in the same directory as the target
    let temp_dest = to.with_extension(format!("tmp_{}", std::process::id()));

    fs::copy(from, &temp_dest).map_err(|e| {
        ConvertError::io_error(format!("Failed to copy to temp {}: {}", temp_dest.display(), e))
    })?;

    // Rename — on Windows this replaces the destination if it exists
    fs::rename(&temp_dest, to).map_err(|e| {
        // Clean up the temp file on failure
        let _ = fs::remove_file(&temp_dest);
        ConvertError::io_error(format!("Failed to move to final destination {}: {}", to.display(), e))
    })?;

    Ok(())
}
