#!/usr/bin/env bash
#
# Create minimal placeholder files for FFmpeg sidecar binaries.
# These allow `cargo build` / `tauri build` to succeed without
# downloading real FFmpeg binaries (for CI environments).
#
# Placeholder files are tiny (11 bytes) and will NOT perform actual
# conversions. Use scripts/download-ffmpeg.sh or .ps1 for real binaries.
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARIES_DIR="$(cd "$SCRIPT_DIR/../src-tauri/binaries" && pwd)"

mkdir -p "$BINARIES_DIR"

PLACEHOLDER_CONTENT="placeholder"

declare -a BINARIES=(
    "ffmpeg-x86_64-pc-windows-msvc.exe"
    "ffmpeg-x86_64-unknown-linux-gnu"
    "ffmpeg-x86_64-apple-darwin"
    "ffmpeg-aarch64-apple-darwin"
)

echo "=== Creating FFmpeg placeholder binaries ==="
echo "Target directory: $BINARIES_DIR"
echo ""

for name in "${BINARIES[@]}"; do
    path="$BINARIES_DIR/$name"
    # Only create if file doesn't exist or is a placeholder
    if [ ! -f "$path" ] || [ "$(cat "$path")" = "$PLACEHOLDER_CONTENT" ]; then
        echo "$PLACEHOLDER_CONTENT" > "$path"
        echo "  [OK] $name"
    else
        size=$(stat -c%s "$path" 2>/dev/null || stat -f%z "$path" 2>/dev/null)
        if [ "$size" -gt 1000000 ]; then
            echo "  [SKIP] $name (real binary detected, ${size} bytes)"
        else
            echo "$PLACEHOLDER_CONTENT" > "$path"
            echo "  [REPLACED] $name (was small non-placeholder file)"
        fi
    fi
done

echo ""
echo "=== Done! Placeholders created for build-time check. ==="
echo "Note: These are NOT functional FFmpeg binaries."
echo "      Run download-ffmpeg.sh or .ps1 to get real binaries."
