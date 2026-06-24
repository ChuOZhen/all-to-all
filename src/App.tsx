/**
 * App — Root application component.
 * CLAUDE.md §2 — renders TopBar, SideNav, BottomNav, main content area, GlobalControls.
 *
 * View switching: converter / history / settings.
 * Main content area: md:pl-64 pt-16 h-screen, scrollable, max-w-[1000px].
 *
 * Matches UI.html layout structure exactly.
 */

import { useState, useEffect } from "react";
import type { ViewName } from "./types";
import { TopBar } from "./components/layout/TopBar";
import { SideNav } from "./components/layout/SideNav";
import { BottomNav } from "./components/layout/BottomNav";
import { DropZone } from "./components/converter/DropZone";
import { FileQueue } from "./components/converter/FileQueue";
import { GlobalControls } from "./components/converter/GlobalControls";
import { HistoryList } from "./components/history/HistoryList";
import { SettingsPanel } from "./components/settings/SettingsPanel";
import { useSettingsStore } from "./stores/settingsStore";
import { useHistoryStore } from "./stores/historyStore";

export default function App() {
  const [currentView, setCurrentView] = useState<ViewName>("converter");
  const theme = useSettingsStore((s) => s.settings.theme);
  const loadSettings = useSettingsStore((s) => s.loadSettings);
  const loadHistory = useHistoryStore((s) => s.loadHistory);

  // Load persisted settings and history on mount
  useEffect(() => {
    void loadSettings().then(() => {
      void loadHistory();
    });
  }, [loadSettings, loadHistory]);

  // Apply theme to document
  useEffect(() => {
    const root = document.documentElement;

    const applyTheme = (isDark: boolean) => {
      if (isDark) {
        root.classList.add("dark");
      } else {
        root.classList.remove("dark");
      }
    };

    if (theme === "dark") {
      applyTheme(true);
    } else if (theme === "light") {
      applyTheme(false);
    } else {
      // System: listen to prefers-color-scheme
      const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
      applyTheme(mediaQuery.matches);

      const handler = (e: MediaQueryListEvent) => applyTheme(e.matches);
      mediaQuery.addEventListener("change", handler);
      return () => mediaQuery.removeEventListener("change", handler);
    }
  }, [theme]);

  return (
    <div className="bg-surface text-on-surface font-body-md overflow-hidden">
      <TopBar currentView={currentView} />
      <SideNav currentView={currentView} onNavigate={setCurrentView} />

      <main className="md:pl-64 pt-16 h-screen flex flex-col bg-background">
        <div className="flex-1 p-lg overflow-y-auto custom-scrollbar">
          <div className="max-w-[1000px] mx-auto space-y-xl">
            {currentView === "converter" && (
              <>
                <DropZone />
                <FileQueue />
              </>
            )}
            {currentView === "history" && <HistoryList />}
            {currentView === "settings" && <SettingsPanel />}
          </div>
        </div>

        {currentView === "converter" && <GlobalControls />}
      </main>

      <BottomNav currentView={currentView} onNavigate={setCurrentView} />
    </div>
  );
}
