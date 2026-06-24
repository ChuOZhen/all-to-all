/**
 * useConversion — Hook for triggering file conversions.
 *
 * This hook provides the interface that the UI will call; the implementation
 * will be filled in as Rust converter modules are built.
 */

import { useCallback } from "react";
import { useFileQueueStore } from "../stores/fileQueueStore";
import { useHistoryStore } from "../stores/historyStore";
import { useSettingsStore } from "../stores/settingsStore";
import { convertFile, createArchive, convertImagesToPdf, onConversionProgress, isTauri } from "../lib/tauri";
import { generateId } from "../lib/utils";
import { ARCHIVE_TARGET_FORMATS, getFormatCategory } from "../lib/formats";
import type { QueueItem } from "../types";

// ── Path helper utilities ───────────────────────────────────────────────

/** Join a directory path with a filename using the correct separator for the platform. */
function joinPath(dir: string, filename: string): string {
  const sep = dir.includes("\\") ? "\\" : "/";
  const normalized = dir.replace(/[/\\]+$/, "");
  return `${normalized}${sep}${filename}`;
}

/** Get the directory portion of a file path, handling both / and \ separators. */
function getInputDir(inputPath: string): string {
  return inputPath.replace(/[/\\][^/\\]+$/, "");
}

/**
 * Build an output file path from an input path and target format.
 * Handles multi-extension filenames (e.g. archive.tar.gz -> archive.mp3)
 * and cross-platform path separators.
 */
function buildOutputPath(inputPath: string, targetFormat: string): string {
  const sep = inputPath.includes("\\") ? "\\" : "/";
  const parts = inputPath.split(/[/\\]/);
  const filename = parts[parts.length - 1] ?? "";
  // Only remove the last extension (preserving archive.tar -> archive.mp3 semantics)
  const stem = filename.includes(".") ? filename.substring(0, filename.lastIndexOf(".")) : filename;
  const dir = parts.slice(0, -1).join(sep);
  return dir ? `${dir}${sep}${stem}.${targetFormat.toLowerCase()}` : `${stem}.${targetFormat.toLowerCase()}`;
}

// ── Hook ────────────────────────────────────────────────────────────────

