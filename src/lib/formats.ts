/**
 * Format registry — Phase 10.
 * CLAUDE.md §4 — Image: raster↔raster + SVG→PNG/JPG.
 *           Data: JSON↔CSV/YAML/TOML/XML + Base64 encode/decode.
 *           Document: TXT→PDF + MD↔HTML.
 *           Archive: Files → ZIP / TAR.GZ.
 *           Audio: MP3/WAV/FLAC/AAC/OGG/M4A/OPUS ↔ any audio (FFmpeg).
 *           Video: MP4/MKV/AVI/MOV/WEBM → GIF (FFmpeg).
 */

export const GLOBAL_TARGET_FORMATS = [
  "PNG",
  "JPG",
  "WEBP",
  "BMP",
  "TIFF",
  "GIF",
  "JSON",
  "CSV",
  "YAML",
  "TOML",
  "XML",
  "BASE64",
  "PDF",
  "HTML",
  "MD",
  "ZIP",
  "TAR.GZ",
  "MP3",
  "WAV",
  "FLAC",
  "AAC",
  "OGG",
  "M4A",
  "OPUS",
] as const;

export const FILE_TARGET_FORMATS = [
  "PNG",
  "JPG",
  "DOCX",
  "PDF",
] as const;

/** Target formats for raster image inputs (PNG/JPG/WebP/BMP/TIFF/GIF). */
export const IMAGE_TARGET_FORMATS = [
  "PNG",
  "JPG",
  "WEBP",
  "BMP",
  "TIFF",
  "GIF",
] as const;

/** Target formats for SVG inputs — only PNG and JPG. */
export const SVG_TARGET_FORMATS = [
  "PNG",
  "JPG",
] as const;

/** Target formats for data file inputs (JSON/CSV/YAML/TOML/XML). */
export const DATA_TARGET_FORMATS = [
  "JSON",
  "CSV",
  "YAML",
  "TOML",
  "XML",
  "BASE64",
] as const;

/** Target formats for Base64 inputs — decoded output formats. */
export const BASE64_DECODE_TARGETS = [
  "JSON",
  "CSV",
  "YAML",
  "TOML",
  "XML",
  "TXT",
] as const;

/** Target formats for TXT inputs — only PDF. */
export const TXT_TARGET_FORMATS = ["PDF"] as const;

/** Target formats for Markdown inputs — only HTML. */
export const MD_TARGET_FORMATS = ["HTML"] as const;

/** Target formats for HTML inputs — only MD (Markdown). */
export const HTML_TARGET_FORMATS = ["MD"] as const;

/** Target formats for archive creation — ZIP and TAR.GZ.
 * These are multi-file targets used when archiving via convertAll. */
export const ARCHIVE_TARGET_FORMATS = ["ZIP", "TAR.GZ"] as const;

/** Target formats for audio inputs (MP3/WAV/FLAC/AAC/OGG/M4A/OPUS) — all audio formats.
 * FFmpeg handles audio-to-audio transcoding. */
export const AUDIO_TARGET_FORMATS = [
  "MP3",
  "WAV",
  "FLAC",
  "AAC",
  "OGG",
  "M4A",
  "OPUS",
] as const;

/** Target formats for video inputs (MP4/MKV/AVI/MOV/WEBM) — GIF only.
 * Full video conversion is deferred to Phase 3. */
export const VIDEO_TARGET_FORMATS = ["GIF"] as const;

/**
 * Category definitions for grouping.
 */
export type FormatCategory = "image" | "document" | "audio" | "video" | "archive" | "data" | "font";

export interface FormatInfo {
  category: FormatCategory;
  label: string;
  extensions: string[];
}

