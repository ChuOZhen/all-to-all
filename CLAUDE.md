# CLAUDE.md — FileShift Pro

> Agent development guide. Read this file in full before writing any code.
> Every decision must trace back to a rule here. When in doubt, ask.

---

## 0. Project Overview

**FileShift Pro** is a local-first, cross-platform desktop file conversion application.
Built with **Tauri (Rust) + React + TypeScript**, packaged for Windows / macOS / Linux.

Key principles:
- All conversions run **locally** — no data leaves the user's machine
- Open-source on GitHub (MIT License)
- Agent-driven development: this file is the single source of truth

---

## 1. Tech Stack

| Layer | Technology | Notes |
|-------|-----------|-------|
| Desktop shell | Tauri 2.x (Rust) | Window management, OS integration, file I/O |
| Frontend | React 18 + TypeScript | Strict mode enabled |
| Styling | Tailwind CSS 3 | Config frozen — see §6 Design Tokens |
| Build | Vite | Dev server + HMR |
| State | Zustand | Global app state only |
| Conversion (images) | `image` crate (Rust) | |
| Conversion (video/audio) | FFmpeg (sidecar binary) | Bundled via Tauri sidecar |
| Conversion (documents) | LibreOffice (sidecar) | Optional; graceful fallback if absent |
| Compression | `flate2`, `zip`, `tar` crates (Rust) | |
| Data serialization | `serde_json` | |
| Testing | Vitest (frontend) + `cargo test` (Rust) | |
| CI/CD | GitHub Actions | Auto-build all 3 platforms on release tag |

---

## 2. Repository Structure

```
fileshift-pro/
├── CLAUDE.md                  ← THIS FILE (agent source of truth)
├── README.md
├── LICENSE                    (MIT)
├── .github/
│   └── workflows/
│       ├── build.yml          (CI: lint + test on push)
│       └── release.yml        (CD: tauri-action on tag)
├── src-tauri/                 (Rust backend)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/          (Tauri IPC commands)
│   │   │   ├── mod.rs
│   │   │   ├── image.rs
│   │   │   ├── document.rs
│   │   │   ├── audio.rs
│   │   │   ├── video.rs
│   │   │   ├── archive.rs
│   │   │   ├── data.rs
│   │   │   └── font.rs
│   │   ├── converters/        (pure conversion logic)
│   │   │   ├── mod.rs
│   │   │   ├── image.rs
│   │   │   ├── document.rs
│   │   │   ├── audio.rs
│   │   │   ├── video.rs
│   │   │   ├── archive.rs
│   │   │   ├── data.rs
│   │   │   └── font.rs
│   │   └── utils/
│   │       ├── mod.rs
│   │       ├── file.rs        (path helpers, temp dir management)
│   │       └── progress.rs    (progress event emitter)
│   └── binaries/              (FFmpeg + LibreOffice sidecars)
│       └── .gitkeep
└── src/                       (React frontend)
    ├── main.tsx
    ├── App.tsx
    ├── index.css
    ├── components/
    │   ├── layout/
    │   │   ├── SideNav.tsx
    │   │   ├── TopBar.tsx
    │   │   └── BottomNav.tsx   (mobile)
    │   ├── converter/
    │   │   ├── DropZone.tsx
    │   │   ├── FileQueue.tsx
    │   │   ├── FileRow.tsx
    │   │   └── GlobalControls.tsx
    │   ├── history/
    │   │   └── HistoryList.tsx
    │   ├── settings/
    │   │   └── SettingsPanel.tsx
    │   └── ui/                (reusable primitives)
    │       ├── Button.tsx
    │       ├── Select.tsx
    │       ├── Badge.tsx
    │       └── ProgressBar.tsx
    ├── stores/
    │   ├── fileQueueStore.ts
    │   ├── historyStore.ts
    │   └── settingsStore.ts
    ├── hooks/
    │   ├── useConversion.ts
    │   └── useDropZone.ts
    ├── lib/
    │   ├── tauri.ts           (typed invoke wrappers)
    │   ├── formats.ts         (format registry — see §4)
    │   └── utils.ts
    └── types/
        └── index.ts
```

---

## 3. Three-Tier Decision Priority

When any implementation question arises, resolve it in this order:

```
1. SAFETY & CORRECTNESS
   - Never expose OS paths to the renderer unnecessarily
   - Validate all file types server-side (Rust), never trust frontend mime
   - Sandbox temp files; clean up on app exit

2. USER EXPERIENCE
   - Progress must be reported; no silent blocking operations
   - Errors must be human-readable, actionable
   - Conversions must not block the UI thread

3. CODE QUALITY
   - Prefer explicit over clever
   - Each converter module is independently testable
   - No shared mutable state between converter modules
```

---

## 4. Format Registry (formats.ts)

This is the canonical list of supported conversions.
**Implement in phases.** Phase gates are marked `[P1]`, `[P2]`, `[P3]`. Items marked `Deferred` are out of scope for v1.0 and may be reconsidered in future releases.

### 📄 Document

| From | To | Engine | Phase |
|------|----|--------|-------|
| PDF | DOCX | LibreOffice | Deferred |
| PDF | XLSX | LibreOffice | Deferred |
| PDF | PPTX | LibreOffice | Deferred |
| PDF | Markdown | custom Rust parser | Deferred |
| PDF | TXT | pdfium / LibreOffice | Deferred |
| DOCX | PDF | LibreOffice | Deferred |
| DOCX | Markdown | mammoth (JS) | Deferred |
| DOCX | HTML | mammoth (JS) | Deferred |
| Markdown | HTML | pulldown-cmark (Rust) | P1 |
| Markdown | PDF | pulldown-cmark + wkhtmltopdf | Deferred |
| HTML | PDF | wkhtmltopdf sidecar | Deferred |
| TXT | PDF | custom Rust | P1 |

### 🖼️ Image

| From | To | Engine | Phase |
|------|----|--------|-------|
| JPG/PNG/WebP/BMP/TIFF/GIF ↔ any | `image` crate (Rust) | P1 |
| AVIF ↔ any | `image` crate with system decoder | Deferred |
| SVG → PNG/JPG | `resvg` crate | P1 |
| PNG/JPG → SVG | not supported (raster→vector is out of scope) | — |
| HEIC → JPG/PNG | `libheif-rs` | Deferred |
| Multiple images → PDF | `printpdf` crate | P1 |
| Image compression (quality param) | `image` crate | P1 |

