# Changelog

All notable changes to FileShift Pro will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-06-24

### Added

- Tauri 2.x desktop app scaffold with React 18 + TypeScript + Vite + Tailwind CSS 3 + Zustand.
- Local-first file conversion: all processing happens on the user's machine.
- Image conversion via the Rust `image` crate: PNG, JPG, WEBP, BMP, TIFF, GIF ↔ any raster format; SVG → PNG/JPG with quality control.
- Data / code conversion via `serde_json`/`csv`/`serde_yaml`/`toml`/`quick-xml`/`base64`: JSON ↔ CSV/YAML/TOML/XML, JSON pretty/minify, Base64 encode/decode.
- Document conversion: TXT → PDF (printpdf), Markdown ↔ HTML (pulldown-cmark / html2md).
- Archive creation: multiple files → ZIP (deflate) or TAR.GZ (gzip).
- Multiple images → single PDF, one image per A4 page, centered with aspect ratio preserved.
- Audio conversion via FFmpeg sidecar: MP3, WAV, FLAC, AAC, OGG, M4A, OPUS ↔ any audio format.
- Video → GIF conversion via FFmpeg sidecar.
- Real FFmpeg binary deployment for Windows x64 and Linux x64 with download scripts; macOS supported via the same scripts.
- Drag & drop zone, file queue, global target format selector, progress badges, and per-row format selection.
- Settings persistence and conversion history via `tauri-plugin-store`.
- Light / dark / system theme support.
- GitHub Actions CI workflow for lint, test, and build.
- Cross-platform build support: `cargo tauri build` produces `.msi`, `.exe`, `.deb`, `.AppImage`, `.dmg`, etc.

### Notes

- v1.0.0 focuses on local conversion for images, data, documents, archives, audio, and short video GIFs.
- LibreOffice/Office, HEIC, CSV↔XLSX, archive extraction/re-packing, full video suite, font conversion, and auto-update are deferred to future releases.