export const FORMAT_CATEGORIES: Record<FormatCategory, FormatInfo> = {
  image: { category: "image", label: "Image", extensions: ["PNG", "JPG", "JPEG", "WEBP", "BMP", "TIFF", "TIF", "GIF", "AVIF", "SVG", "HEIC"] },
  document: { category: "document", label: "Document", extensions: ["PDF", "DOCX", "DOC", "TXT", "MD", "MARKDOWN", "HTML"] },
  audio: { category: "audio", label: "Audio", extensions: ["MP3", "WAV", "FLAC", "AAC", "OGG", "M4A", "OPUS"] },
  video: { category: "video", label: "Video", extensions: ["MP4", "MKV", "AVI", "MOV", "WEBM"] },
  archive: { category: "archive", label: "Archive", extensions: ["ZIP", "TAR", "GZ", "7Z"] },
  data: { category: "data", label: "Data", extensions: ["JSON", "CSV", "YAML", "YML", "TOML", "XML", "BASE64", "B64"] },
  font: { category: "font", label: "Font", extensions: ["TTF", "OTF", "WOFF", "WOFF2"] },
};

const RASTER_IMAGE_EXTS = ["PNG", "JPG", "JPEG", "WEBP", "BMP", "TIFF", "TIF", "GIF"];
const DATA_FILE_EXTS = ["JSON", "CSV", "YAML", "YML", "TOML", "XML"];
const BASE64_FILE_EXTS = ["BASE64", "B64"];
const TXT_EXT = ["TXT"];
const MD_EXT = ["MD", "MARKDOWN"];
const HTML_EXT = ["HTML"];
const ARCHIVE_INPUT_EXTS = ["ZIP", "TAR", "GZ", "7Z"];
const AUDIO_INPUT_EXTS = ["MP3", "WAV", "FLAC", "AAC", "OGG", "M4A", "OPUS"];
const VIDEO_INPUT_EXTS = ["MP4", "MKV", "AVI", "MOV", "WEBM"];

/**
 * Get the category for a given file name based on its extension.
 */
export function getFormatCategory(fileName: string): FormatCategory {
  const ext = fileName.split(".").pop()?.toUpperCase() ?? "";
  for (const [cat, info] of Object.entries(FORMAT_CATEGORIES)) {
    if (info.extensions.includes(ext)) return cat as FormatCategory;
  }
  return "document";
}

/**
 * Get available target formats for a given input file.
 * SVG → PNG/JPG; raster images → all raster formats;
 * data files (JSON/CSV/YAML/TOML/XML) → all data formats + Base64;
 * Base64/B64 → decoded data formats + TXT;
 * TXT → PDF; MD/MARKDOWN → HTML; HTML → MD;
 * audio inputs (MP3/WAV/FLAC/AAC/OGG/M4A/OPUS) → all audio formats;
 * video inputs (MP4/MKV/AVI/MOV/WEBM) → GIF only;
 * archive inputs (ZIP/TAR/GZ/7Z) → empty (extraction not yet supported);
 * others → default list.
 */
export function getTargetFormatsForFile(fileName: string): string[] {
  const ext = fileName.split(".").pop()?.toUpperCase() ?? "";

  if (ext === "SVG") {
    return [...SVG_TARGET_FORMATS];
  }

  if (RASTER_IMAGE_EXTS.includes(ext)) {
    return [...IMAGE_TARGET_FORMATS];
  }

  if (BASE64_FILE_EXTS.includes(ext)) {
    return [...BASE64_DECODE_TARGETS];
  }

  if (DATA_FILE_EXTS.includes(ext)) {
    return [...DATA_TARGET_FORMATS];
  }

  if (MD_EXT.includes(ext)) {
    return [...MD_TARGET_FORMATS];
  }

  if (HTML_EXT.includes(ext)) {
    return [...HTML_TARGET_FORMATS];
  }

  if (TXT_EXT.includes(ext)) {
    return [...TXT_TARGET_FORMATS];
  }

  // Audio inputs: transcode to any audio format via FFmpeg
  if (AUDIO_INPUT_EXTS.includes(ext)) {
    return [...AUDIO_TARGET_FORMATS];
  }

  // Video inputs: only GIF extraction is supported (full video conversion is Phase 3)
  if (VIDEO_INPUT_EXTS.includes(ext)) {
    return [...VIDEO_TARGET_FORMATS];
  }

  // Archive inputs: no extraction support yet (Phase 5 only creates archives)
  if (ARCHIVE_INPUT_EXTS.includes(ext)) {
    return [];
  }

  // Non-image/non-data/non-document files fall back to the default format list
  return [...FILE_TARGET_FORMATS];
}
