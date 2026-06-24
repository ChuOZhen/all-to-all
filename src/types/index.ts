// CLAUDE.md §5 — IPC ConvertOptions
export interface ConvertOptions {
  targetFormat: string;
  quality?: number;
  extraParams?: Record<string, string>;
  jobId?: string;
}

// CLAUDE.md §5 — Progress event payload
export interface ProgressEvent {
  jobId: string;
  percent: number; // 0–100
  stage: string;
}

// CLAUDE.md §5 — Convert result
export interface ConvertResult {
  outputPath: string;
  durationMs: number;
}

// CLAUDE.md §5 — Convert error codes
export type ConvertErrorCode =
  | "UNSUPPORTED_FORMAT"
  | "FILE_TOO_LARGE"
  | "ENGINE_MISSING"
  | "IO_ERROR"
  | "CONVERSION_FAILED";

export interface ConvertError {
  code: ConvertErrorCode;
  message: string;
}

// CLAUDE.md §7 — Queue item status
export type QueueItemStatus =
  | "queued"
  | "converting"
  | "completed"
  | "error"
  | "cancelled";

// CLAUDE.md §7 — QueueItem
export interface QueueItem {
  id: string;
  name: string;
  size: number; // bytes
  inputPath: string;
  outputPath?: string;
  targetFormat: string;
  status: QueueItemStatus;
  progress: number; // 0–100
  error?: string;
  createdAt: number; // epoch ms
}

// Simplified file input for addFiles (works with both File API and Tauri paths)
export interface FileInput {
  name: string;
  size: number;
  path?: string;
}

// CLAUDE.md §9 — Settings
export type ThemeMode = "light" | "dark" | "system";

export interface AppSettings {
  outputDir: string | null;
  maxConcurrent: number;
  maxFileSizeMb: number;
  theme: ThemeMode;
  historyLimit: number;
  defaultQuality: number;
}

// CLAUDE.md §10 — History entry
export interface HistoryEntry {
  id: string;
  inputName: string;
  outputName: string;
  targetFormat: string;
  sizeBytes: number;
  durationMs: number;
  timestamp: number;
  status: QueueItemStatus;
}

// Navigation views
export type ViewName = "converter" | "history" | "settings";
