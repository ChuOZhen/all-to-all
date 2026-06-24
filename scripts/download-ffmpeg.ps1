<#
.SYNOPSIS
    Download real FFmpeg binaries for Tauri sidecar integration.
.DESCRIPTION
    Downloads FFmpeg binaries for Windows x64 and Linux x64 from official
    sources and places them in src-tauri/binaries/ with the correct
    Tauri sidecar naming convention.
    The script is idempotent: if a binary already exists and its SHA256
    matches the expected checksum, the download is skipped.
.PARAMETER Platform
    Which platform(s) to download for. Options: windows, linux, all.
    Default: all (windows + linux).
.EXAMPLE
    .\scripts\download-ffmpeg.ps1
    .\scripts\download-ffmpeg.ps1 -Platform windows
#>

param(
    [ValidateSet("windows", "linux", "all")]
    [string]$Platform = "all"
)

$ErrorActionPreference = "Stop"
$BinariesDir = Join-Path $PSScriptRoot "..\src-tauri\binaries"
$BinariesDir = [System.IO.Path]::GetFullPath($BinariesDir)

# Ensure binaries directory exists
if (-not (Test-Path $BinariesDir)) {
    New-Item -ItemType Directory -Path $BinariesDir -Force | Out-Null
}

# ── Windows x64 ──
$WinUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-full.7z"
$WinExpectedSha256 = "09948D4CDD0650DA6FF5A87577469F2A218DC2615AE379F8F734D24C49DE0F73"
$WinBinaryName = "ffmpeg-x86_64-pc-windows-msvc.exe"

function Test-Sha256 {
    param([string]$Path, [string]$ExpectedHash)
    if (-not (Test-Path $Path)) { return $false }
    $actualHash = (Get-FileHash -Algorithm SHA256 $Path).Hash
    return $actualHash -eq $ExpectedHash
}

function Download-Windows {
    Write-Host "[Windows x64] Checking FFmpeg binary..."
    $destPath = Join-Path $BinariesDir $WinBinaryName

    if (Test-Sha256 -Path $destPath -ExpectedHash $WinExpectedSha256) {
        Write-Host "  [SKIP] Binary already exists with correct checksum."
        return
    }

    Write-Host "  Downloading from gyan.dev..."
    $tempFile = Join-Path $env:TEMP "ffmpeg-release-full.7z"

    # Download
    try {
        Invoke-WebRequest -Uri $WinUrl -OutFile $tempFile -UseBasicParsing
    } catch {
        # Fallback: try winget path
        Write-Host "  Direct download failed, trying winget..."
        $wingetPath = Get-ChildItem "C:\Users\*\AppData\Local\Microsoft\WinGet\Packages\Gyan.FFmpeg*\ffmpeg*\bin\ffmpeg.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($wingetPath) {
            Copy-Item $wingetPath.FullName $destPath -Force
            Write-Host "  [OK] Copied from winget: $($wingetPath.FullName)"
            return
        }
        throw "Failed to download FFmpeg: $_"
    }

    # Extract using 7-Zip if available, otherwise try Expand-Archive
    $extractDir = Join-Path $env:TEMP "ffmpeg-extract"
    if (Test-Path $extractDir) { Remove-Item $extractDir -Recurse -Force }
    New-Item -ItemType Directory -Path $extractDir | Out-Null

    $sevenZip = Get-Command "7z" -ErrorAction SilentlyContinue
    if ($sevenZip) {
        & 7z x $tempFile -o"$extractDir" -y | Out-Null
    } else {
        Write-Host "  7-Zip not found. Trying .zip alternative..."
        # Try the zip build instead
        $zipUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-full.zip"
        Invoke-WebRequest -Uri $zipUrl -OutFile "$tempFile.zip" -UseBasicParsing
        Expand-Archive -Path "$tempFile.zip" -DestinationPath $extractDir -Force
    }

    $ffmpegExe = Get-ChildItem $extractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
    if (-not $ffmpegExe) {
        throw "ffmpeg.exe not found in downloaded archive"
    }

    Copy-Item $ffmpegExe.FullName $destPath -Force
    Remove-Item $extractDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $tempFile -Force -ErrorAction SilentlyContinue

    $actualSize = [math]::Round((Get-Item $destPath).Length / 1MB, 1)
    Write-Host "  [OK] Installed: $destPath ($actualSize MB)"
}

# ── Linux x64 ──
$LinuxUrl = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-n8.1-latest-linux64-gpl-8.1.tar.xz"
$LinuxExpectedSha256 = "D34B98DFAD299C1AA6BD566E93C6B8452E67E90D328298B9BBD50350FA411F29"
$LinuxBinaryName = "ffmpeg-x86_64-unknown-linux-gnu"

function Download-Linux {
    Write-Host "[Linux x64] Checking FFmpeg binary..."
    $destPath = Join-Path $BinariesDir $LinuxBinaryName

    if (Test-Sha256 -Path $destPath -ExpectedHash $LinuxExpectedSha256) {
        Write-Host "  [SKIP] Binary already exists with correct checksum."
        return
    }

    Write-Host "  Downloading from BtbN/FFmpeg-Builds..."
    $tempFile = Join-Path $env:TEMP "ffmpeg-linux.tar.xz"

    try {
        Invoke-WebRequest -Uri $LinuxUrl -OutFile $tempFile -UseBasicParsing
    } catch {
        throw "Failed to download Linux FFmpeg: $_"
    }

    $extractDir = Join-Path $env:TEMP "ffmpeg-linux-extract"
    if (Test-Path $extractDir) { Remove-Item $extractDir -Recurse -Force }
    New-Item -ItemType Directory -Path $extractDir | Out-Null

    # Use tar (available on Windows 10+)
    & tar -xf $tempFile -C $extractDir
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to extract Linux FFmpeg archive"
    }

    $ffmpegBin = Get-ChildItem $extractDir -Recurse -Filter "ffmpeg" | Where-Object { -not $_.PSIsContainer } | Select-Object -First 1
    if (-not $ffmpegBin) {
        throw "ffmpeg binary not found in downloaded archive"
    }

    Copy-Item $ffmpegBin.FullName $destPath -Force
    Remove-Item $extractDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $tempFile -Force -ErrorAction SilentlyContinue

    $actualSize = [math]::Round((Get-Item $destPath).Length / 1MB, 1)
    Write-Host "  [OK] Installed: $destPath ($actualSize MB)"
}

# ── Main ──
Write-Host "=== FileShift Pro: FFmpeg Sidecar Downloader ==="
Write-Host "Target directory: $BinariesDir"
Write-Host ""

if ($Platform -in @("windows", "all")) {
    Download-Windows
}

if ($Platform -in @("linux", "all")) {
    Download-Linux
}

Write-Host ""
Write-Host "=== Done! ==="
