/**
 * BottomNav — Mobile-only bottom navigation bar.
 * UI.html: div.md:hidden, fixed bottom-0, bg-surface-container-highest.
 *
 * Three items: Converter, History, Settings.
 */

import type { ViewName } from "../../types";

interface BottomNavProps {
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
  const colorClass = active
    ? "text-primary"
    : "text-on-surface-variant";
  const weightClass = active ? "font-bold" : "";

  return (
    <button
      onClick={onClick}
      className={`flex flex-col items-center ${colorClass} cursor-pointer`}
    >
      <span className="material-symbols-outlined">{icon}</span>
      <span className={`text-[10px] ${weightClass}`}>{label}</span>
    </button>
  );
}

export function BottomNav({ currentView, onNavigate }: BottomNavProps) {
  return (
    <div className="md:hidden fixed bottom-0 w-full bg-surface-container-highest flex justify-around items-center py-sm border-t border-outline-variant z-50">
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
    </div>
  );
}
