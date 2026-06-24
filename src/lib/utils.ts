/**
 * Format human-readable file size.
 * Why: UI needs to display file sizes consistently.
 */
export function formatFileSize(bytes: number): string {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + " " + sizes[i];
}

/**
 * Generate a unique ID.
 * Why: QueueItem needs a unique identifier; crypto.randomUUID is available in modern browsers and Tauri webview.
 */
export function generateId(): string {
  if (typeof crypto !== "undefined" && crypto.randomUUID) {
    return crypto.randomUUID();
  }
  // Fallback for older environments
  return Date.now().toString(36) + Math.random().toString(36).substring(2);
}

/**
 * Get file extension (uppercased, without dot).
 */
export function getFileExtension(fileName: string): string {
  const lastDot = fileName.lastIndexOf(".");
  if (lastDot === -1 || lastDot === fileName.length - 1) return "";
  return fileName.substring(lastDot + 1).toUpperCase();
}

/**
 * Get the Material Symbol icon name for a given file type.
 * Why: FileRow needs to display different icons for different file types.
 */
export function getFileIcon(fileName: string): string {
  const ext = getFileExtension(fileName).toLowerCase();
  const imageExts = ["png", "jpg", "jpeg", "webp", "bmp", "tiff", "gif", "avif", "svg", "heic"];
  const docExts = ["pdf", "docx", "doc", "txt", "md", "html", "rtf"];
  const audioExts = ["mp3", "wav", "flac", "aac", "ogg", "m4a", "opus"];
  const videoExts = ["mp4", "mkv", "avi", "mov", "webm"];
  const archiveExts = ["zip", "tar", "gz", "7z", "rar"];
  const dataExts = ["json", "csv", "yaml", "yml", "toml", "xml"];

  if (imageExts.includes(ext)) return "image";
  if (docExts.includes(ext)) return "description";
  if (audioExts.includes(ext)) return "audio_file";
  if (videoExts.includes(ext)) return "movie";
  if (archiveExts.includes(ext)) return "folder_zip";
  if (dataExts.includes(ext)) return "database";
  return "draft";
}

