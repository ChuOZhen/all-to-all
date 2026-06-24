/**
 * Persistence layer using Tauri store plugin.
 * CLAUDE.md §9 / §10 — settings.json and history.json persisted to disk.
 *
 * In browser dev mode, all operations return empty/null gracefully.
 */

import { isTauri } from "./tauri";
import type { AppSettings, HistoryEntry } from "../types";

/**
 * Load settings from the store.
 * Returns a partial object that the caller merges with defaults.
 */
export async function loadSettings(): Promise<Partial<AppSettings>> {
  if (!isTauri()) return {};
  try {
    const { load } = await import("@tauri-apps/plugin-store");
    const store = await load("settings.json");
    const keys = ["outputDir", "maxConcurrent", "maxFileSizeMb", "theme", "historyLimit", "defaultQuality"];
    const result: Partial<AppSettings> = {};
    for (const key of keys) {
      const value = await store.get<unknown>(key);
      if (value !== null && value !== undefined) {
        // Assign with proper typing
        (result as Record<string, unknown>)[key] = value;
      }
    }
    return result;
  } catch {
    return {};
  }
}

/**
 * Save settings to the store.
 */
export async function saveSettings(settings: AppSettings): Promise<void> {
  if (!isTauri()) return;
  try {
    const { load } = await import("@tauri-apps/plugin-store");
    const store = await load("settings.json");
    await store.set("outputDir", settings.outputDir);
    await store.set("maxConcurrent", settings.maxConcurrent);
    await store.set("maxFileSizeMb", settings.maxFileSizeMb);
    await store.set("theme", settings.theme);
    await store.set("historyLimit", settings.historyLimit);
    await store.set("defaultQuality", settings.defaultQuality);
    await store.save();
  } catch {
    // Silently fail — persistence is best-effort
  }
}

/**
 * Load history entries from the store.
 */
export async function loadHistory(): Promise<HistoryEntry[]> {
  if (!isTauri()) return [];
  try {
    const { load } = await import("@tauri-apps/plugin-store");
    const store = await load("history.json");
    const entries = await store.get<HistoryEntry[]>("entries");
    return entries ?? [];
  } catch {
    return [];
  }
}

/**
 * Save history entries to the store.
 */
export async function saveHistory(entries: HistoryEntry[]): Promise<void> {
  if (!isTauri()) return;
  try {
    const { load } = await import("@tauri-apps/plugin-store");
    const store = await load("history.json");
    await store.set("entries", entries);
    await store.save();
  } catch {
    // Silently fail — persistence is best-effort
  }
}
