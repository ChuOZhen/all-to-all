/**
 * File Queue Store — CLAUDE.md §7 State Machine
 *
 * State transitions:
 *   IDLE → QUEUED → CONVERTING → COMPLETED
 *                         ↘ ERROR → QUEUED (retry)
 *   QUEUED → REMOVED (user delete)
 *   CONVERTING → CANCELLED (user cancel)
 *
 * IDLE and REMOVED are implicit: IDLE = empty queue, REMOVED = item deleted.
 */

import { create } from "zustand";
import type { QueueItem, QueueItemStatus, FileInput } from "../types";
import { generateId } from "../lib/utils";
import { getTargetFormatsForFile } from "../lib/formats";

interface FileQueueState {
  items: QueueItem[];

  // Add files to the queue (IDLE → QUEUED)
  addFiles: (files: FileInput[], defaultFormat?: string) => void;

  // Remove a single file (QUEUED → REMOVED)
  removeFile: (id: string) => void;

  // Update a file's status and optional fields
  updateStatus: (id: string, status: QueueItemStatus, updates?: Partial<QueueItem>) => void;

  // Update progress during conversion
  updateProgress: (id: string, percent: number) => void;

  // Set target format for a specific file
  setTargetFormat: (id: string, format: string) => void;

  // Set a global target format for all queued files
  setGlobalTargetFormat: (format: string) => void;

  // Retry an errored file (ERROR → QUEUED)
  retryFile: (id: string) => void;

  // Clear all files from the queue
  resetQueue: () => void;

  // Clear completed files only
  clearCompleted: () => void;

  // Get count of files by status
  getCountByStatus: () => { total: number; queued: number; converting: number; completed: number; error: number };
}

export const useFileQueueStore = create<FileQueueState>((set, get) => ({
  items: [],

  addFiles: (files, defaultFormat) => {
    const newItems: QueueItem[] = files.map((file) => {
      // BUG-09: Auto-infer default format from file type when no explicit default given
      const formats = getTargetFormatsForFile(file.name);
      const autoFormat = defaultFormat ?? formats[0] ?? "PNG";
      return {
        id: generateId(),
        name: file.name,
        size: file.size,
        inputPath: file.path ?? file.name,
        targetFormat: autoFormat,
        status: "queued" as QueueItemStatus,
        progress: 0,
        createdAt: Date.now(),
      };
    });
    set((state) => ({ items: [...state.items, ...newItems] }));
  },

  removeFile: (id) => {
    set((state) => ({ items: state.items.filter((item) => item.id !== id) }));
  },

  updateStatus: (id, status, updates) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id
          ? { ...item, status, ...updates }
          : item
      ),
    }));
  },

  updateProgress: (id, percent) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id ? { ...item, progress: percent } : item
      ),
    }));
  },

  setTargetFormat: (id, format) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id ? { ...item, targetFormat: format } : item
      ),
    }));
  },

  setGlobalTargetFormat: (format) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.status === "queued" ? { ...item, targetFormat: format } : item
      ),
    }));
  },

  retryFile: (id) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id && item.status === "error"
          ? { ...item, status: "queued" as QueueItemStatus, progress: 0, error: undefined }
          : item
      ),
    }));
  },

  resetQueue: () => {
    set({ items: [] });
  },

  clearCompleted: () => {
    set((state) => ({
      items: state.items.filter((item) => item.status !== "completed"),
    }));
  },

  getCountByStatus: () => {
    const items = get().items;
    return {
      total: items.length,
      queued: items.filter((i) => i.status === "queued").length,
      converting: items.filter((i) => i.status === "converting").length,
      completed: items.filter((i) => i.status === "completed").length,
      error: items.filter((i) => i.status === "error").length,
    };
  },
}));
