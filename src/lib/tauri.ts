/**
 * Typed Tauri invoke wrappers.
 * CLAUDE.md §5 — IPC Command Contract.
 *
 * These wrappers provide type safety for frontend → backend communication.
 * During Phase 1, the Rust backend has placeholder commands; these wrappers
 * will be used as conversion logic is implemented in subsequent phases.
 */

import type { ConvertOptions, ConvertResult } from "../types";

export interface FileInfo {
  name: string;
  size: number;
  path: string;
}

/**
 * Check if we are running inside Tauri (production) or pure browser (dev).
 */
export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/**
 * Invoke a Tauri command with type safety.
 * Falls back gracefully when not running in Tauri (dev mode in browser).
 */
export async function invoke<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  if (!isTauri()) {
    throw new Error(
      `Tauri command "${command}" is not available in browser dev mode. Run with 'npm run tauri dev' instead.`
    );
  }
  // Dynamic import to avoid breaking browser-only dev mode
  const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
  return tauriInvoke<T>(command, args);
}

/**
 * Convert a single file.
 * CLAUDE.md §5 — standard command signature.
 * Routes to image, data, document, or audio/video (FFmpeg) converter based on extension.
 */
export async function convertFile(
  inputPath: string,
  outputPath: string,
  options: ConvertOptions
): Promise<ConvertResult> {
  return invoke<ConvertResult>("convert_file", {
    inputPath,
    outputPath,
    options,
  });
}

/**
 * Create an archive (ZIP / TAR.GZ) from multiple files.
 * CLAUDE.md §5 — Phase 5 archive command.
 */
export async function createArchive(
  inputPaths: string[],
  outputPath: string,
  options: ConvertOptions
): Promise<ConvertResult> {
  return invoke<ConvertResult>("create_archive", {
    inputPaths,
    outputPath,
    options,
  });
}

/**
 * Convert multiple images into a single PDF.
 * CLAUDE.md §5 — Phase 6 images-to-PDF command.
 */
export async function convertImagesToPdf(
  inputPaths: string[],
  outputPath: string,
  options: ConvertOptions
): Promise<ConvertResult> {
  return invoke<ConvertResult>("convert_images_to_pdf", {
    inputPaths,
    outputPath,
    options,
  });
}

/**
 * Get file metadata (name, size, path) from an absolute path.
 * Used after Tauri native drag-and-drop to populate the queue.
 */
export async function getFileInfo(path: string): Promise<FileInfo> {
  return invoke<FileInfo>("get_file_info", { path });
}

/**
 * Open an output file with the system's default application.
 * In browser dev mode this falls back to a no-op.
 */
export async function openOutput(path: string): Promise<void> {
  if (!isTauri()) {
    return;
  }

  const { openPath } = await import("@tauri-apps/plugin-opener");
  await openPath(path);
}

/**
 * Download a blob in browser dev mode (fallback for Tauri open).
 */
export function downloadBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

/**
 * Listen to conversion progress events.
 * CLAUDE.md §5 — event name: "conversion-progress"
 */
export async function onConversionProgress(
  callback: (event: { jobId: string; percent: number; stage: string }) => void
): Promise<() => void> {
  if (!isTauri()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  return listen("conversion-progress", (e) => callback(e.payload as { jobId: string; percent: number; stage: string }));
}
