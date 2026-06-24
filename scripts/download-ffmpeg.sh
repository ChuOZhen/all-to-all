#!/usr/bin/env bash
#
# Download real FFmpeg binaries for Tauri sidecar integration.
# Supports Linux x64 and macOS (Intel + ARM).
#
# Usage:
#   ./scripts/download-ffmpeg.sh             # Download all available
#   ./scripts/download-ffmpeg.sh linux       # Linux x64 only
#   ./scripts/download-ffmpeg.sh macos       # macOS only (Intel + ARM)
#
# The script is idempotent: if a binary already exists and its SHA256
# matches the expected checksum, the download is skipped.
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARIES_DIR="$(cd "$SCRIPT_DIR/../src-tauri/binaries" && pwd)"

mkdir -p "$BINARIES_DIR"

TARGET="${1:-all}"

# ── Helper: check SHA256 ──
check_sha256() {
    local file="$1"
    local expected="$2"
    if [ ! -f "$file" ]; then
        return 1
    fi
    local actual
    if command -v sha256sum &>/dev/null; then
        actual=$(sha256sum "$file" | awk '{print toupper($1)}')
    elif command -v shasum &>/dev/null; then
        actual=$(shasum -a 256 "$file" | awk '{print toupper($1)}')
    else
        echo "Warning: sha256sum/shasum not found, skipping checksum verification."
        return 1
    fi
    [ "$actual" = "$expected" ]
}

# ── Linux x64 ──
LINUX_URL="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-n8.1-latest-linux64-gpl-8.1.tar.xz"
LINUX_SHA256="D34B98DFAD299C1AA6BD566E93C6B8452E67E90D328298B9BBD50350FA411F29"
LINUX_BINARY_NAME="ffmpeg-x86_64-unknown-linux-gnu"

download_linux() {
    echo "[Linux x64] Checking FFmpeg binary..."
    local dest="$BINARIES_DIR/$LINUX_BINARY_NAME"

    if check_sha256 "$dest" "$LINUX_SHA256"; then
        echo "  [SKIP] Binary already exists with correct checksum."
        return
    fi

    echo "  Downloading from BtbN/FFmpeg-Builds..."
    local tmpdir
    tmpdir=$(mktemp -d)
    trap "rm -rf '$tmpdir'" RETURN

    curl -L -o "$tmpdir/ffmpeg.tar.xz" "$LINUX_URL"
    tar -xf "$tmpdir/ffmpeg.tar.xz" -C "$tmpdir"

    local ffmpeg_bin
    ffmpeg_bin=$(find "$tmpdir" -name "ffmpeg" -type f | head -1)
    if [ -z "$ffmpeg_bin" ]; then
        echo "Error: ffmpeg binary not found in archive." >&2
        return 1
    fi

    cp "$ffmpeg_bin" "$dest"
    chmod +x "$dest"

    local size_mb
    size_mb=$(du -m "$dest" | awk '{print $1}')
    echo "  [OK] Installed: $dest (${size_mb} MB)"
}

# ── macOS Intel ──
MACOS_INTEL_URL="https://evermeet.cx/ffmpeg/getrelease/ffmpeg"
MACOS_INTEL_BINARY_NAME="ffmpeg-x86_64-apple-darwin"

download_macos_intel() {
    echo "[macOS x64] Checking FFmpeg binary..."
    local dest="$BINARIES_DIR/$MACOS_INTEL_BINARY_NAME"

    # evermeet.cx doesn't publish SHA256 in a stable way, so we download if file < 1MB
    if [ -f "$dest" ] && [ "$(stat -f%z "$dest" 2>/dev/null || stat -c%s "$dest" 2>/dev/null)" -gt 1000000 ]; then
        echo "  [SKIP] Binary already exists (>1MB, assumed valid)."
        return
    fi

    echo "  Downloading from evermeet.cx..."
    curl -L -o "$dest" "$MACOS_INTEL_URL"
    chmod +x "$dest"

    local size_mb
    size_mb=$(du -m "$dest" | awk '{print $1}')
    echo "  [OK] Installed: $dest (${size_mb} MB)"
}

# ── macOS ARM64 ──
MACOS_ARM_URL="https://www.osxexperts.net/ffmpeg6arm.zip"
MACOS_ARM_BINARY_NAME="ffmpeg-aarch64-apple-darwin"

download_macos_arm() {
    echo "[macOS ARM64] Checking FFmpeg binary..."
    local dest="$BINARIES_DIR/$MACOS_ARM_BINARY_NAME"

    if [ -f "$dest" ] && [ "$(stat -f%z "$dest" 2>/dev/null || stat -c%s "$dest" 2>/dev/null)" -gt 1000000 ]; then
        echo "  [SKIP] Binary already exists (>1MB, assumed valid)."
        return
    fi

    echo "  Downloading macOS ARM64 build..."
    local tmpdir
    tmpdir=$(mktemp -d)
    trap "rm -rf '$tmpdir'" RETURN

    # Try evermeet.cx ARM build first (if available)
    if curl -sL --fail "https://evermeet.cx/ffmpeg/getrelease/ffmpeg/arm" -o "$tmpdir/ffmpeg.zip"; then
        unzip -o "$tmpdir/ffmpeg.zip" -d "$tmpdir"
        cp "$tmpdir/ffmpeg" "$dest"
    else
        echo "  Warning: macOS ARM64 binary download not automated."
        echo "  Please download manually from https://evermeet.cx/ffmpeg/ and rename to:"
        echo "  $dest"
        return 0
    fi

    chmod +x "$dest"
    echo "  [OK] Installed: $dest"
}

# ── Main ──
echo "=== FileShift Pro: FFmpeg Sidecar Downloader ==="
echo "Target directory: $BINARIES_DIR"
echo ""

case "$TARGET" in
    linux)
        download_linux
        ;;
    macos)
        download_macos_intel
        download_macos_arm
        ;;
    all)
        # On Linux, download Linux binary
        if [ "$(uname -s)" = "Linux" ]; then
            download_linux
        fi
        # On macOS, download macOS binaries
        if [ "$(uname -s)" = "Darwin" ]; then
            ARCH=$(uname -m)
            if [ "$ARCH" = "arm64" ]; then
                download_macos_arm
            else
                download_macos_intel
            fi
        fi
        # Always offer Linux for cross-compilation
        download_linux
        ;;
    *)
        echo "Unknown target: $TARGET"
        echo "Usage: $0 [linux|macos|all]"
        exit 1
        ;;
esac

echo ""
echo "=== Done! ==="