### 🎵 Audio

| From | To | Engine | Phase |
|------|----|--------|-------|
| MP3/WAV/FLAC/AAC/OGG/M4A/OPUS ↔ any | FFmpeg sidecar | P2 |
| Video → Audio extract | FFmpeg sidecar | P2 |
| Bitrate adjustment | FFmpeg sidecar | P2 |

### 🎬 Video

| From | To | Engine | Phase |
|------|----|--------|-------|
| MP4/MKV/AVI/MOV/WebM ↔ any | FFmpeg sidecar | Deferred |
| Video → GIF | FFmpeg sidecar | P2 |
| Video → image sequence | FFmpeg sidecar | Deferred |
| Video compression | FFmpeg sidecar | Deferred |

### 📦 Archive

| From | To | Engine | Phase |
|------|----|--------|-------|
| ZIP/TAR/GZ/TAR.GZ/7Z → extract | Rust crates | Deferred |
| Files → ZIP | `zip` crate | P1 |
| Files → TAR.GZ | `flate2` + `tar` | P1 |
| ZIP ↔ TAR.GZ | via extract + repack | Deferred |

### 💻 Data / Code

| From | To | Engine | Phase |
|------|----|--------|-------|
| JSON ↔ CSV | `serde` + `csv` crate | P1 |
| JSON ↔ YAML | `serde_yaml` | P1 |
| JSON ↔ TOML | `toml` crate | P1 |
| JSON ↔ XML | `quick-xml` | P1 |
| JSON format / minify | `serde_json` | P1 |
| CSV ↔ XLSX | `calamine` + `xlsxwriter` | Deferred |
| Base64 encode/decode | std Rust | P1 |

### 🔤 Font

| From | To | Engine | Phase |
|------|----|--------|-------|
| TTF ↔ OTF | `fonttools` via sidecar | Deferred |
| TTF/OTF → WOFF/WOFF2 | `woff2` crate | Deferred |

---

## 5. IPC Command Contract

All frontend ↔ backend communication via typed Tauri commands.

### Standard command signature (Rust)

```rust
#[tauri::command]
async fn convert_file(
    app: AppHandle,
    input_path: String,
    output_path: String,
    options: ConvertOptions,
) -> Result<ConvertResult, ConvertError>
```

### ConvertOptions (shared type)

```typescript
interface ConvertOptions {
  targetFormat: string;       // e.g. "png", "docx"
  quality?: number;           // 1–100, format-dependent
  extraParams?: Record<string, string>;
}
```

### Progress events (Tauri emit)

```typescript
// Backend emits, frontend listens
interface ProgressEvent {
  jobId: string;
  percent: number;   // 0–100
  stage: string;     // human-readable current step
}
// Event name: "conversion-progress"
```

### ConvertError codes

| Code | Meaning |
|------|---------|
| `UNSUPPORTED_FORMAT` | Conversion pair not in registry |
| `FILE_TOO_LARGE` | Exceeds 500 MB limit |
| `ENGINE_MISSING` | Required sidecar not found |
| `IO_ERROR` | Generic read/write failure |
| `CONVERSION_FAILED` | Engine returned non-zero |

---

## 6. Design Tokens (DO NOT modify without approval)

The UI design is derived from the approved prototype. Token values are frozen.

```
Primary:         #0047c9
Primary Container: #005cff
Secondary:       #505f76
Background:      #faf8ff
Surface:         #faf8ff
On-Surface:      #131b2e
Error:           #ba1a1a
Outline Variant: #c3c5d9

Font Display:    Geist (700)
Font Body:       Geist (400)
Font Code:       JetBrains Mono (500)

Border Radius:   4px (default), 8px (lg), 12px (xl)
```

### UI Component Rules

- **DropZone**: dashed `border-primary`, min-height 240px, icon 48px, hover scale effect
- **FileRow**: monospace filename, status badge, format selector, delete button
- **Badge states**: Ready (neutral), Converting % (primary), Completed (green), Error (red)
- **GlobalControls**: sticky footer, Global Target selector + Convert All CTA
- **SideNav**: 256px fixed, collapsible on mobile → BottomNav
- **Animations**: `transition-all` 200ms ease; remove row with opacity+translateX fade
- **Dark mode**: class-based (`dark:`), respect `prefers-color-scheme` on first launch

---

## 7. File Queue State Machine

```
IDLE → QUEUED → CONVERTING → COMPLETED
                           ↘ ERROR → QUEUED (retry)
QUEUED → REMOVED (user delete)
CONVERTING → CANCELLED (user cancel)
```

State lives in `fileQueueStore.ts` (Zustand). Each file is a `QueueItem`:

```typescript
interface QueueItem {
  id: string;           // uuid
  name: string;
  size: number;         // bytes
  inputPath: string;
  outputPath?: string;
  targetFormat: string;
  status: 'queued' | 'converting' | 'completed' | 'error' | 'cancelled';
  progress: number;     // 0–100
  error?: string;
  createdAt: number;
}
```

---

## 8. Conversion Pipeline Rules

1. **Validate first**: check format support → file size → file integrity before starting
2. **Temp files**: write to OS temp dir, copy to output on success, always clean up
3. **One job at a time** per file; global queue may run **up to 3 concurrent** conversions
4. **Progress events**: emit every 5% minimum; if engine doesn't support progress, emit 0% → 100%
5. **Cancellation**: SIGTERM to sidecar process; clean up temp immediately
6. **Output path**: default = same directory as input, suffixed with format; user can override in Settings

---

## 9. Settings (persisted via Tauri store plugin)

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `outputDir` | `string \| null` | `null` (same as input) | Override output directory |
| `maxConcurrent` | `number` | `3` | Max parallel conversions |
| `maxFileSizeMb` | `number` | `500` | File size limit |
| `theme` | `'light' \| 'dark' \| 'system'` | `'system'` | Color scheme |
| `historyLimit` | `number` | `100` | Max conversion history entries |
| `defaultQuality` | `number` | `85` | Default quality for lossy formats |

---

## 10. History

