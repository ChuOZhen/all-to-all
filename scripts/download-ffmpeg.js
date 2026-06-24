#!/usr/bin/env node
/**
 * Cross-platform wrapper to download real FFmpeg binaries for Tauri sidecar.
 * Detects the current platform and invokes the appropriate script.
 *
 * Usage:
 *   node scripts/download-ffmpeg.js
 */

const { spawn } = require("child_process");
const path = require("path");

const platform = process.platform;
const scriptsDir = path.join(__dirname);

let command;
let args;

if (platform === "win32") {
  command = "powershell";
  args = ["-ExecutionPolicy", "Bypass", "-File", path.join(scriptsDir, "download-ffmpeg.ps1")];
} else {
  command = "bash";
  args = [path.join(scriptsDir, "download-ffmpeg.sh")];
  if (platform === "darwin") {
    args.push("macos");
  } else if (platform === "linux") {
    args.push("linux");
  }
}

const child = spawn(command, args, { stdio: "inherit", shell: false });

child.on("error", (err) => {
  console.error(`Failed to start download script: ${err.message}`);
  process.exit(1);
});

child.on("close", (code) => {
  if (code !== 0) {
    console.error(`Download script exited with code ${code}`);
    process.exit(code);
  }
});
