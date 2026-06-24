/**
 * TopBar — Fixed top header bar.
 * UI.html: header.bg-surface, h-16, md:pl-[280px], border-b, fixed top-0 z-50.
 */

import type { ViewName } from "../../types";

interface TopBarProps {
  currentView: ViewName;
}

const viewTitles: Record<ViewName, string> = {
  converter: "Converter",
  history: "History",
  settings: "Settings",
};

export function TopBar({ currentView }: TopBarProps) {
  return (
    <header className="bg-surface dark:bg-surface-dim border-b border-outline-variant dark:border-outline shadow-sm h-16 w-full flex justify-between items-center px-lg fixed top-0 left-0 z-50 md:pl-[280px]">
      <div className="flex items-center gap-md">
        <span className="font-headline-md text-headline-md font-bold text-primary dark:text-primary-fixed">
          {viewTitles[currentView]}
        </span>
      </div>
      <div className="flex items-center gap-md">
        <div className="flex items-center gap-xs">
          <button className="p-xs text-on-surface-variant hover:bg-surface-container-high transition-colors cursor-pointer active:opacity-80 rounded-full">
            <span className="material-symbols-outlined">notifications</span>
          </button>
          <button className="p-xs text-on-surface-variant hover:bg-surface-container-high transition-colors cursor-pointer active:opacity-80 rounded-full">
            <span className="material-symbols-outlined">help</span>
          </button>
        </div>
        <div className="h-8 w-8 rounded-full bg-primary-container flex items-center justify-center overflow-hidden border border-outline-variant">
          <span className="material-symbols-outlined text-on-primary text-[20px]">person</span>
        </div>
      </div>
    </header>
  );
}