- Stored locally via Tauri store plugin (`history.json`)
- Each entry: `{ id, inputName, outputName, targetFormat, sizeBytes, durationMs, timestamp, status }`
- Capped at `settings.historyLimit` entries (FIFO eviction)
- History page shows sortable table; supports "Re-convert" and "Reveal in Finder/Explorer" actions

---

## 11. Phase Gating

### Phase 1 — MVP (implement first)
- [x] Tauri project scaffolding
- [x] Drag & drop zone + file queue UI
- [x] Image conversion (all raster formats via `image` crate)
- [x] SVG → PNG/JPG
- [x] TXT → PDF
- [x] Markdown ↔ HTML
- [x] JSON ↔ CSV / YAML / TOML / XML
- [x] Files → ZIP / TAR.GZ
- [x] Multiple images → PDF
- [x] Base64 encode/decode
- [x] Settings panel (basic)
- [x] History page (basic)
- [x] GitHub Actions CI

### Phase 2 — Core Power ✅
- [x] FFmpeg sidecar: audio conversions + video → GIF
- [x] Real FFmpeg binary deployment (Windows x64 + Linux x64)
- [x] Download scripts (`scripts/download-ffmpeg.ps1`, `.sh`, `create-placeholders.sh`)
- [x] E2E conversion tests (`src-tauri/tests/audio_e2e.rs`, 4 tests, `#[ignore]`)

### Phase 2 已移除 / 延期（Deferred / Out of Scope for v1.0）
以下功能在当前 v1.0 版本中不再推进，已实现的文档/图片/数据/归档能力已满足发布要求；
后续版本如需 PDF↔Office、HEIC、XLSX、归档解压、CD 等能力再行评估：

- [ ] ~~LibreOffice sidecar: document conversions (PDF↔DOCX/XLSX/PPTX)~~ — 当前 TXT→PDF / MD↔HTML 已覆盖 v1.0 文档需求
- [ ] ~~HEIC support~~ — 需要系统依赖 `libheif`，延期
- [ ] ~~CSV ↔ XLSX~~ — 需要 `calamine` / `xlsxwriter`，延期
- [ ] ~~Archive re-packing / extraction~~ — 已实现 ZIP/TAR.GZ 创建，解压/重新打包延期
- [x] Dark mode — 已实现
- [ ] ~~GitHub Actions CD (release builds)~~ — 仅 CI 已满足当前需求，CD 延期

### Phase 3 — Future Roadmap（v2.0+）
以下功能为远期规划，不在 v1.0 范围：

- [ ] Full video conversion suite
- [ ] Font conversion
- [ ] PDF → Markdown
- [ ] Video → image sequence
- [ ] Auto-update (Tauri updater plugin)

---

## 12. GitHub & Open Source

- **License**: MIT
- **Branch strategy**: `main` (stable) ← `dev` ← feature branches
- **Commit convention**: Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`)
- **Release tags**: `v0.1.0`, `v0.2.0` etc. — triggers CD pipeline
- **README must include**: install instructions, supported formats table, build-from-source guide, contributing guide

---

## 13. Code Quality Rules

- **No `unwrap()` in production Rust code** — use `?` operator or explicit error handling
- **All Tauri commands must return `Result<T, ConvertError>`**
- **React components**: functional only, no class components
- **No `any` in TypeScript** — strict mode enforced
- **Each converter module** must have at least one unit test covering happy path + error path
- **File size**: no single file >400 lines; split if exceeded
- **Comments**: explain *why*, not *what*

---

## 14. Agent Workflow Instructions

When implementing a feature:

1. **Read this file first** — confirm which phase the feature belongs to
2. **Check the format registry** (§4) — confirm engine and format pair
3. **Implement Rust converter** in `src-tauri/src/converters/<module>.rs`
4. **Expose Tauri command** in `src-tauri/src/commands/<module>.rs`
5. **Add typed invoke wrapper** in `src/lib/tauri.ts`
6. **Update format registry** in `src/lib/formats.ts`
7. **Wire to UI** — FileRow format selector reads from registry dynamically
8. **Write tests** — at minimum: success case + unsupported format error
9. **Update README** supported formats table

Do not skip steps. Do not implement Phase 2+ features before Phase 1 is complete.

---

## 15. MVP Acceptance Criteria

Phase 1 is complete when **all** of the following pass:

- [x] User can drag & drop files onto the DropZone
- [x] File queue displays name, size, status, format selector
- [x] Image conversion (JPG↔PNG↔WebP) completes with correct output
- [x] Progress bar updates during conversion
- [x] Completed item shows Download button; file is accessible
- [x] Error state shown with readable message on failure
- [x] Settings panel saves and persists across app restarts
- [x] History shows last 10 conversions
- [x] App runs on Windows 10+ / macOS 12+ / Ubuntu 22.04+
- [x] `cargo test` passes with 0 failures
- [x] `vitest` passes with 0 failures
- [x] `cargo tauri build` produces platform installer (MSI + NSIS on Windows)
- [x] E2E conversion (MP3→WAV, MP4→GIF) verified with bundled FFmpeg sidecar

- Phase 13 — 全量 Bug 修复（源码审查结论）

## 本轮目标

对源码进行了完整静态审查，发现 **9 个问题**，分属 🔴 严重 / 🟡 中等 / 🟢 轻微三级。
本轮全部修复，不新增功能。

---

## 问题清单与修复说明

---

### 🔴 BUG-01｜`document.rs` — `wrap_text` 字节切片导致 Unicode panic

**文件**：`src-tauri/src/converters/document.rs`  
**位置**：`wrap_text` 函数，约第 200~210 行  
**问题**：
```rust
result.push(paragraph[start..end].to_string()); // ❌ 字节索引切片
```
`paragraph` 是 `&str`，`start..end` 是按字节计算的。当文件包含中文、日文、emoji 等多字节字符时，如果切割点落在字符内部，会触发 **runtime panic**（`byte index X is not a char boundary`），导致整个后端进程崩溃。

**修复方案**：改为按字符索引迭代，使用 `char_indices` 安全切割：

```rust
fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut result = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            result.push(String::new());
            continue;
        }
        // 收集字符边界索引，避免多字节字符被截断
        let char_indices: Vec<(usize, char)> = paragraph.char_indices().collect();
        let total_chars = char_indices.len();
        let mut start_char = 0;
        while start_char < total_chars {
            let end_char = (start_char + max_chars).min(total_chars);
            // 获取安全的字节边界
            let byte_start = char_indices[start_char].0;
            let byte_end = if end_char < total_chars {
                char_indices[end_char].0
            } else {
                paragraph.len()
            };
            result.push(paragraph[byte_start..byte_end].to_string());
            start_char = end_char;
        }
    }
    result
}
```

同时在测试块中增加一个 Unicode 测试用例：
```rust
#[test]
fn test_wrap_text_unicode_safe() {
    let text = "你好世界，这是一段中文测试文字，包含emoji🎉和日文ひらがな。";
    let lines = wrap_text(text, 5); // 每5个字符一行
    // 验证所有行都是合法 UTF-8（不应 panic）
    for line in &lines {
        assert!(std::str::from_utf8(line.as_bytes()).is_ok());
    }
}
```

---

### 🔴 BUG-02｜`archive.rs` — 临时文件命名可能与最终目标路径冲突

**文件**：`src-tauri/src/converters/archive.rs`  
**位置**：第 76 行  
**问题**：
```rust
let temp_path = output_path.with_extension(format!("tmp_{}", std::process::id()));
```
如果 `output_path` 本身没有扩展名（如 `archive.tar.gz` 中 `.gz` 被误识为完整扩展名），`with_extension` 会替换掉 `.gz` 部分，导致临时文件名不唯一，且可能与已有文件冲突。

**修复方案**：使用 OS temp 目录 + UUID 生成，不依赖 `with_extension`：

```rust
use std::time::{SystemTime, UNIX_EPOCH};

