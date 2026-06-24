/**
 * SideNav — Fixed left sidebar (desktop only, hidden on mobile).
 * UI.html: aside.w-64, bg-surface-container-low, border-r, hidden md:flex.
 *
 * Navigation items: Converter (transform), History (history), Settings (settings).
 * Bottom: Upgrade to Pro button, Support, Account links.
 */

import type { ViewName } from "../../types";

interface SideNavProps {
  currentView: ViewName;
  onNavigate: (view: ViewName) => void;
}

interface NavItemProps {
  icon: string;
  label: string;
  active: boolean;
  onClick: () => void;
}

function NavItem({ icon, label, active, onClick }: NavItemProps) {
  const activeClasses = active
    ? "bg-secondary-container text-on-secondary-container font-bold"
    : "text-secondary hover:bg-surface-container-high";

  return (
    <button
      onClick={onClick}
      className={`${activeClasses} rounded-lg flex items-center gap-md px-md py-sm scale-95 active:scale-90 transition-transform cursor-pointer w-full text-left`}
    >
      <span className="material-symbols-outlined">{icon}</span>
      <span className="font-label-caps text-label-caps">{label}</span>
    </button>
  );
}

export function SideNav({ currentView, onNavigate }: SideNavProps) {
  return (
    <aside className="fixed left-0 top-0 h-screen w-64 bg-surface-container-low dark:bg-surface-container-lowest border-r border-outline-variant dark:border-outline p-md flex flex-col hidden md:flex z-[60]">
      <div className="mb-xl px-xs">
        <h1 className="font-headline-md text-headline-md font-black text-on-surface">FileShift</h1>
        <p className="font-label-caps text-label-caps text-on-surface-variant opacity-70">Utility-Chic Engine</p>
      </div>
      <nav className="flex-1 space-y-base">
        <NavItem
          icon="transform"
          label="Converter"
          active={currentView === "converter"}
          onClick={() => onNavigate("converter")}
        />
        <NavItem
          icon="history"
          label="History"
          active={currentView === "history"}
          onClick={() => onNavigate("history")}
        />
        <NavItem
          icon="settings"
          label="Settings"
          active={currentView === "settings"}
          onClick={() => onNavigate("settings")}
        />
      </nav>
      <div className="mt-auto space-y-md">
        <button className="w-full bg-primary text-on-primary py-sm px-md rounded-lg font-bold shadow-md hover:brightness-110 active:scale-95 transition-all">
          Upgrade to Pro
        </button>
        <div className="space-y-base pt-md border-t border-outline-variant">
          <button className="text-secondary hover:bg-surface-container-high rounded-lg flex items-center gap-md px-md py-sm scale-95 transition-all w-full text-left">
            <span className="material-symbols-outlined">contact_support</span>
            <span className="font-label-caps text-label-caps">Support</span>
          </button>
          <button className="text-secondary hover:bg-surface-container-high rounded-lg flex items-center gap-md px-md py-sm scale-95 transition-all w-full text-left">
            <span className="material-symbols-outlined">person</span>
            <span className="font-label-caps text-label-caps">Account</span>
          </button>
        </div>
      </div>
    </aside>
  );
}
