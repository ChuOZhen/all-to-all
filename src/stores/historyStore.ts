/**
 * History Store — CLAUDE.md §10
 * Stores conversion history locally, capped at settings.historyLimit entries (FIFO).
 * Persisted via Tauri store plugin in production.
 */

import { create } from "zustand";
import type { HistoryEntry } from "../types";
import { loadHistory, saveHistory } from "../lib/persist";
import { useSettingsStore } from "./settingsStore";

const DEFAULT_LIMIT = 100;

interface HistoryState {
  entries: HistoryEntry[];
  loaded: boolean;

  loadHistory: () => Promise<void>;
  addEntry: (entry: HistoryEntry) => void;
  clearHistory: () => void;
  removeEntry: (id: string) => void;
  setEntries: (entries: HistoryEntry[], limit: number) => void;
}

function getCurrentLimit(): number {
  return useSettingsStore.getState().settings.historyLimit ?? DEFAULT_LIMIT;
}

export const useHistoryStore = create<HistoryState>((set, get) => ({
  entries: [],
  loaded: false,

  loadHistory: async () => {
    const stored = await loadHistory();
    const limit = getCurrentLimit();
    set({ entries: stored.slice(0, limit), loaded: true });
  },

  addEntry: (entry) => {
    const limit = getCurrentLimit();
    const updated = [entry, ...get().entries].slice(0, limit);
    set({ entries: updated });
    void saveHistory(updated);
  },

  clearHistory: () => {
    set({ entries: [] });
    void saveHistory([]);
  },

  removeEntry: (id) => {
    const updated = get().entries.filter((e) => e.id !== id);
    set({ entries: updated });
    void saveHistory(updated);
  },

  setEntries: (entries, limit) => {
    const updated = entries.slice(0, limit);
    set({ entries: updated });
    void saveHistory(updated);
  },
}));