// 在函数内替换第76行
let ts = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .subsec_nanos();
let temp_name = format!("fileshift_archive_{}_{}.tmp", std::process::id(), ts);
let temp_path = std::env::temp_dir().join(temp_name);
```

同时在函数末尾确保 temp 文件在失败路径上也被清理（已有部分清理逻辑，确认覆盖所有路径）。

---

### 🔴 BUG-03｜`useConversion.ts` — Windows 输出路径使用硬编码 `/` 分隔符

**文件**：`src/hooks/useConversion.ts`  
**位置**：第 115~116 行、第 198~200 行（两处相同模式）

**问题**：
```typescript
// ❌ Windows 路径使用 \ ，这里硬编码 / 会产生错误路径
const outputPath = outputDir
  ? `${outputDir}/${outputName}`
  : queued[0].inputPath.replace(/[/\\][^/\\]+$/, "") + "/" + outputName;
```
在 Windows 上，`outputDir` 和 `inputPath` 均使用 `\` 分隔符，与 `/` 拼接后形成混合路径（如 `C:\Users\foo/archive.zip`），Rust 后端可能无法正确解析。

**修复方案**：抽取一个跨平台路径拼接辅助函数，替换全部两处：

```typescript
// 在文件顶部添加辅助函数
function joinPath(dir: string, filename: string): string {
  // 检测路径使用的分隔符（Windows 使用 \，Unix 使用 /）
  const sep = dir.includes("\\") ? "\\" : "/";
  const normalized = dir.replace(/[/\\]$/, ""); // 去掉末尾分隔符
  return `${normalized}${sep}${filename}`;
}

function getInputDir(inputPath: string): string {
  // 获取输入文件所在目录，兼容 / 和 \
  return inputPath.replace(/[/\\][^/\\]+$/, "");
}
```

然后将两处拼接替换为：
```typescript
const outputPath = outputDir
  ? joinPath(outputDir, outputName)
  : joinPath(getInputDir(queued[0].inputPath), outputName);
```

---

### 🟡 BUG-04｜`useConversion.ts` — `convertSingle` 输出路径仅替换最后一个扩展名，多点文件名截断错误

**文件**：`src/hooks/useConversion.ts`  
**位置**：第 43 行、第 68 行

**问题**：
```typescript
// ❌ 对于 report.2024.pdf，正则 /\.[^.]+$/ 只去掉 .pdf，
// 结果正确；但对于 archive.tar.gz，会得到 archive.tar.mp3 —— 预期是 archive.mp3
const outputPath = item.inputPath.replace(/\.[^.]+$/, "") + "." + item.targetFormat.toLowerCase();
```
此外，在 browser dev mode（第 43 行）中，`outputPath.split("/").pop()` 未处理 Windows `\` 分隔符。

**修复方案**：

```typescript
function buildOutputPath(inputPath: string, targetFormat: string): string {
  // 去掉所有扩展名（处理 .tar.gz 等复合扩展名）
  const sep = inputPath.includes("\\") ? "\\" : "/";
  const parts = inputPath.split(/[/\\]/);
  const filename = parts[parts.length - 1] ?? "";
  // 只去掉最后一个扩展名（保持 report.2024 → report.2024.mp3 的语义）
  const stem = filename.includes(".") ? filename.substring(0, filename.lastIndexOf(".")) : filename;
  const dir = parts.slice(0, -1).join(sep);
  return dir ? `${dir}${sep}${stem}.${targetFormat.toLowerCase()}` : `${stem}.${targetFormat.toLowerCase()}`;
}
```

替换两处 `item.inputPath.replace(...)` 的调用：
```typescript
const outputPath = buildOutputPath(item.inputPath, item.targetFormat);
```

---

### 🟡 BUG-05｜`DropZone.tsx` — 在浏览器 dev mode 下点击后 dialog 导入失败无任何提示

**文件**：`src/components/converter/DropZone.tsx`  
**位置**：`handleClick` 函数

**问题**：
```typescript
const handleClick = async () => {
  try {
    const { open } = await import("@tauri-apps/plugin-dialog"); // ❌ 在浏览器中失败但被 catch 吞掉
    ...
  } catch (err) {
    console.error("Failed to open file dialog:", err); // 只打 console，用户看不到任何反馈
  }
};
```
在浏览器 dev mode 下，用户点击 DropZone 什么都不会发生（dialog import 静默失败），体验差。

**修复方案**：在非 Tauri 环境下使用 `<input type="file">` 作为 fallback：

```typescript
import { isTauri, getFileInfo } from "../../lib/tauri";

