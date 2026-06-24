# FileShift Pro

> Local-first, cross-platform desktop file conversion application.

All conversions run locally — no data leaves your machine.

[![CI](https://github.com/<owner>/<repo>/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/<owner>/<repo>/actions/workflows/build.yml)

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop shell | Tauri 2.x (Rust) |
| Frontend | React 18 + TypeScript |
| Styling | Tailwind CSS 3 |
| Build | Vite |
| State | Zustand |
| Testing | Vitest + `cargo test` |

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 18+ (with npm)
- [Rust](https://www.rust-lang.org/) (stable channel)
- [Tauri CLI](https://tauri.app/) (`npm install -g @tauri-apps/cli` or use `npx tauri`)

### Installation

```bash
# Install frontend dependencies
npm install

# Run in development mode (browser only — no Tauri backend)
npm run dev

# Run as Tauri desktop app (requires Rust toolchain)
npm run tauri dev
```

### Building for Production

```bash
# Build frontend
npm run build

# Build Tauri desktop app (produces platform-specific installer)
npm run tauri build
```

## Project Structure

```
fileshift-pro/
├── src/                       React frontend
│   ├── components/
│   │   ├── layout/            TopBar, SideNav, BottomNav
│   │   ├── converter/         DropZone, FileQueue, FileRow, GlobalControls
│   │   ├── history/           HistoryList
│   │   ├── settings/          SettingsPanel
│   │   └── ui/                Button, Select, Badge, ProgressBar
│   ├── stores/                Zustand state stores
│   ├── hooks/                 useConversion, useDropZone
│   ├── lib/                   tauri wrappers, format registry, utils
│   └── types/                 Shared TypeScript types
├── src-tauri/                 Rust backend
│   └── src/
│       ├── commands/          Tauri IPC commands
│       ├── converters/        Conversion logic (Phase 2+)
│       └── utils/             Backend utilities (Phase 2+)
├── CLAUDE.md                  Project specification
└── tailwind.config.js         Tailwind theme (frozen design tokens)
```

## Supported Formats

### Phase 2: Image Conversion Engine

Raster-to-raster and SVG-to-raster conversions are now fully implemented using the Rust `image` crate (raster) and `resvg` + `tiny-skia` (SVG rendering).

**Image Conversion Support Matrix:**

| Input Format | Supported Outputs | Engine | Notes |
|---|---|---|---|
| PNG | JPG, WebP, BMP, TIFF, GIF | `image` crate | JPEG quality configurable (1–100, default 85) |
| JPG / JPEG | PNG, WebP, BMP, TIFF, GIF | `image` crate | — |
| WebP | PNG, JPG, BMP, TIFF, GIF | `image` crate | — |
| BMP | PNG, JPG, WebP, TIFF, GIF | `image` crate | — |
| TIFF / TIF | PNG, JPG, WebP, BMP, GIF | `image` crate | — |
| GIF | PNG, JPG, WebP, BMP, TIFF | `image` crate | First frame only |
| SVG | PNG, JPG | `resvg` + `tiny-skia` | Vector rendering at 1× scale |

**Not yet supported (requires system dependency):** AVIF (needs `libdav1d`), HEIC (needs `libheif`).

**Unsupported:** Raster → SVG (vectorization is out of scope for Phase 2).

### Phase 3: Data / Code Conversion Engine

Data format conversions are now fully implemented using `serde_json::Value` as intermediate representation, with format-specific parsing and serialization via `serde_json`, `serde_yaml`, `toml`, `csv`, and `quick-xml` crates. Base64 encode/decode uses the Rust `base64` crate.

**Data Conversion Support Matrix:**

| Input Format | Supported Outputs | Engine | Notes |
|---|---|---|---|
| JSON | CSV, YAML, TOML, XML, BASE64, JSON | `serde_json` | JSON→JSON: pretty-print or minify (via `extra_params.operation=minify`) |
| CSV | JSON, YAML, TOML, XML, BASE64 | `csv` crate | First row as headers; each row → object |
| YAML / YML | JSON, CSV, TOML, XML, BASE64 | `serde_yaml` | — |
| TOML | JSON, CSV, YAML, XML, BASE64 | `toml` crate | Top-level must be a table (TOML limitation) |
| XML | JSON, CSV, YAML, TOML, BASE64 | `quick-xml` | Output wrapped in `<data>` root element |
| BASE64 / B64 | JSON, CSV, YAML, TOML, XML, TXT | `base64` crate | Decoded to original bytes; invalid base64 returns `CONVERSION_FAILED` |

**CSV specifics:** JSON → CSV requires a JSON array of objects; headers taken from first object's keys; missing fields left empty.

**XML specifics:** XML output wraps content in a `<data>` root element. Array items use `<item>` tags. String values are XML-escaped.

### Phase 4: Document Conversion Engine

Document conversions are implemented using `printpdf` (TXT→PDF), `pulldown-cmark` (Markdown→HTML), and `html2md` (HTML→Markdown).

**Document Conversion Support Matrix:**

| Input Format | Supported Outputs | Engine | Notes |
|---|---|---|---|
| TXT | PDF | `printpdf` | A4 pages, Helvetica font, ~45 lines/page, simple text wrapping |
| MD / MARKDOWN | HTML | `pulldown-cmark` | Full CommonMark support including tables, footnotes, strikethrough, task lists |
| HTML | MD / MARKDOWN | `html2md` | Converts HTML elements to Markdown equivalents |

**TXT→PDF specifics:** Uses built-in Helvetica font. Text is wrapped at ~90 chars/line. Pages are A4 size. Long files automatically paginate.

### Phase 5: Archive Creation Engine

Archive creation is implemented using the `zip` crate (ZIP) and `tar` + `flate2` (TAR.GZ). Multiple files are packed into a single archive via the `create_archive` command.

**Archive Creation Support Matrix:**

| Input | Supported Outputs | Engine | Notes |
|---|---|---|---|
| Multiple files | ZIP | `zip` crate | Deflate compression; file names preserved |
| Multiple files | TAR.GZ | `tar` + `flate2` | Gzip compression; file names preserved |

**Usage:** Set the global target format to ZIP or TAR.GZ, then click "Convert All". All queued files are packed into a single archive. Archive extraction is not yet supported.

### Phase 6: Multiple Images → PDF

Multiple images can be merged into a single PDF using `printpdf` with the `embedded_images` feature. Each image is placed on its own A4 page, centered and fit with margins while preserving aspect ratio.

**Images → PDF Support Matrix:**

| Input | Supported Outputs | Engine | Notes |
|---|---|---|---|
| PNG/JPG/JPEG/WEBP/BMP/TIFF/GIF (multiple) | PDF | `printpdf` + `image` | One image per A4 page; centered, aspect-ratio preserved |
| SVG | — | — | Not supported (vector format requires rasterization) |

**Usage:** Set the global target format to PDF, add multiple image files, then click "Convert All". All queued images are combined into a single `combined.pdf`.

### Phase 7: Settings Persistence & History Page

Settings and conversion history are now persisted to local disk via the Tauri Store plugin (`tauri-plugin-store`). Settings changes (theme, concurrency, quality, etc.) are saved automatically and restored on next launch. Conversion history is stored in FIFO order, capped at the configured `historyLimit`.

**Persistence files:**

| Store file | Contents | Location |
|---|---|---|
| `settings.json` | All app settings (outputDir, maxConcurrent, maxFileSizeMb, theme, historyLimit, defaultQuality) | Tauri app data directory |
| `history.json` | Conversion history entries (inputName, outputName, format, size, duration, timestamp, status) | Tauri app data directory |

**Theme switching:** Supports light, dark, and system modes. "System" follows the OS preference via `matchMedia("(prefers-color-scheme: dark)")` and updates in real time when the OS theme changes.

**History page features:** Table view with status icons, file names, format, size, duration, and timestamp columns. Clear History button and per-entry Remove button. Entries sorted by timestamp descending (newest first).

### Phase 8: Audio Conversion & Video → GIF (FFmpeg)

Audio-to-audio transcoding and video-to-GIF extraction are implemented using the FFmpeg sidecar via `tauri-plugin-shell`. Audio files can be converted between any supported audio format. Video files can be converted to animated GIF.

**Audio Conversion Support Matrix:**

| Input Format | Supported Outputs | Engine | Notes |
|---|---|---|---|
| MP3 | WAV, FLAC, AAC, OGG, M4A, OPUS | FFmpeg | MP3 quality uses VBR (configurable via quality parameter) |
| WAV | MP3, FLAC, AAC, OGG, M4A, OPUS | FFmpeg | — |
| FLAC | MP3, WAV, AAC, OGG, M4A, OPUS | FFmpeg | — |
| AAC | MP3, WAV, FLAC, OGG, M4A, OPUS | FFmpeg | — |
| OGG | MP3, WAV, FLAC, AAC, M4A, OPUS | FFmpeg | — |
| M4A | MP3, WAV, FLAC, AAC, OGG, OPUS | FFmpeg | — |
| OPUS | MP3, WAV, FLAC, AAC, OGG, M4A | FFmpeg | — |

**Video → GIF Support Matrix:**

| Input Format | Supported Outputs | Engine | Notes |
|---|---|---|---|
| MP4 | GIF | FFmpeg | 10 fps, max width 480px, lanczos scaling |
| MKV | GIF | FFmpeg | Same parameters as MP4 |
| AVI | GIF | FFmpeg | Same parameters as MP4 |
| MOV | GIF | FFmpeg | Same parameters as MP4 |
| WebM | GIF | FFmpeg | Same parameters as MP4 |

**Usage:** Set the target format to the desired audio format or GIF, then click "Convert". FFmpeg must be installed as a sidecar binary in `src-tauri/binaries/`.

### FFmpeg Sidecar Deployment

The FFmpeg sidecar binary is required for audio/video conversion. The Tauri build system checks for its existence at compile time. Two deployment modes are supported:

**Real binaries** (for local development and production builds): Download via the provided scripts:

```bash
# Windows (PowerShell)
.\scripts\download-ffmpeg.ps1

# Linux / macOS (Bash)
./scripts/download-ffmpeg.sh
```

The scripts download FFmpeg from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) (Windows) and [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) (Linux), rename them to the Tauri sidecar format (`ffmpeg-{target-triple}[.exe]`), and place them in `src-tauri/binaries/`. Downloads are idempotent — existing binaries with matching SHA256 are skipped.

**Placeholder binaries** (for CI and build-only environments): Run `./scripts/create-placeholders.sh` to create minimal placeholder files that satisfy the Tauri build-time check without downloading the real binary. Placeholder binaries allow compilation but cannot perform actual conversions.

Binary naming convention:

| Platform | File Name |
|----------|-----------|
| Windows x64 | `ffmpeg-x86_64-pc-windows-msvc.exe` |
| Linux x64 | `ffmpeg-x86_64-unknown-linux-gnu` |
| macOS x64 | `ffmpeg-x86_64-apple-darwin` |
| macOS ARM64 | `ffmpeg-aarch64-apple-darwin` |

SHA256 checksums and source URLs are documented in `src-tauri/binaries/README.md`.

### Planned conversion support (Phase 9+):

| Category | Formats |
|----------|---------|
| Font | TTF, OTF, WOFF, WOFF2 |

## CI/CD

This project uses GitHub Actions for continuous integration. The workflow (`.github/workflows/build.yml`) runs on every push and pull request to `main` and `dev` branches.

**Job 1 — `lint-and-test`** (Ubuntu 22.04):
- `cargo check` and `cargo test` (Rust backend)
- `tsc --noEmit` (TypeScript type checking)
- `vitest run` (frontend unit tests)

**Job 2 — `build-tauri`** (experimental, `continue-on-error`):
- Full `tauri build` to verify the desktop bundle compiles.

## Testing

```bash
# Frontend tests (Vitest)
npm test

# Backend tests (Rust)
cd src-tauri && cargo test

# Type checking
npx tsc --noEmit

# E2E audio conversion tests (requires real FFmpeg binary)
cd src-tauri && cargo test --test audio_e2e -- --ignored
```

## Build from Source

### Prerequisites

**All platforms:**
- [Rust](https://rustup.rs/) (stable, 1.75+)
- [Node.js](https://nodejs.org/) 18+ and npm 9+
- FFmpeg sidecar binary in `src-tauri/binaries/` (run `scripts/download-ffmpeg.ps1` or `.sh`)

**Windows:**
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (or full Visual Studio with "Desktop development with C++" workload)
- [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (pre-installed on Windows 10/11)
- [WiX Toolset 3](https://wixtoolset.org/) (for MSI installer; bundled automatically by Tauri)
- [NSIS](https://nsis.sourceforge.io/) (for EXE installer; bundled automatically by Tauri)

**Linux (Ubuntu/Debian):**
```bash
sudo apt install libwebkit2gtk-4.1-dev libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

**macOS:**
- Xcode Command Line Tools: `xcode-select --install`

### Build Commands

```bash
# 1. Install frontend dependencies
npm install

# 2. Download FFmpeg sidecar (if not already present)
#    Windows:
.\scripts\download-ffmpeg.ps1
#    Linux/macOS:
./scripts/download-ffmpeg.sh

# 3. Build production bundle (frontend + Rust + installer)
npx tauri build
```

### Build Output

Build artifacts are placed in `src-tauri/target/release/bundle/`:

| Platform | Artifacts | Location |
|----------|-----------|----------|
| Windows | `.msi` installer, `.exe` setup | `bundle/msi/`, `bundle/nsis/` |
| Linux | `.deb`, `.AppImage` | `bundle/deb/`, `bundle/appimage/` |
| macOS | `.dmg`, `.app` | `bundle/dmg/`, `bundle/macos/` |

Each installer includes the main application binary, frontend assets, and the FFmpeg sidecar binary (~217 MB compressed). The FFmpeg sidecar is automatically bundled by Tauri's `externalBin` configuration.

### Development Build

For local development with hot reload:

```bash
npm install
npm run tauri dev
```

### Platform Notes

Cross-compilation is not supported — each platform must be built on its own OS. For multi-platform releases, use CI/CD runners matching each target OS (Windows, Linux, macOS).

The FFmpeg sidecar binary must match the target platform. The download scripts detect the current platform and download the appropriate binary. For CI, run `scripts/create-placeholders.sh` to create minimal placeholder files that satisfy the build-time check without downloading real FFmpeg.

## Contributing

This project follows a branch-based workflow: `main` (stable) ← `dev` ← feature branches.

1. Fork the repository and create a feature branch from `dev`.
2. Follow [Conventional Commits](https://www.conventionalcommits.org/) for commit messages (`feat:`, `fix:`, `chore:`, `docs:`).
3. Ensure all tests pass before opening a pull request:
   ```bash
   cd src-tauri && cargo test
   npm test
   npx tsc --noEmit
   ```
4. Keep files under 400 lines. No `unwrap()` in production Rust. No `any` in TypeScript.
5. Open a pull request targeting `dev`.

## License

MIT
