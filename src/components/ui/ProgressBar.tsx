/**
 * ProgressBar — Thin progress bar for converting files.
 * CLAUDE.md §6 / UI.html — track: bg-outline-variant h-1, fill: bg-primary.
 */

interface ProgressBarProps {
  percent: number; // 0–100
  className?: string;
}

export function ProgressBar({ percent, className = "" }: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, percent));
  return (
    <div
      className={`w-full bg-outline-variant h-1 rounded-full overflow-hidden ${className}`}
    >
      <div
        className="bg-primary h-full transition-all duration-500"
        style={{ width: `${clamped}%` }}
      />
    </div>
  );
}