const handleClick = async () => {
  if (!isTauri()) {
    // 浏览器 dev mode：使用原生 file input
    const input = document.createElement("input");
    input.type = "file";
    input.multiple = true;
    input.onchange = () => {
      if (!input.files) return;
      const files = Array.from(input.files).map((f) => ({
        name: f.name,
        size: f.size,
        path: (f as File & { path?: string }).path ?? f.name,
      }));
      addFiles(files, "PNG");
    };
    input.click();
    return;
  }

  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({ multiple: true, directory: false });
    if (!selected || selected.length === 0) return;
    const files = await Promise.all(
      selected.map(async (path) => {
        try {
          const info = await getFileInfo(path);
          return { name: info.name, size: info.size, path: info.path };
        } catch {
          const parts = path.split(/[/\\]/);
          return { name: parts[parts.length - 1] || path, size: 0, path };
        }
      })
    );
    addFiles(files, "PNG");
  } catch (err) {
    console.error("Failed to open file dialog:", err);
  }
};
```

---

### 🟡 BUG-06｜`useConversion.ts` — `onConversionProgress` 监听器在转换失败时未被注销

**文件**：`src/hooks/useConversion.ts`  
**位置**：`convertSingle` 函数的 `catch` 块

**问题**：
```typescript
const unlisten = await onConversionProgress(...);
// ...
} catch (err) {
  updateStatus(item.id, "error", { error: ... });
  // ❌ unlisten() 未被调用 → 事件监听器泄漏
}
```
每次转换失败都会留下一个永不注销的监听器，长期使用后导致内存泄漏和重复事件触发。

**修复方案**：使用 `try/finally` 确保始终调用 `unlisten`：

```typescript
const unlisten = await onConversionProgress((event) => {
  if (event.jobId === item.id) {
    updateProgress(item.id, event.percent);
  }
});

try {
  // ... 转换逻辑 ...
  updateStatus(item.id, "completed", { progress: 100, outputPath: result.outputPath });
  addEntry({ ... });
} catch (err) {
  updateStatus(item.id, "error", {
    error: err instanceof Error ? err.message : "Conversion failed",
  });
} finally {
  unlisten(); // ✅ 无论成功失败都注销
}
```

同样修复 `convertAll` 中 archive 和 images-to-PDF 路径的 `unlisten` 调用（确认这两处 `catch` 块中也有 `unlisten()`）。

---

### 🟡 BUG-07｜`capabilities/default.json` — 缺少 `shell:allow-execute` 权限，FFmpeg sidecar 在生产包中无法执行

**文件**：`src-tauri/capabilities/default.json`

**问题**：当前权限列表包含 `shell:allow-spawn` 和 `shell:allow-open`，但 Tauri 2 的 sidecar 通过 `shell` 插件执行时还需要 `shell:allow-execute`（对应 `ShellExt::sidecar()`）。在 dev 模式下权限检查较宽松，但生产包中此缺失会导致 FFmpeg 调用被拒绝，返回 `ENGINE_MISSING` 错误。

**修复方案**：在 `permissions` 数组中添加：
```json
"shell:allow-execute"
```

完整修复后的 `permissions` 数组：
```json
"permissions": [
  "core:default",
  "store:allow-get",
  "store:allow-set",
  "store:allow-save",
  "store:allow-load",
  "store:allow-clear",
  "store:allow-has",
  "store:allow-delete",
  "shell:allow-open",
  "shell:allow-spawn",
  "shell:allow-execute",
  "dialog:allow-open",
  "opener:allow-open-path"
]
```

---

### 🟢 BUG-08｜`build.yml` — CI `build-tauri` job 缺少 FFmpeg 下载步骤

**文件**：`.github/workflows/build.yml`

**问题**：`build-tauri` job 执行 `npx tauri build`，但没有下载 FFmpeg sidecar，导致构建出的包缺少 FFmpeg 二进制（或构建直接失败）。`release.yml` 已有此步骤，但 CI 中缺失。

**修复方案**：在 `Build Tauri app` 步骤前添加 FFmpeg 下载：
```yaml
- name: Download placeholder FFmpeg binary (CI)
  run: node scripts/download-ffmpeg.js --ci-placeholder
  # 说明：CI build 使用占位符验证打包流程；
  # 真实二进制仅在 release.yml 中下载。
```

如果 `download-ffmpeg.js` 不支持 `--ci-placeholder` 参数，则添加：
```yaml
- name: Create placeholder FFmpeg for CI build
  run: |
    mkdir -p src-tauri/binaries
    # Linux CI 环境：创建占位符（真实 FFmpeg 在 release 流程中下载）
    echo "#!/bin/sh" > src-tauri/binaries/ffmpeg-x86_64-unknown-linux-gnu
    chmod +x src-tauri/binaries/ffmpeg-x86_64-unknown-linux-gnu
```

---

### 🟢 BUG-09｜`fileQueueStore.ts` — `addFiles` 默认 format 硬编码为 `"PNG"`，与实际文件类型不符

**文件**：`src/stores/fileQueueStore.ts` 和 `src/components/converter/DropZone.tsx`

**问题**：
```typescript
// fileQueueStore.ts
addFiles: (files, defaultFormat = "PNG") => { ... }

// DropZone.tsx
addFiles(files, "PNG"); // 所有文件默认 PNG，包括 MP3、JSON 等
```
用户拖入一个 `audio.mp3`，队列中默认目标格式是 `PNG`，这是错误的。用户必须手动切换。

**修复方案**：在 `fileQueueStore.ts` 的 `addFiles` 方法中，根据每个文件的类型自动推断默认目标格式：

```typescript
import { getTargetFormatsForFile } from "../lib/formats";

