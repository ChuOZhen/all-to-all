// FileShift Pro — backend library entry point.
// CLAUDE.md §2 / §5 — Tauri 2.x application setup.
//
// Phase 1-7 implemented: image, data, document, archive, images-to-PDF conversion
// engines are wired into the invoke handler. Settings/history persistence via store
// plugin. Audio / video conversion via FFmpeg sidecar and opener plugin are
// implemented. Font converters are future work (Phase 2+).

mod commands;
mod converters;
mod utils;

use commands::{convert_file, create_archive, convert_images_to_pdf, get_file_info};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![convert_file, create_archive, convert_images_to_pdf, get_file_info])
        .run(tauri::generate_context!());

    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("Failed to run FileShift Pro: {}", e);
            std::process::exit(1);
        }
    }
}
