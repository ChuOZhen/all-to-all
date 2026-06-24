/**
 * Badge — Status badge for FileRow.
 * CLAUDE.md §6 — Badge states: Ready (neutral), Converting % (primary), Completed (green), Error (red).
 *
 * Uses inline style for dynamic percentage text; everything else is Tailwind utility classes.
 */

import type { QueueItemStatus } from "../../types";

interface BadgeProps {
  status: QueueItemStatus;
  progress?: number;
}

const badgeStyles: Record<QueueItemStatus, string> = {
  queued:
    "bg-surface-container-high text-on-surface-variant",
  converting:
    "bg-primary-container text-on-primary",
  completed:
    "bg-green-100 text-green-700",
  error:
    "bg-error-container text-on-error-container",
  cancelled:
    "bg-surface-container-high text-on-surface-variant",
};

function badgeLabel(status: QueueItemStatus, progress?: number): string {
  switch (status) {
    case "queued": return "Ready";
    case "converting": return `Converting ${progress ?? 0}%`;
    case "completed": return "Completed";
    case "error": return "Error";
    case "cancelled": return "Cancelled";
  }
}

export function Badge({ status, progress }: BadgeProps) {
  return (
    <span
      className={`inline-flex items-center px-xs py-1 rounded-full text-[10px] font-bold uppercase tracking-tighter ${badgeStyles[status]}`}
    >
      {badgeLabel(status, progress)}
    </span>
  );
}