addFiles: (files, defaultFormat) => {
  const newItems: QueueItem[] = files.map((file) => {
    // 自动推断：使用该文件类型的第一个可用目标格式
    // 如果调用方指定了 defaultFormat（如全局目标），则使用指定的
    const formats = getTargetFormatsForFile(file.name);
    const autoFormat = defaultFormat ?? formats[0] ?? "PNG";
    return {
      id: generateId(),
      name: file.name,
      size: file.size,
      inputPath: file.path ?? file.name,
      targetFormat: autoFormat,
      status: "queued" as QueueItemStatus,
      progress: 0,
      createdAt: Date.now(),
    };
  });
  set((state) => ({ items: [...state.items, ...newItems] }));
},
```

在 `DropZone.tsx` 中，移除硬编码的 `"PNG"`，改为不传（让 store 自动推断）：
```typescript
addFiles(files); // 不传 defaultFormat，让 store 根据文件类型自动推断
```

---

## 修改文件汇总

| 文件 | 修改内容 |
|------|---------|
| `src-tauri/src/converters/document.rs` | BUG-01：修复 `wrap_text` Unicode 字节切片 + 新增测试 |
| `src-tauri/src/converters/archive.rs` | BUG-02：修复临时文件命名 |
| `src/hooks/useConversion.ts` | BUG-03：跨平台路径分隔符 + BUG-04：多点扩展名 + BUG-06：unlisten 泄漏 |
| `src/components/converter/DropZone.tsx` | BUG-05：浏览器 fallback file input + BUG-09：移除硬编码 PNG |
| `src-tauri/capabilities/default.json` | BUG-07：添加 `shell:allow-execute` |
| `.github/workflows/build.yml` | BUG-08：CI build 添加 FFmpeg 占位符步骤 |
| `src/stores/fileQueueStore.ts` | BUG-09：addFiles 自动推断默认格式 |

---

## 验收标准

- [ ] `cargo test` 全部通过，包含新增的 `test_wrap_text_unicode_safe` 测试
- [ ] `npx tsc --noEmit` 无错误
- [ ] `npx vitest run` 全部通过
- [ ] `cargo check` 无 warning
- [ ] 在源码中搜索 `.unwrap()` 确认无新增生产代码中的 unwrap（测试块除外）
- [ ] 在源码中搜索 `: any` 确认无 TypeScript any 引入
- [ ] 所有修改文件行数均未超过 400 行
- [ ] `capabilities/default.json` 包含 `shell:allow-execute`
- [ ] `useConversion.ts` 的三处 unlisten 调用均在 `finally` 块中

## 注意事项

- BUG-01 是最高优先级，含中文的 TXT 文件必须能正确转 PDF
- BUG-07 不修复则生产包 FFmpeg 功能完全不可用，必须修复
- BUG-03 + BUG-04 在 macOS/Linux 上不易复现，但 Windows 用户会100%遇到
- BUG-09 改动后记得同步更新 `fileQueueStore.test.ts` 中相关测试的断言
- 不要修改 `CLAUDE.md`，不要引入 Phase 3 功能
- Phase 13 — 全量 Bug 修复（源码审查结论）

## 本轮目标

对源码进行了完整静态审查，发现 **9 个问题**，分属 🔴 严重 / 🟡 中等 / 🟢 轻微三级。
本轮全部修复，不新增功能。

---

## 问题清单与修复说明

---

### 🔴 BUG-01｜`document.rs` — `wrap_text` 字节切片导致 Unicode panic

**文件**：`src-tauri/src/converters/document.rs`  
**位置**：`wrap_text` 函数，约第 200~210 行  
**问题**：
```rust
result.push(paragraph[start..end].to_string()); // ❌ 字节索引切片
```
`paragraph` 是 `&str`，`start..end` 是按字节计算的。当文件包含中文、日文、emoji 等多字节字符时，如果切割点落在字符内部，会触发 **runtime panic**（`byte index X is not a char boundary`），导致整个后端进程崩溃。

**修复方案**：改为按字符索引迭代，使用 `char_indices` 安全切割：

```rust
fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut result = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            result.push(String::new());
            continue;
        }
        // 收集字符边界索引，避免多字节字符被截断
        let char_indices: Vec<(usize, char)> = paragraph.char_indices().collect();
        let total_chars = char_indices.len();
        let mut start_char = 0;
        while start_char < total_chars {
            let end_char = (start_char + max_chars).min(total_chars);
            // 获取安全的字节边界
            let byte_start = char_indices[start_char].0;
            let byte_end = if end_char < total_chars {
                char_indices[end_char].0
            } else {
                paragraph.len()
            };
            result.push(paragraph[byte_start..byte_end].to_string());
            start_char = end_char;
        }
    }
    result
}
```

同时在测试块中增加一个 Unicode 测试用例：
```rust
#[test]
fn test_wrap_text_unicode_safe() {
    let text = "你好世界，这是一段中文测试文字，包含emoji🎉和日文ひらがな。";
    let lines = wrap_text(text, 5); // 每5个字符一行
    // 验证所有行都是合法 UTF-8（不应 panic）
    for line in &lines {
        assert!(std::str::from_utf8(line.as_bytes()).is_ok());
    }
}
```

---

### 🔴 BUG-02｜`archive.rs` — 临时文件命名可能与最终目标路径冲突

**文件**：`src-tauri/src/converters/archive.rs`  
**位置**：第 76 行  
**问题**：
```rust
let temp_path = output_path.with_extension(format!("tmp_{}", std::process::id()));
```
如果 `output_path` 本身没有扩展名（如 `archive.tar.gz` 中 `.gz` 被误识为完整扩展名），`with_extension` 会替换掉 `.gz` 部分，导致临时文件名不唯一，且可能与已有文件冲突。

**修复方案**：使用 OS temp 目录 + UUID 生成，不依赖 `with_extension`：

```rust
use std::time::{SystemTime, UNIX_EPOCH};

// 在函数内替换第76行
let ts = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .subsec_nanos();
let temp_name = format!("fileshift_archive_{}_{}.tmp", std::process::id(), ts);
let temp_path = std::env::temp_dir().join(temp_name);
```

同时在函数末尾确保 temp 文件在失败路径上也被清理（已有部分清理逻辑，确认覆盖所有路径）。

---

### 🔴 BUG-03｜`useConversion.ts` — Windows 输出路径使用硬编码 `/` 分隔符

**文件**：`src/hooks/useConversion.ts`  
**位置**：第 115~116 行、第 198~200 行（两处相同模式）

**问题**：
```typescript
// ❌ Windows 路径使用 \ ，这里硬编码 / 会产生错误路径
const outputPath = outputDir
  ? `${outputDir}/${outputName}`
  : queued[0].inputPath.replace(/[/\\][^/\\]+$/, "") + "/" + outputName;
