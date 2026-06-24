/**
 * FileRow — Single file in the queue.
 * UI.html: file-row, flex items-center px-md py-md gap-md.
 *
 * Displays:
 * - File type icon (Material Symbol, text-primary or text-tertiary for completed)
 * - File name (monospace, truncated)
 * - File size (body-sm, on-surface-variant)
 * - Progress bar (only when converting)
 * - Status badge (Ready / Converting N% / Completed / Error)
 * - Target format selector (disabled when converting)
 * - Download button (when completed)
 * - Delete/Cancel button
 *
 * Delete animation: opacity fade + translateX before removal.
 */

import { useState } from "react";
import type { QueueItem } from "../../types";
import { useFileQueueStore } from "../../stores/fileQueueStore";
import { formatFileSize, getFileIcon } from "../../lib/utils";
import { getTargetFormatsForFile } from "../../lib/formats";
import { isTauri, openOutput, downloadBlob } from "../../lib/tauri";
import { Badge } from "../ui/Badge";
import { ProgressBar } from "../ui/ProgressBar";
import { Select } from "../ui/Select";

interface FileRowProps {
  item: QueueItem;
}

export function FileRow({ item }: FileRowProps) {
  const { removeFile, setTargetFormat } = useFileQueueStore();
  const [removing, setRemoving] = useState(false);

  const handleRemove = () => {
    setRemoving(true);
    // Match UI.html: 300ms fade-out animation before removal
    setTimeout(() => removeFile(item.id), 300);
  };

  const handleDownload = async () => {
    if (isTauri() && item.outputPath) {
      try {
        await openOutput(item.outputPath);
      } catch (err) {
        const message = err instanceof Error ? err.message : "Unknown error";
        console.error("Failed to open output file:", err);
        window.alert(`Could not open output file.\n${message}`);
      }
    } else {
      // Browser dev: provide a simulated download since there is no real output file.
      const filename = item.outputPath
        ? item.outputPath.split(/[\\/]/).pop() ?? "output"
        : `output.${item.targetFormat.toLowerCase()}`;
      const blob = new Blob(["Simulated output file for browser dev mode."], {
        type: "text/plain",
      });
      downloadBlob(blob, filename);
    }
  };

  const iconColor = item.status === "completed" ? "text-tertiary" : "text-primary";
  const rowBg = item.status === "converting" ? "bg-primary/5" : "";

  return (
    <div
      className={`file-row flex items-center px-md py-md transition-all gap-md ${rowBg} ${
        removing ? "opacity-0 translate-x-5" : "opacity-100"
      }`}
      style={
        removing
          ? { transform: "translateX(20px)", transition: "all 0.3s ease" }
          : undefined
      }
    >
      <span className={`material-symbols-outlined ${iconColor}`}>
        {getFileIcon(item.name)}
      </span>

      <div className="flex-1 min-w-0">
        <div className="font-code-md text-code-md truncate">{item.name}</div>
        <div className="font-body-sm text-body-sm text-on-surface-variant">
          {formatFileSize(item.size)}
        </div>
        {item.status === "converting" && (
          <div className="mt-xs">
            <ProgressBar percent={item.progress} />
          </div>
        )}
        {item.status === "error" && item.error && (
          <div className="font-body-sm text-body-sm text-error mt-xs">
            {item.error}
          </div>
        )}
      </div>

      <div className="w-32">
        <Badge status={item.status} progress={item.progress} />
      </div>

      {item.status === "completed" ? (
        <div className="flex items-center gap-xs">
          <button
            className="flex items-center gap-xs bg-primary text-on-primary px-sm py-1 rounded font-label-caps text-label-caps hover:brightness-110 active:scale-95 transition-all"
            onClick={handleDownload}
          >
            <span className="material-symbols-outlined !text-[14px]">download</span>
            Download
          </button>
        </div>
      ) : (
        <div className="flex items-center gap-xs">
          <span className="text-on-surface-variant text-[12px] font-medium">To:</span>
          <Select
            value={item.targetFormat}
            onChange={(e) => setTargetFormat(item.id, e.target.value)}
            disabled={item.status === "converting"}
            className={
              item.status === "converting"
                ? "opacity-50 cursor-not-allowed"
                : ""
            }
          >
            {getTargetFormatsForFile(item.name).map((fmt) => (
              <option key={fmt} value={fmt}>
                {fmt}
              </option>
            ))}
          </Select>
        </div>
      )}

      <button
        className="p-xs hover:text-error transition-colors"
        onClick={handleRemove}
      >
        <span className="material-symbols-outlined">
          {item.status === "converting" ? "close" : "delete"}
        </span>
      </button>
    </div>
  );
}
