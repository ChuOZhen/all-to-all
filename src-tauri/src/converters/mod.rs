// CLAUDE.md §4 — Converter modules.
// Each module is independently testable with no shared mutable state (§13).

pub mod image;
pub mod data;
pub mod document;
pub mod archive;
pub mod image_to_pdf;
pub mod audio;

// Future modules (Phase 3+):
//   font.rs     — fonttools / woff2