```
在 Windows 上，`outputDir` 和 `inputPath` 均使用 `\` 分隔符，与 `/` 拼接后形成混合路径（如 `C:\Users\foo/archive.zip`），Rust 后端可能无法正确解析。

**修复方案**：抽取一个跨平台路径拼接辅助函数，替换全部两处：

```typescript
// 在文件顶部添加辅助函数
function joinPath(dir: string, filename: string): string {
  // 检测路径使用的分隔符（Windows 使用 \，Unix 使用 /）
  const sep = dir.includes("\\") ? "\\" : "/";
  const normalized = dir.replace(/[/\\]$/, ""); // 去掉末尾分隔符
  return `${normalized}${sep}${filename}`;
}

function getInputDir(inputPath: string): string {
  // 获取输入文件所在目录，兼容 / 和 \
  return inputPath.replace(/[/\\][^/\\]+$/, "");
}
```

然后将两处拼接替换为：
```typescript
const outputPath = outputDir
  ? joinPath(outputDir, outputName)
  : joinPath(getInputDir(queued[0].inputPath), outputName);
```

---

### 🟡 BUG-04｜`useConversion.ts` — `convertSingle` 输出路径仅替换最后一个扩展名，多点文件名截断错误

**文件**：`src/hooks/useConversion.ts`  
**位置**：第 43 行、第 68 行

**问题**：
```typescript
// ❌ 对于 report.2024.pdf，正则 /\.[^.]+$/ 只去掉 .pdf，
// 结果正确；但对于 archive.tar.gz，会得到 archive.tar.mp3 —— 预期是 archive.mp3
const outputPath = item.inputPath.replace(/\.[^.]+$/, "") + "." + item.targetFormat.toLowerCase();
```
此外，在 browser dev mode（第 43 行）中，`outputPath.split("/").pop()` 未处理 Windows `\` 分隔符。

**修复方案**：

```typescript
function buildOutputPath(inputPath: string, targetFormat: string): string {
  // 去掉所有扩展名（处理 .tar.gz 等复合扩展名）
  const sep = inputPath.includes("\\") ? "\\" : "/";
  const parts = inputPath.split(/[/\\]/);
  const filename = parts[parts.length - 1] ?? "";
  // 只去掉最后一个扩展名（保持 report.2024 → report.2024.mp3 的语义）
  const stem = filename.includes(".") ? filename.substring(0, filename.lastIndexOf(".")) : filename;
  const dir = parts.slice(0, -1).join(sep);
  return dir ? `${dir}${sep}${stem}.${targetFormat.toLowerCase()}` : `${stem}.${targetFormat.toLowerCase()}`;
}
```

替换两处 `item.inputPath.replace(...)` 的调用：
```typescript
const outputPath = buildOutputPath(item.inputPath, item.targetFormat);
```

---

### 🟡 BUG-05｜`DropZone.tsx` — 在浏览器 dev mode 下点击后 dialog 导入失败无任何提示

**文件**：`src/components/converter/DropZone.tsx`  
**位置**：`handleClick` 函数

**问题**：
```typescript
const handleClick = async () => {
  try {
    const { open } = await import("@tauri-apps/plugin-dialog"); // ❌ 在浏览器中失败但被 catch 吞掉
    ...
  } catch (err) {
    console.error("Failed to open file dialog:", err); // 只打 console，用户看不到任何反馈
  }
};
```
在浏览器 dev mode 下，用户点击 DropZone 什么都不会发生（dialog import 静默失败），体验差。

**修复方案**：在非 Tauri 环境下使用 `<input type="file">` 作为 fallback：

```typescript
import { isTauri, getFileInfo } from "../../lib/tauri";

const handleClick = async () => {
  if (!isTauri()) {
    // 浏览器 dev mode：使用原生 file input
    const input = document.createElement("input");
    input.type = "file";
    input.multiple = true;
    input.onchange = () => {
      if (!input.files) return;
      const files = Array.from(input.files).map((f) => ({
        name: f.name,
        size: f.size,
        path: (f as File & { path?: string }).path ?? f.name,
      }));
      addFiles(files, "PNG");
    };
    input.click();
    return;
  }

  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({ multiple: true, directory: false });
    if (!selected || selected.length === 0) return;
    const files = await Promise.all(
      selected.map(async (path) => {
        try {
          const info = await getFileInfo(path);
          return { name: info.name, size: info.size, path: info.path };
        } catch {
          const parts = path.split(/[/\\]/);
          return { name: parts[parts.length - 1] || path, size: 0, path };
        }
      })
    );
    addFiles(files, "PNG");
  } catch (err) {
    console.error("Failed to open file dialog:", err);
  }
};
```

---

### 🟡 BUG-06｜`useConversion.ts` — `onConversionProgress` 监听器在转换失败时未被注销

**文件**：`src/hooks/useConversion.ts`  
**位置**：`convertSingle` 函数的 `catch` 块

**问题**：
```typescript
const unlisten = await onConversionProgress(...);
// ...
} catch (err) {
  updateStatus(item.id, "error", { error: ... });
  // ❌ unlisten() 未被调用 → 事件监听器泄漏
}
```
每次转换失败都会留下一个永不注销的监听器，长期使用后导致内存泄漏和重复事件触发。

**修复方案**：使用 `try/finally` 确保始终调用 `unlisten`：

```typescript
const unlisten = await onConversionProgress((event) => {
  if (event.jobId === item.id) {
    updateProgress(item.id, event.percent);
  }
});

