/**
 * DropZone — Drag & drop file input area + click-to-browse via Tauri dialog.
 * UI.html: section#drop-zone, border-2 border-dashed, min-h-[240px], 48px cloud_upload icon.
 *
 * Interactions:
 * - Click → opens Tauri file picker dialog (returns real paths)
 * - Drag over → adds bg-primary/10 + scale-[1.01] to inner container
 * - Drag leave → removes highlight
 * - Drop → uses Tauri native drag-drop to obtain real file paths
 *
 * BUG-05: In browser dev mode, uses native <input type="file"> as fallback.
 * BUG-09: No hardcoded "PNG" default — format auto-inferred by store.
 */

import { useFileQueueStore } from "../../stores/fileQueueStore";
import { useDropZone } from "../../hooks/useDropZone";
import { isTauri, getFileInfo } from "../../lib/tauri";

export function DropZone() {
  const addFiles = useFileQueueStore((s) => s.addFiles);

  const { isDragging, onDragEnter, onDragOver, onDragLeave, onDrop } =
    useDropZone((files) => {
      addFiles(files); // BUG-09: No hardcoded "PNG" — format auto-inferred by store
    });

  const handleClick = async () => {
    // BUG-05: Browser dev mode — use native file input as fallback
    if (!isTauri()) {
      const input = document.createElement("input");
      input.type = "file";
      input.multiple = true;
      input.onchange = () => {
        if (!input.files) return;
        const files = Array.from(input.files).map((f) => ({
          name: f.name,
          size: f.size,
          path: (f as File & { path?: string }).path ?? f.name,
        }));
        addFiles(files); // BUG-09: No hardcoded "PNG"
      };
      input.click();
      return;
    }

    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        multiple: true,
        directory: false,
      });
      if (!selected || selected.length === 0) return;

      const files = await Promise.all(
        selected.map(async (path) => {
          try {
            const info = await getFileInfo(path);
            return { name: info.name, size: info.size, path: info.path };
          } catch {
            const parts = path.split(/[\\/]/);
            return { name: parts[parts.length - 1] || path, size: 0, path };
          }
        })
      );
      addFiles(files); // BUG-09: No hardcoded "PNG"
    } catch (err) {
      console.error("Failed to open file dialog:", err);
    }
  };

  const dragHighlight = isDragging
    ? "bg-primary/10 scale-[1.01]"
    : "hover:bg-primary/5";

  return (
    <section
      className="relative group cursor-pointer"
      id="drop-zone"
      onClick={handleClick}
      onDragEnter={onDragEnter}
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      <div
        className={`w-full border-2 border-dashed border-primary bg-surface-container-low rounded-xl p-xl text-center ${dragHighlight} transition-all flex flex-col items-center justify-center min-h-[240px]`}
      >
        <div className="bg-primary/10 p-lg rounded-full mb-md group-hover:scale-110 transition-transform">
          <span className="material-symbols-outlined text-primary text-[48px]">
            cloud_upload
          </span>
        </div>
        <h2 className="font-headline-md text-headline-md text-on-surface">
          Drag &amp; drop files here or{" "}
          <span className="text-primary font-bold">Click to browse</span>
        </h2>
        <p className="text-on-surface-variant font-body-sm mt-xs">
          Support for PDF, DOCX, JPG, PNG, and more. Max file size: 500MB.
        </p>
      </div>
    </section>
  );
}
