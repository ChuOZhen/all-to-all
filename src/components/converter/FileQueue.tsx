/**
 * FileQueue — Card containing the list of queued files.
 * UI.html: section.bg-surface-container-lowest, rounded-xl, border, shadow-sm.
 *
 * Header: "FILE QUEUE" label + file count badge.
 * Body: divide-y list of FileRow components.
 */

import { useFileQueueStore } from "../../stores/fileQueueStore";
import { FileRow } from "./FileRow";

export function FileQueue() {
  const items = useFileQueueStore((s) => s.items);

  if (items.length === 0) {
    return null;
  }

  return (
    <section className="bg-surface-container-lowest rounded-xl border border-outline-variant overflow-hidden shadow-sm">
      <div className="px-md py-sm bg-surface-container-low border-b border-outline-variant flex justify-between items-center">
        <span className="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider">
          File Queue
        </span>
        <span className="font-label-caps text-label-caps bg-secondary-container text-on-secondary-container px-xs rounded-full">
          {items.length} {items.length === 1 ? "File" : "Files"}
        </span>
      </div>
      <div className="divide-y divide-outline-variant">
        {items.map((item) => (
          <FileRow key={item.id} item={item} />
        ))}
      </div>
    </section>
  );
}
