/**
 * useDropZone — Drag & drop hook for the DropZone component.
 * Handles HTML5 drag-and-drop events with proper enter/leave counting
 * to prevent flicker when dragging over child elements.
 *
 * Interaction matches UI.html:
 * - dragover → highlight (bg-primary/10 + scale)
 * - dragleave → remove highlight
 * - drop → collect files and call onFilesDropped
 *
 * In Tauri desktop mode, native drag-drop events are used so that absolute
 * file paths are available for backend conversion.
 */

import { useState, useCallback, useRef, useEffect } from "react";
import type { FileInput } from "../types";
import { isTauri, getFileInfo } from "../lib/tauri";

interface UseDropZoneReturn {
  isDragging: boolean;
  onDragEnter: (e: React.DragEvent) => void;
  onDragOver: (e: React.DragEvent) => void;
  onDragLeave: (e: React.DragEvent) => void;
  onDrop: (e: React.DragEvent) => void;
}

export function useDropZone(onFilesDropped: (files: FileInput[]) => void): UseDropZoneReturn {
  const [isDragging, setIsDragging] = useState(false);
  const dragCounter = useRef(0);

  // In Tauri desktop builds, use the native drag-and-drop event to obtain
  // absolute file paths. This is necessary because the browser's HTML5
  // DragEvent does not expose real file system paths.
  useEffect(() => {
    if (!isTauri()) {
      return;
    }

    let unlisten: (() => void) | null = null;

    const setup = async () => {
      try {
        const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
        const appWindow = getCurrentWebviewWindow();
        unlisten = await appWindow.onDragDropEvent(async (event) => {
          if (event.payload.type === "drop") {
            const paths = (event.payload as { type: string; paths: string[] }).paths;
            if (paths.length === 0) return;

            const files = await Promise.all(
              paths.map(async (path) => {
                try {
                  const info = await getFileInfo(path);
                  return { name: info.name, size: info.size, path: info.path } as FileInput;
                } catch {
                  // Fallback: if metadata fails, still allow the file with a best-effort name
                  const parts = path.split(/[\\/]/);
                  return {
                    name: parts[parts.length - 1] || path,
                    size: 0,
                    path,
                  } as FileInput;
                }
              })
            );
            onFilesDropped(files);
          }
        });
      } catch (err) {
        console.error("Failed to register Tauri drag-drop listener:", err);
      }
    };

    void setup();

    return () => {
      unlisten?.();
    };
  }, [onFilesDropped]);

  const onDragEnter = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    dragCounter.current++;
    if (e.dataTransfer.items && e.dataTransfer.items.length > 0) {
      setIsDragging(true);
    }
  }, []);

  const onDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
  }, []);

  const onDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    dragCounter.current--;
    if (dragCounter.current <= 0) {
      dragCounter.current = 0;
      setIsDragging(false);
    }
  }, []);

  const onDrop = useCallback(
    (e: React.DragEvent) => {
      e.preventDefault();
      e.stopPropagation();
      dragCounter.current = 0;
      setIsDragging(false);

      // In Tauri desktop mode, native drag-drop is used instead of the
      // browser's dataTransfer.files. Ignore the HTML5 drop here to avoid
      // adding duplicate entries without valid paths.
      if (isTauri()) {
        return;
      }

      if (e.dataTransfer.files && e.dataTransfer.files.length > 0) {
        const files: FileInput[] = Array.from(e.dataTransfer.files).map((f) => ({
          name: f.name,
          size: f.size,
          path: (f as File & { path?: string }).path,
        }));
        onFilesDropped(files);
      }
    },
    [onFilesDropped]
  );

  return { isDragging, onDragEnter, onDragOver, onDragLeave, onDrop };
}
