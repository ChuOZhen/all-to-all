/**
 * Settings Store — CLAUDE.md §9
 * Persisted via Tauri store plugin in production; in-memory for browser dev mode.
 */

import { create } from "zustand";
import type { AppSettings, ThemeMode } from "../types";
import { loadSettings, saveSettings } from "../lib/persist";

const DEFAULT_SETTINGS: AppSettings = {
  outputDir: null,
  maxConcurrent: 3,
  maxFileSizeMb: 500,
  theme: "system",
  historyLimit: 100,
  defaultQuality: 85,
};

interface SettingsState {
  settings: AppSettings;
  loaded: boolean;
  loadSettings: () => Promise<void>;
  updateSettings: (partial: Partial<AppSettings>) => void;
  setTheme: (theme: ThemeMode) => void;
  resetSettings: () => void;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  loaded: false,

  loadSettings: async () => {
    const stored = await loadSettings();
    set((state) => ({
      settings: { ...DEFAULT_SETTINGS, ...state.settings, ...stored },
      loaded: true,
    }));
  },

  updateSettings: (partial) => {
    set((state) => ({
      settings: { ...state.settings, ...partial },
    }));
    // Persist asynchronously (fire-and-forget)
    void saveSettings(get().settings);
  },

  setTheme: (theme) => {
    set((state) => ({
      settings: { ...state.settings, theme },
    }));
    void saveSettings(get().settings);
  },

  resetSettings: () => {
    set({ settings: DEFAULT_SETTINGS });
    void saveSettings(DEFAULT_SETTINGS);
  },
}));
