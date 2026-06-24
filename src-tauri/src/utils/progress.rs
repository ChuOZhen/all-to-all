// CLAUDE.md §5 / §8 — Progress event emitter.
// Emits "conversion-progress" events to the frontend via Tauri.

use tauri::{AppHandle, Emitter};
use serde_json::json;

/// Emit a progress event to the frontend.
/// Event name: "conversion-progress" (CLAUDE.md §5).
/// Payload: { jobId, percent, stage }
pub fn emit_progress(app: &AppHandle, job_id: &str, percent: u8, stage: &str) {
    let payload = json!({
        "jobId": job_id,
        "percent": percent,
        "stage": stage,
    });
    // Ignore emit errors — progress events are best-effort
    let _ = app.emit("conversion-progress", payload);
}