export function useConversion() {
  const { items, updateStatus, updateProgress } = useFileQueueStore();
  const { addEntry } = useHistoryStore();
  const { settings } = useSettingsStore();

  const convertSingle = useCallback(
    async (item: QueueItem) => {
      // Archive formats are handled by convertAll, not per-file
      if (ARCHIVE_TARGET_FORMATS.includes(item.targetFormat as typeof ARCHIVE_TARGET_FORMATS[number])) {
        return;
      }

      // Images → PDF is handled by convertAll (batch), not per-file
      if (item.targetFormat === "PDF" && getFormatCategory(item.name) === "image") {
        return;
      }

      // Phase 1: In browser dev mode, simulate conversion
      if (!isTauri()) {
        updateStatus(item.id, "converting", { progress: 0 });
        // Simulate progress
        for (let p = 0; p <= 100; p += 20) {
          updateProgress(item.id, p);
          await new Promise((r) => setTimeout(r, 200));
        }
        const outputPath = buildOutputPath(item.inputPath, item.targetFormat);
        const outputName = outputPath.split(/[/\\]/).pop() ?? outputPath;
        updateStatus(item.id, "completed", { progress: 100, outputPath });
        addEntry({
          id: generateId(),
          inputName: item.name,
          outputName,
          targetFormat: item.targetFormat,
          sizeBytes: item.size,
          durationMs: 1000,
          timestamp: Date.now(),
          status: "completed",
        });
        return;
      }

      // Phase 2+: Real Tauri conversion
      const unlisten = await onConversionProgress((event) => {
        if (event.jobId === item.id) {
          updateProgress(item.id, event.percent);
        }
      });

      try {
        updateStatus(item.id, "converting", { progress: 0 });

        const outputPath = buildOutputPath(item.inputPath, item.targetFormat);

        const result = await convertFile(item.inputPath, outputPath, {
          targetFormat: item.targetFormat,
          quality: settings.defaultQuality,
          jobId: item.id,
        });

        updateStatus(item.id, "completed", {
          progress: 100,
          outputPath: result.outputPath,
        });

        addEntry({
          id: generateId(),
          inputName: item.name,
          outputName: result.outputPath.split(/[/\\]/).pop() ?? result.outputPath,
          targetFormat: item.targetFormat,
          sizeBytes: item.size,
          durationMs: result.durationMs,
          timestamp: Date.now(),
          status: "completed",
        });
      } catch (err) {
        updateStatus(item.id, "error", {
          error: err instanceof Error ? err.message : "Conversion failed",
        });
      } finally {
        unlisten(); // BUG-06: Always unlisten regardless of success/failure
      }
    },
    [updateStatus, updateProgress, addEntry, settings.defaultQuality]
  );

  const convertAll = useCallback(async () => {
    const queued = items.filter((i) => i.status === "queued");
    if (queued.length === 0) return;

    const globalTarget = queued[0]?.targetFormat ?? "PNG";

    // Archive path: collect all queued files and create a single archive
    if (ARCHIVE_TARGET_FORMATS.includes(globalTarget as typeof ARCHIVE_TARGET_FORMATS[number])) {
      const inputPaths = queued.map((i) => i.inputPath);
      const ext = globalTarget.toLowerCase();
      const outputName = `archive.${ext}`;
      const outputDir = settings.outputDir ?? "";
      const outputPath = outputDir
        ? joinPath(outputDir, outputName)
        : joinPath(getInputDir(queued[0].inputPath), outputName);

      // Browser dev mode: simulate
      if (!isTauri()) {
        for (const item of queued) {
          updateStatus(item.id, "converting", { progress: 0 });
        }
        for (let p = 0; p <= 100; p += 25) {
          for (const item of queued) {
            updateProgress(item.id, p);
          }
          await new Promise((r) => setTimeout(r, 200));
        }
        for (const item of queued) {
          updateStatus(item.id, "completed", { progress: 100, outputPath });
          addEntry({
            id: generateId(),
            inputName: item.name,
            outputName,
            targetFormat: globalTarget,
            sizeBytes: item.size,
            durationMs: 1000,
            timestamp: Date.now(),
            status: "completed",
          });
        }
        return;
      }

      // Real Tauri archive
      const firstId = queued[0].id;
      for (const item of queued) {
        updateStatus(item.id, "converting", { progress: 0 });
      }

      const unlistenArchive = await onConversionProgress((event) => {
        if (event.jobId === firstId) {
          for (const item of queued) {
            updateProgress(item.id, event.percent);
          }
        }
      });

      try {
        const result = await createArchive(inputPaths, outputPath, {
          targetFormat: globalTarget,
          quality: settings.defaultQuality,
          jobId: firstId,
        });

        for (const item of queued) {
          updateStatus(item.id, "completed", {
            progress: 100,
            outputPath: result.outputPath,
          });
          addEntry({
            id: generateId(),
            inputName: item.name,
            outputName,
            targetFormat: globalTarget,
            sizeBytes: item.size,
            durationMs: result.durationMs,
            timestamp: Date.now(),
            status: "completed",
          });
        }
      } catch (err) {
        const errMsg = err instanceof Error ? err.message : "Archive creation failed";
        for (const item of queued) {
          updateStatus(item.id, "error", { error: errMsg });
        }
      } finally {
        unlistenArchive(); // BUG-06: Always unlisten
      }
      return;
    }

    // Images → PDF path: if target is PDF and all queued items are images
    if (globalTarget === "PDF" && queued.every((i) => getFormatCategory(i.name) === "image")) {
      const inputPaths = queued.map((i) => i.inputPath);
      const outputName = "combined.pdf";
      const outputDir = settings.outputDir ?? "";
      const outputPath = outputDir
        ? joinPath(outputDir, outputName)
        : joinPath(getInputDir(queued[0].inputPath), outputName);

      // Browser dev mode: simulate
      if (!isTauri()) {
        for (const item of queued) {
          updateStatus(item.id, "converting", { progress: 0 });
        }
        for (let p = 0; p <= 100; p += 25) {
          for (const item of queued) {
            updateProgress(item.id, p);
          }
          await new Promise((r) => setTimeout(r, 200));
        }
        for (const item of queued) {
          updateStatus(item.id, "completed", { progress: 100, outputPath });
          addEntry({
            id: generateId(),
            inputName: item.name,
            outputName,
            targetFormat: "PDF",
            sizeBytes: item.size,
            durationMs: 1000,
            timestamp: Date.now(),
            status: "completed",
          });
        }
        return;
      }

      // Real Tauri images-to-PDF
      const firstId = queued[0].id;
      for (const item of queued) {
        updateStatus(item.id, "converting", { progress: 0 });
      }

      const unlistenPdf = await onConversionProgress((event) => {
        if (event.jobId === firstId) {
          for (const item of queued) {
            updateProgress(item.id, event.percent);
          }
        }
      });

      try {
        const result = await convertImagesToPdf(inputPaths, outputPath, {
          targetFormat: "PDF",
          quality: settings.defaultQuality,
          jobId: firstId,
        });

        for (const item of queued) {
          updateStatus(item.id, "completed", {
            progress: 100,
            outputPath: result.outputPath,
          });
          addEntry({
            id: generateId(),
            inputName: item.name,
            outputName,
            targetFormat: "PDF",
            sizeBytes: item.size,
            durationMs: result.durationMs,
            timestamp: Date.now(),
            status: "completed",
          });
        }
      } catch (err) {
        const errMsg = err instanceof Error ? err.message : "Images to PDF conversion failed";
        for (const item of queued) {
          updateStatus(item.id, "error", { error: errMsg });
        }
      } finally {
        unlistenPdf(); // BUG-06: Always unlisten
      }
      return;
    }

    // Non-archive path: per-file conversion in batches
    const maxConcurrent = settings.maxConcurrent;
    for (let i = 0; i < queued.length; i += maxConcurrent) {
      const batch = queued.slice(i, i + maxConcurrent);
      await Promise.allSettled(batch.map(convertSingle));
    }
  }, [items, convertSingle, settings.maxConcurrent, settings.outputDir, settings.defaultQuality, addEntry, updateStatus, updateProgress]);

  const cancelConversion = useCallback(
    (id: string) => {
      // Phase 2+: send SIGTERM to sidecar process
      updateStatus(id, "cancelled");
    },
    [updateStatus]
  );

  return { convertSingle, convertAll, cancelConversion };
}
