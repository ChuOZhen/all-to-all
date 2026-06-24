/**
 * HistoryList — Conversion history view.
 * CLAUDE.md §10 — shows sortable table of past conversions.
 * Displays: status icon, input → output, format, size, duration, timestamp.
 * Actions: Clear History (top), per-entry Remove.
 * Sorted by timestamp descending; capped at settings.historyLimit.
 */

import { useMemo } from "react";
import { useHistoryStore } from "../../stores/historyStore";
import { formatFileSize } from "../../lib/utils";
import type { QueueItemStatus } from "../../types";

/** Format milliseconds into a human-readable duration string. */
function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms}ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(1)}s`;
  const mins = Math.floor(ms / 60_000);
  const secs = Math.round((ms % 60_000) / 1000);
  return `${mins}m ${secs}s`;
}

/** Map a QueueItemStatus to its Material Symbol icon name. */
function statusIcon(status: QueueItemStatus): string {
  switch (status) {
    case "completed":
      return "check_circle";
    case "error":
      return "error";
    case "converting":
      return "sync";
    case "cancelled":
      return "cancel";
    case "queued":
      return "schedule";
    default:
      return "help";
  }
}

/** Map a QueueItemStatus to its tailwind text color class. */
function statusColor(status: QueueItemStatus): string {
  switch (status) {
    case "completed":
      return "text-primary";
    case "error":
      return "text-error";
    case "converting":
      return "text-tertiary";
    case "cancelled":
      return "text-on-surface-variant";
    case "queued":
      return "text-on-surface-variant";
    default:
      return "text-on-surface-variant";
  }
}

export function HistoryList() {
  const entries = useHistoryStore((s) => s.entries);
  const clearHistory = useHistoryStore((s) => s.clearHistory);
  const removeEntry = useHistoryStore((s) => s.removeEntry);

  // Sort by timestamp descending (newest first)
  const sortedEntries = useMemo(
    () => [...entries].sort((a, b) => b.timestamp - a.timestamp),
    [entries]
  );

  if (sortedEntries.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center min-h-[400px] text-on-surface-variant">
        <span className="material-symbols-outlined text-[64px] mb-md opacity-50">
          history
        </span>
        <p className="font-body-md text-body-md">No conversion history yet.</p>
        <p className="font-body-sm text-body-sm mt-xs">
          Converted files will appear here.
        </p>
      </div>
    );
  }

  return (
    <div className="bg-surface-container-lowest rounded-xl border border-outline-variant overflow-hidden shadow-sm">
      {/* Header bar with Clear History button */}
      <div className="flex items-center justify-between px-md py-sm bg-surface-container-low border-b border-outline-variant">
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Conversion History ({sortedEntries.length})
        </span>
        <button
          className="flex items-center gap-xs px-sm py-xs rounded-lg text-error hover:bg-error-container active:scale-95 transition-all font-body-sm text-body-sm"
          onClick={clearHistory}
        >
          <span className="material-symbols-outlined text-[18px]">
            delete_sweep
          </span>
          Clear History
        </button>
      </div>

      {/* Table header */}
      <div className="grid grid-cols-[24px_1fr_80px_80px_70px_160px_40px] gap-sm px-md py-xs bg-surface-container-lowest border-b border-outline-variant">
        <span></span>
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Input → Output
        </span>
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Format
        </span>
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Size
        </span>
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Duration
        </span>
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          Date
        </span>
        <span></span>
      </div>

      {/* Table rows */}
      <div className="divide-y divide-outline-variant">
        {sortedEntries.map((entry) => (
          <div
            key={entry.id}
            className="grid grid-cols-[24px_1fr_80px_80px_70px_160px_40px] gap-sm items-center px-md py-sm hover:bg-surface-container-low transition-colors"
          >
            {/* Status icon */}
            <span className={`material-symbols-outlined text-[20px] ${statusColor(entry.status)}`}>
              {statusIcon(entry.status)}
            </span>

            {/* Input → Output */}
            <div className="min-w-0">
              <div className="font-code-md text-code-md truncate text-on-surface">
                {entry.inputName}
              </div>
              <div className="font-code-sm text-code-sm truncate text-on-surface-variant">
                → {entry.outputName}
              </div>
            </div>

            {/* Format */}
            <span className="font-body-sm text-body-sm text-on-surface-variant">
              {entry.targetFormat}
            </span>

            {/* Size */}
            <span className="font-body-sm text-body-sm text-on-surface-variant">
              {formatFileSize(entry.sizeBytes)}
            </span>

            {/* Duration */}
            <span className="font-body-sm text-body-sm text-on-surface-variant">
              {formatDuration(entry.durationMs)}
            </span>

            {/* Date */}
            <span className="font-body-sm text-body-sm text-on-surface-variant">
              {new Date(entry.timestamp).toLocaleString()}
            </span>

            {/* Remove button */}
            <button
              className="text-on-surface-variant hover:text-error transition-colors"
              title="Remove from history"
              onClick={() => removeEntry(entry.id)}
            >
              <span className="material-symbols-outlined text-[18px]">
                close
              </span>
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
