/**
 * fileQueueStore.test.ts — Tests for the file queue state machine.
 * CLAUDE.md §7 — State transitions:
 *   IDLE → QUEUED → CONVERTING → COMPLETED
 *                         ↘ ERROR → QUEUED (retry)
 *   QUEUED → REMOVED (user delete)
 *   CONVERTING → CANCELLED (user cancel)
 */

import { describe, it, expect, beforeEach } from "vitest";
import { useFileQueueStore } from "./fileQueueStore";
import type { FileInput } from "../types";

const mockFiles: FileInput[] = [
  { name: "test1.png", size: 1024, path: "/tmp/test1.png" },
  { name: "test2.pdf", size: 2048000, path: "/tmp/test2.pdf" },
  { name: "test3.jpg", size: 512000, path: "/tmp/test3.jpg" },
];

describe("fileQueueStore", () => {
  beforeEach(() => {
    useFileQueueStore.getState().resetQueue();
  });

  // Happy path: addFiles → queued status
  it("should add files with queued status", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles);

    const items = useFileQueueStore.getState().items;
    expect(items).toHaveLength(3);
    expect(items[0].name).toBe("test1.png");
    expect(items[0].status).toBe("queued");
    expect(items[0].progress).toBe(0);
    expect(items[0].targetFormat).toBe("PNG");
  });

  it("should use provided default format when adding files", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles, "PDF");

    const items = useFileQueueStore.getState().items;
    expect(items[0].targetFormat).toBe("PDF");
  });

  it("should auto-infer default format for audio files", () => {
    const store = useFileQueueStore.getState();
    const audioFiles: FileInput[] = [
      { name: "test.mp3", size: 1000, path: "/tmp/test.mp3" },
    ];
    store.addFiles(audioFiles);
    const items = useFileQueueStore.getState().items;
    // Audio files should auto-infer first audio target = "MP3"
    expect(items[0].targetFormat).toBe("MP3");
  });

  // State transition: QUEUED → CONVERTING → COMPLETED
  it("should transition queued → converting → completed", () => {
    const store = useFileQueueStore.getState();
    store.addFiles([mockFiles[0]]);
    const id = useFileQueueStore.getState().items[0].id;

    store.updateStatus(id, "converting", { progress: 0 });
    expect(useFileQueueStore.getState().items[0].status).toBe("converting");

    store.updateProgress(id, 50);
    expect(useFileQueueStore.getState().items[0].progress).toBe(50);

    store.updateStatus(id, "completed", { progress: 100, outputPath: "/tmp/out.png" });
    expect(useFileQueueStore.getState().items[0].status).toBe("completed");
    expect(useFileQueueStore.getState().items[0].outputPath).toBe("/tmp/out.png");
  });

  // State transition: CONVERTING → ERROR → QUEUED (retry)
  it("should retry errored files (error → queued)", () => {
    const store = useFileQueueStore.getState();
    store.addFiles([mockFiles[0]]);
    const id = useFileQueueStore.getState().items[0].id;

    store.updateStatus(id, "converting");
    store.updateStatus(id, "error", { error: "Something went wrong" });
    expect(useFileQueueStore.getState().items[0].status).toBe("error");
    expect(useFileQueueStore.getState().items[0].error).toBe("Something went wrong");

    store.retryFile(id);
    expect(useFileQueueStore.getState().items[0].status).toBe("queued");
    expect(useFileQueueStore.getState().items[0].error).toBeUndefined();
    expect(useFileQueueStore.getState().items[0].progress).toBe(0);
  });

  // State transition: QUEUED → REMOVED (user delete)
  it("should remove a file from the queue", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles);
    const id = useFileQueueStore.getState().items[0].id;

    store.removeFile(id);

    const items = useFileQueueStore.getState().items;
    expect(items).toHaveLength(2);
    expect(items.find((i) => i.id === id)).toBeUndefined();
  });

  // resetQueue clears all
  it("should clear all files on resetQueue", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles);
    expect(useFileQueueStore.getState().items).toHaveLength(3);

    store.resetQueue();
    expect(useFileQueueStore.getState().items).toHaveLength(0);
  });

  // setTargetFormat updates a single file's target format
  it("should update target format for a specific file", () => {
    const store = useFileQueueStore.getState();
    store.addFiles([mockFiles[0]]);
    const id = useFileQueueStore.getState().items[0].id;

    store.setTargetFormat(id, "JPG");
    expect(useFileQueueStore.getState().items[0].targetFormat).toBe("JPG");
  });

  // setGlobalTargetFormat updates all queued files
  it("should update target format for all queued files", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles, "PNG");

    store.setGlobalTargetFormat("PDF");

    const items = useFileQueueStore.getState().items;
    expect(items.every((i) => i.targetFormat === "PDF")).toBe(true);
  });

  // clearCompleted removes only completed items
  it("should clear only completed files", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles);
    const ids = useFileQueueStore.getState().items.map((i) => i.id);

    store.updateStatus(ids[0], "completed");
    store.updateStatus(ids[1], "converting");

    store.clearCompleted();

    const items = useFileQueueStore.getState().items;
    expect(items).toHaveLength(2);
    expect(items.find((i) => i.id === ids[0])).toBeUndefined();
    expect(items.find((i) => i.id === ids[1])).toBeDefined();
  });

  // getCountByStatus returns correct counts
  it("should return correct counts by status", () => {
    const store = useFileQueueStore.getState();
    store.addFiles(mockFiles);
    const ids = useFileQueueStore.getState().items.map((i) => i.id);

    store.updateStatus(ids[0], "completed");
    store.updateStatus(ids[1], "converting");

    const counts = store.getCountByStatus();
    expect(counts.total).toBe(3);
    expect(counts.queued).toBe(1);
    expect(counts.converting).toBe(1);
    expect(counts.completed).toBe(1);
    expect(counts.error).toBe(0);
  });

  // Error path: retryFile should not affect non-error items
  it("should not retry non-error files", () => {
    const store = useFileQueueStore.getState();
    store.addFiles([mockFiles[0]]);
    const id = useFileQueueStore.getState().items[0].id;

    // File is in queued status, retry should be a no-op
    store.retryFile(id);
    expect(useFileQueueStore.getState().items[0].status).toBe("queued");
  });

  // Cancelled state
  it("should support cancelled status", () => {
    const store = useFileQueueStore.getState();
    store.addFiles([mockFiles[0]]);
    const id = useFileQueueStore.getState().items[0].id;

    store.updateStatus(id, "converting");
    store.updateStatus(id, "cancelled");

    expect(useFileQueueStore.getState().items[0].status).toBe("cancelled");
  });
});
