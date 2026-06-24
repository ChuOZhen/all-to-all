/**
 * GlobalControls — Sticky footer bar with global target format and bulk actions.
 * UI.html: footer.bg-surface-container-high, h-20, border-t, flex items-center.
 *
 * Left: Global Target label + select
 * Middle: Clear All button
 * Right: Convert All (N Files) button
 */

import { useFileQueueStore } from "../../stores/fileQueueStore";
import { useConversion } from "../../hooks/useConversion";
import { GLOBAL_TARGET_FORMATS } from "../../lib/formats";
import { Select } from "../ui/Select";

export function GlobalControls() {
  const { items, setGlobalTargetFormat, resetQueue } = useFileQueueStore();
  const { convertAll } = useConversion();

  const queuedCount = items.filter((i) => i.status === "queued").length;
  const totalCount = items.length;

  const handleGlobalTargetChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    setGlobalTargetFormat(e.target.value);
  };

  return (
    <footer className="bg-surface-container-high border-t border-outline-variant h-20 w-full flex items-center px-xl gap-lg z-40">
      <div className="flex items-center gap-md">
        <span className="font-label-caps text-label-caps text-on-surface-variant whitespace-nowrap">
          Global Target:
        </span>
        <Select
          variant="lg"
          value={items[0]?.targetFormat ?? "PNG"}
          onChange={handleGlobalTargetChange}
        >
          {GLOBAL_TARGET_FORMATS.map((fmt) => (
            <option key={fmt} value={fmt}>
              {fmt}
            </option>
          ))}
        </Select>
      </div>

      <div className="h-8 w-[1px] bg-outline-variant" />

      <div className="flex-1 flex items-center gap-md">
        <button
          className="font-label-caps text-label-caps text-on-surface-variant hover:text-primary transition-colors flex items-center gap-xs cursor-pointer"
          onClick={resetQueue}
          disabled={totalCount === 0}
        >
          <span className="material-symbols-outlined">layers_clear</span>
          Clear All
        </button>
      </div>

      <button
        className="bg-primary hover:bg-primary-container text-on-primary px-xl py-md rounded-lg font-bold flex items-center gap-md transition-all active:scale-95 shadow-lg disabled:opacity-50 disabled:cursor-not-allowed"
        onClick={convertAll}
        disabled={queuedCount === 0}
      >
        <span className="material-symbols-outlined">sync</span>
        <span>Convert All ({queuedCount} Files)</span>
      </button>
    </footer>
  );
}