try {
  // ... 转换逻辑 ...
  updateStatus(item.id, "completed", { progress: 100, outputPath: result.outputPath });
  addEntry({ ... });
} catch (err) {
  updateStatus(item.id, "error", {
    error: err instanceof Error ? err.message : "Conversion failed",
  });
} finally {
  unlisten(); // ✅ 无论成功失败都注销
}
```

同样修复 `convertAll` 中 archive 和 images-to-PDF 路径的 `unlisten` 调用（确认这两处 `catch` 块中也有 `unlisten()`）。

---

### 🟡 BUG-07｜`capabilities/default.json` — 缺少 `shell:allow-execute` 权限，FFmpeg sidecar 在生产包中无法执行

**文件**：`src-tauri/capabilities/default.json`

**问题**：当前权限列表包含 `shell:allow-spawn` 和 `shell:allow-open`，但 Tauri 2 的 sidecar 通过 `shell` 插件执行时还需要 `shell:allow-execute`（对应 `ShellExt::sidecar()`）。在 dev 模式下权限检查较宽松，但生产包中此缺失会导致 FFmpeg 调用被拒绝，返回 `ENGINE_MISSING` 错误。

**修复方案**：在 `permissions` 数组中添加：
```json
"shell:allow-execute"
```

完整修复后的 `permissions` 数组：
```json
"permissions": [
  "core:default",
  "store:allow-get",
  "store:allow-set",
  "store:allow-save",
  "store:allow-load",
  "store:allow-clear",
  "store:allow-has",
  "store:allow-delete",
  "shell:allow-open",
  "shell:allow-spawn",
  "shell:allow-execute",
  "dialog:allow-open",
  "opener:allow-open-path"
]
```

---

### 🟢 BUG-08｜`build.yml` — CI `build-tauri` job 缺少 FFmpeg 下载步骤

**文件**：`.github/workflows/build.yml`

**问题**：`build-tauri` job 执行 `npx tauri build`，但没有下载 FFmpeg sidecar，导致构建出的包缺少 FFmpeg 二进制（或构建直接失败）。`release.yml` 已有此步骤，但 CI 中缺失。

**修复方案**：在 `Build Tauri app` 步骤前添加 FFmpeg 下载：
```yaml
- name: Download placeholder FFmpeg binary (CI)
  run: node scripts/download-ffmpeg.js --ci-placeholder
  # 说明：CI build 使用占位符验证打包流程；
  # 真实二进制仅在 release.yml 中下载。
```

如果 `download-ffmpeg.js` 不支持 `--ci-placeholder` 参数，则添加：
```yaml
- name: Create placeholder FFmpeg for CI build
  run: |
    mkdir -p src-tauri/binaries
    # Linux CI 环境：创建占位符（真实 FFmpeg 在 release 流程中下载）
    echo "#!/bin/sh" > src-tauri/binaries/ffmpeg-x86_64-unknown-linux-gnu
    chmod +x src-tauri/binaries/ffmpeg-x86_64-unknown-linux-gnu
```

---

### 🟢 BUG-09｜`fileQueueStore.ts` — `addFiles` 默认 format 硬编码为 `"PNG"`，与实际文件类型不符

**文件**：`src/stores/fileQueueStore.ts` 和 `src/components/converter/DropZone.tsx`

**问题**：
```typescript
// fileQueueStore.ts
addFiles: (files, defaultFormat = "PNG") => { ... }

// DropZone.tsx
addFiles(files, "PNG"); // 所有文件默认 PNG，包括 MP3、JSON 等
```
用户拖入一个 `audio.mp3`，队列中默认目标格式是 `PNG`，这是错误的。用户必须手动切换。

**修复方案**：在 `fileQueueStore.ts` 的 `addFiles` 方法中，根据每个文件的类型自动推断默认目标格式：

```typescript
import { getTargetFormatsForFile } from "../lib/formats";

addFiles: (files, defaultFormat) => {
  const newItems: QueueItem[] = files.map((file) => {
    // 自动推断：使用该文件类型的第一个可用目标格式
    // 如果调用方指定了 defaultFormat（如全局目标），则使用指定的
    const formats = getTargetFormatsForFile(file.name);
    const autoFormat = defaultFormat ?? formats[0] ?? "PNG";
    return {
      id: generateId(),
      name: file.name,
      size: file.size,
      inputPath: file.path ?? file.name,
      targetFormat: autoFormat,
      status: "queued" as QueueItemStatus,
      progress: 0,
      createdAt: Date.now(),
    };
  });
  set((state) => ({ items: [...state.items, ...newItems] }));
},
```

在 `DropZone.tsx` 中，移除硬编码的 `"PNG"`，改为不传（让 store 自动推断）：
```typescript
addFiles(files); // 不传 defaultFormat，让 store 根据文件类型自动推断
```

---

## 修改文件汇总

| 文件 | 修改内容 |
|------|---------|
| `src-tauri/src/converters/document.rs` | BUG-01：修复 `wrap_text` Unicode 字节切片 + 新增测试 |
| `src-tauri/src/converters/archive.rs` | BUG-02：修复临时文件命名 |
| `src/hooks/useConversion.ts` | BUG-03：跨平台路径分隔符 + BUG-04：多点扩展名 + BUG-06：unlisten 泄漏 |
| `src/components/converter/DropZone.tsx` | BUG-05：浏览器 fallback file input + BUG-09：移除硬编码 PNG |
| `src-tauri/capabilities/default.json` | BUG-07：添加 `shell:allow-execute` |
| `.github/workflows/build.yml` | BUG-08：CI build 添加 FFmpeg 占位符步骤 |
| `src/stores/fileQueueStore.ts` | BUG-09：addFiles 自动推断默认格式 |

---

## 验收标准

- [ ] `cargo test` 全部通过，包含新增的 `test_wrap_text_unicode_safe` 测试
- [ ] `npx tsc --noEmit` 无错误
- [ ] `npx vitest run` 全部通过
- [ ] `cargo check` 无 warning
- [ ] 在源码中搜索 `.unwrap()` 确认无新增生产代码中的 unwrap（测试块除外）
- [ ] 在源码中搜索 `: any` 确认无 TypeScript any 引入
- [ ] 所有修改文件行数均未超过 400 行
- [ ] `capabilities/default.json` 包含 `shell:allow-execute`
- [ ] `useConversion.ts` 的三处 unlisten 调用均在 `finally` 块中

## 注意事项

- BUG-01 是最高优先级，含中文的 TXT 文件必须能正确转 PDF
- BUG-07 不修复则生产包 FFmpeg 功能完全不可用，必须修复
- BUG-03 + BUG-04 在 macOS/Linux 上不易复现，但 Windows 用户会100%遇到
- BUG-09 改动后记得同步更新 `fileQueueStore.test.ts` 中相关测试的断言
- 不要修改 `CLAUDE.md`，不要引入 Phase 3 功能你来完成修复
