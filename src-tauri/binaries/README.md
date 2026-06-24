# FFmpeg Sidecar Binaries

This directory contains FFmpeg binaries used by the Tauri sidecar for audio/video
conversion. The Tauri build script (`tauri-build`) requires these files to exist
at compile time when `externalBin` is configured in `tauri.conf.json`.

## Binary Sources

| Platform | Target Triple | Source | Version |
|----------|--------------|--------|---------|
| Windows x64 | `x86_64-pc-windows-msvc` | [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) full build | 8.1.1 |
| Linux x64 | `x86_64-unknown-linux-gnu` | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) GPL | n8.1 |
| macOS x64 | `x86_64-apple-darwin` | [evermeet.cx](https://evermeet.cx/ffmpeg/) | 8.x |
| macOS ARM64 | `aarch64-apple-darwin` | [evermeet.cx](https://evermeet.cx/ffmpeg/) | 8.x |

## SHA256 Checksums

| File | SHA256 |
|------|--------|
| `ffmpeg-x86_64-pc-windows-msvc.exe` | `09948D4CDD0650DA6FF5A87577469F2A218DC2615AE379F8F734D24C49DE0F73` |
| `ffmpeg-x86_64-unknown-linux-gnu` | `D34B98DFAD299C1AA6BD566E93C6B8452E67E90D328298B9BBD50350FA411F29` |

## Downloading Real Binaries

### Automated (recommended)

**Windows (PowerShell):**
```powershell
.\scripts\download-ffmpeg.ps1
```

**Linux / macOS (Bash):**
```bash
./scripts/download-ffmpeg.sh
```

These scripts are idempotent — they skip download if the binary already exists
and its SHA256 checksum matches the expected value.

### Manual

1. Download FFmpeg for your platform from the source listed in the table above.
2. Rename the binary to match the target triple format:
   - Windows x64: `ffmpeg-x86_64-pc-windows-msvc.exe`
   - Linux x64: `ffmpeg-x86_64-unknown-linux-gnu`
   - macOS x64: `ffmpeg-x86_64-apple-darwin`
   - macOS ARM64: `ffmpeg-aarch64-apple-darwin`
3. Place the renamed binary in this directory.

## Placeholder Files (for CI)

If real binaries are not present, the build will fail because `tauri-build`
checks for file existence. Run the placeholder creation script to create
minimal placeholder files that satisfy the build check:

```bash
./scripts/create-placeholders.sh
```

Placeholder files are tiny (11 bytes) and allow compilation but **will not**
perform actual conversions. They exist solely to pass the Tauri build-time
external binary check.

## License

FFmpeg is licensed under the GNU GPL v2+ (full build) or GNU LGPL v2.1+ (essentials).
The source builds used here include GPL-licensed components (libx264, libx265, etc.).
Ensure compliance with the GPL/LGPL terms when distributing the application.

See https://ffmpeg.org/legal.html for details.
