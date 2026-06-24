/**
 * historyStore.test.ts — Tests for the history store with FIFO eviction.
 * CLAUDE.md §10 — History entries capped at settings.historyLimit (FIFO).
 */

import { describe, it, expect, beforeEach } from "vitest";
import { useHistoryStore } from "./historyStore";
import { useSettingsStore } from "./settingsStore";
import type { HistoryEntry } from "../types";

function makeEntry(index: number, timestamp?: number): HistoryEntry {
  return {
    id: `entry-${index}`,
    inputName: `input-${index}.png`,
    outputName: `output-${index}.pdf`,
    targetFormat: "PDF",
    sizeBytes: 1024 * (index + 1),
    durationMs: 500 * (index + 1),
    timestamp: timestamp ?? Date.now() + index,
    status: "completed",
  };
}

describe("historyStore", () => {
  beforeEach(() => {
    // Reset both stores to clean state
    useSettingsStore.getState().resetSettings();
    useHistoryStore.getState().clearHistory();
  });

  // addEntry prepends newest first
  it("should add entries with newest first", () => {
    const store = useHistoryStore.getState();
    store.addEntry(makeEntry(1, 2000));
    store.addEntry(makeEntry(2, 3000));

    const entries = useHistoryStore.getState().entries;
    expect(entries).toHaveLength(2);
    expect(entries[0].id).toBe("entry-2");
    expect(entries[1].id).toBe("entry-1");
  });

  // FIFO eviction: entries beyond historyLimit are removed
  it("should evict oldest entries beyond historyLimit (FIFO)", () => {
    // Set a low limit for testing
    useSettingsStore.getState().updateSettings({ historyLimit: 3 });

    const store = useHistoryStore.getState();

    // Add 5 entries with increasing timestamps
    store.addEntry(makeEntry(1, 1000));
    store.addEntry(makeEntry(2, 2000));
    store.addEntry(makeEntry(3, 3000));
    store.addEntry(makeEntry(4, 4000));
    store.addEntry(makeEntry(5, 5000));

    const entries = useHistoryStore.getState().entries;
    // Only 3 entries should remain (the limit)
    expect(entries).toHaveLength(3);

    // The newest 3 should be kept (entries 5, 4, 3)
    expect(entries[0].id).toBe("entry-5");
    expect(entries[1].id).toBe("entry-4");
    expect(entries[2].id).toBe("entry-3");

    // The oldest 2 (entries 1, 2) should be evicted
    expect(entries.find((e) => e.id === "entry-1")).toBeUndefined();
    expect(entries.find((e) => e.id === "entry-2")).toBeUndefined();
  });

  // clearHistory empties the store
  it("should clear all entries on clearHistory", () => {
    const store = useHistoryStore.getState();
    store.addEntry(makeEntry(1, 1000));
    store.addEntry(makeEntry(2, 2000));
    store.addEntry(makeEntry(3, 3000));
    expect(useHistoryStore.getState().entries).toHaveLength(3);

    store.clearHistory();
    expect(useHistoryStore.getState().entries).toHaveLength(0);
  });

  // removeEntry deletes a single entry by id
  it("should remove a single entry by id", () => {
    const store = useHistoryStore.getState();
    store.addEntry(makeEntry(1, 1000));
    store.addEntry(makeEntry(2, 2000));
    store.addEntry(makeEntry(3, 3000));

    store.removeEntry("entry-2");

    const entries = useHistoryStore.getState().entries;
    expect(entries).toHaveLength(2);
    expect(entries.find((e) => e.id === "entry-2")).toBeUndefined();
    // Other entries remain
    expect(entries.find((e) => e.id === "entry-1")).toBeDefined();
    expect(entries.find((e) => e.id === "entry-3")).toBeDefined();
  });

  // removeEntry on non-existent id is a no-op
  it("should be a no-op when removing non-existent id", () => {
    const store = useHistoryStore.getState();
    store.addEntry(makeEntry(1, 1000));

    store.removeEntry("non-existent-id");

    expect(useHistoryStore.getState().entries).toHaveLength(1);
  });

  // setEntries with limit trims to limit
  it("should trim entries to provided limit via setEntries", () => {
    const store = useHistoryStore.getState();
    const entries = [
      makeEntry(1, 1000),
      makeEntry(2, 2000),
      makeEntry(3, 3000),
      makeEntry(4, 4000),
      makeEntry(5, 5000),
    ];

    store.setEntries(entries, 3);

    const result = useHistoryStore.getState().entries;
    expect(result).toHaveLength(3);
    // setEntries does not sort, takes first N
    expect(result[0].id).toBe("entry-1");
    expect(result[1].id).toBe("entry-2");
    expect(result[2].id).toBe("entry-3");
  });

  // FIFO eviction respects updated historyLimit
  it("should respect updated historyLimit for new entries", () => {
    useSettingsStore.getState().updateSettings({ historyLimit: 2 });

    const store = useHistoryStore.getState();
    store.addEntry(makeEntry(1, 1000));
    store.addEntry(makeEntry(2, 2000));
    expect(useHistoryStore.getState().entries).toHaveLength(2);

    // Add a third — should evict the oldest
    store.addEntry(makeEntry(3, 3000));
    const entries = useHistoryStore.getState().entries;
    expect(entries).toHaveLength(2);
    expect(entries[0].id).toBe("entry-3");
    expect(entries[1].id).toBe("entry-2");
    expect(entries.find((e) => e.id === "entry-1")).toBeUndefined();
  });
});
