# FileShift Pro — 架构文档

> 本地优先、跨平台桌面文件转换应用
> 技术栈：Tauri 2.x (Rust) + React 18 + TypeScript + Vite + Tailwind CSS + Zustand

---

## 1. 项目定位

FileShift Pro 是一款**本地-first**的桌面文件转换工具。所有转换均在本地完成，不依赖云服务。支持图片、数据/代码、文档、归档、音频和视频 GIF 转换。

### 核心设计原则

- **本地执行**：文件不上传网络
- **模块化**：每个转换器独立可测试
- **类型安全**：TypeScript strict + Rust 强类型
- **单文件 <400 行**：可维护性约束
- **无 `unwrap()` 生产代码**：Rust 端显式错误处理

---

## 2. 总体架构图

```
┌─────────────────────────────────────────────────────────────┐
│                        前端 (Renderer)                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐ │
│  │  React UI    │  │  Zustand     │  │  Tauri API       │ │
│  │  Components  │  │  Stores      │  │  Invoke Wrappers │ │
│  └──────┬───────┘  └──────┬───────┘  └────────┬─────────┘ │
│         │                 │                   │           │
│         └─────────────────┴───────────────────┘           │
│                         │                                   │
│                    Tauri IPC                               │
└─────────────────────────┬───────────────────────────────────┘
                          │
┌─────────────────────────┼───────────────────────────────────┐
│                         │      后端 (Main / Rust)           │
│  ┌──────────────────────┴──────────────────────────────┐ │
│  │                    Tauri Runtime                         │ │
│  └──────────────────────┬──────────────────────────────┘ │
│                         │                                   │
│  ┌─────────┬─────────┬──┴────┬─────────┬─────────┬─────────┐ │
│  │ image   │ data    │document│ archive │image_to │ audio   │ │
│  │ converter│converter│converter│converter│ _pdf    │ converter│ │
│  └─────────┴─────────┴───────┴─────────┴─────────┴─────────┘ │
│                         │                                   │
│  ┌──────────────────────┴──────────────────────────────┐   │
│  │              外部引擎 / 侧车 (Sidecar)                  │   │
│  │         FFmpeg (音频/视频 → GIF)                        │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

---

## 3. 目录结构

```
fileshift-pro/
├── .github/
│   └── workflows/
│       ├── build.yml              # CI：lint + test
│       └── release.yml            # CD：跨平台构建 + Release Draft
├── prompts/                      # 多 Agent 协作提示词（保留）
├── src/                          # 前端（React + TypeScript）
│   ├── components/
│   │   ├── converter/
│   │   │   ├── DropZone.tsx      # 拖拽区 + 文件选择
│   │   │   ├── FileQueue.tsx     # 文件队列容器
│   │   │   ├── FileRow.tsx       # 单个文件行 + 下载按钮
│   │   │   └── GlobalControls.tsx# 底部全局控制
│   │   ├── history/HistoryList.tsx
│   │   ├── layout/{TopBar,SideNav,BottomNav}.tsx
│   │   ├── settings/SettingsPanel.tsx
│   │   └── ui/{Button,Select,Badge,ProgressBar}.tsx
│   ├── hooks/
│   │   ├── useConversion.ts      # 转换逻辑入口
│   │   └── useDropZone.ts        # 拖拽/文件选择逻辑
│   ├── lib/
│   │   ├── tauri.ts              # Tauri invoke 封装
│   │   ├── formats.ts            # 格式注册表
│   │   ├── persist.ts            # 持久化（settings/history）
│   │   └── utils.ts              # 通用工具
│   ├── stores/
│   │   ├── fileQueueStore.ts     # 队列状态机
│   │   ├── historyStore.ts       # 历史记录
│   │   └── settingsStore.ts      # 应用设置
│   ├── types/index.ts            # TypeScript 类型
│   └── App.tsx / main.tsx / index.css
├── src-tauri/                    # 后端（Rust + Tauri）
│   ├── Cargo.toml
│   ├── tauri.conf.json           # Tauri 应用配置
│   ├── capabilities/
│   │   └── default.json          # 权限声明
│   ├── binaries/                 # 侧车二进制（FFmpeg）
│   └── src/
│       ├── main.rs / lib.rs      # 入口
│       ├── commands/mod.rs       # IPC 命令 + 路由
│       └── converters/
│           ├── mod.rs
│           ├── image.rs          # 图片转换
│           ├── data.rs           # 数据/代码转换
│           ├── document.rs       # 文档转换
│           ├── archive.rs        # 归档创建
│           ├── image_to_pdf.rs   # 多图 → PDF
│           └── audio.rs          # 音频/视频 → GIF
└── 构建/配置文件
    ├── vite.config.ts
    ├── tailwind.config.js
    ├── tsconfig.json
    └── package.json
```

---

## 4. 前端架构

### 4.1 状态管理（Zustand）

| Store | 职责 |
|-------|------|
| `fileQueueStore` | 文件队列、状态机、全局目标格式 |
| `historyStore` | 转换历史、FIFO 限制、持久化 |
| `settingsStore` | 主题、并发、输出目录、质量等设置 |

### 4.2 状态机

```
IDLE → QUEUED → CONVERTING → COMPLETED
                       ↘ ERROR → QUEUED (retry)
QUEUED → REMOVED
CONVERTING → CANCELLED
```

### 4.3 核心组件职责

- **DropZone**：
  - 支持 Tauri 原生拖拽（`onDragDropEvent`）
  - 点击使用 `tauri-plugin-dialog` 选择文件
  - 调用 `getFileInfo` 获取真实路径/大小

- **FileRow**：
  - 显示文件信息、目标格式选择器、状态 Badge
  - Completed 状态下显示 Download 按钮
  - Download 调用 `opener.openPath()` 打开输出文件

- **GlobalControls**：
  - 全局目标格式选择
  - Clear All / Convert All

- **useConversion**：
  - 分发单文件转换、归档、多图 PDF
  - 调用 `convertFile` / `createArchive` / `convertImagesToPdf`
  - 监听进度事件、写入历史

---

## 5. 后端架构

### 5.1 IPC 命令（`commands/mod.rs`）

| 命令 | 用途 |
|------|------|
| `convert_file` | 单文件转换路由 |
| `create_archive` | 多文件 → ZIP/TAR.GZ |
| `convert_images_to_pdf` | 多图 → PDF |
| `get_file_info` | 获取文件元数据 |

### 5.2 转换器模块

| 模块 | 输入 | 输出 | 引擎 |
|------|------|------|------|
| `image.rs` | PNG/JPG/WEBP/BMP/TIFF/GIF/SVG | 光栅图 / PNG/JPG | `image` + `resvg` |
| `data.rs` | JSON/CSV/YAML/TOML/XML/BASE64 | JSON/CSV/YAML/TOML/XML/BASE64 | `serde` 系列 |
| `document.rs` | TXT/MD/HTML | PDF/HTML/MD | `printpdf` / `pulldown-cmark` |
| `archive.rs` | 多文件 | ZIP/TAR.GZ | `zip` / `tar` + `flate2` |
| `image_to_pdf.rs` | 多图 | PDF | `printpdf` |
| `audio.rs` | 音频 / 视频 | 音频 / GIF | FFmpeg sidecar |

### 5.3 错误类型

```rust
pub struct ConvertError {
    pub code: String,    // UNSUPPORTED_FORMAT, FILE_TOO_LARGE, ENGINE_MISSING, IO_ERROR, CONVERSION_FAILED
    pub message: String,
}
```

### 5.4 工具模块

- `utils/file.rs`：
  - `ensure_parent_dir`：确保父目录存在
  - `temp_output_path`：生成 OS temp 路径
  - `atomic_copy`：原子拷贝，避免部分写入

- `utils/progress.rs`：
  - `emit_progress`：向前端发送 `conversion-progress` 事件

---

## 6. 数据流

### 6.1 单文件转换流程

```
用户拖拽/选择文件
    │
    ▼
前端：addFiles() → 队列状态 = queued
    │
    ▼
用户点击 Convert All
    │
    ▼
前端：useConversion.convertSingle()
    │
    ▼
Tauri IPC: convert_file(input_path, output_path, options)
    │
    ▼
后端：根据扩展名路由到对应 converter
    │
    ▼
后端：validate → temp 文件 → convert → atomic_copy → cleanup
    │
    ▼
后端：返回 ConvertResult { output_path, duration_ms }
    │
    ▼
前端：状态 = completed，写入 history
```

### 6.2 进度事件

后端发射 `conversion-progress`：

```typescript
{ jobId: string; percent: number; stage: string }
```

前端 `useConversion` 监听并更新 UI。

---

## 7. IPC 契约

### 7.1 ConvertOptions

```typescript
interface ConvertOptions {
  targetFormat: string;       // e.g. "png", "wav"
  quality?: number;           // 1-100
  extraParams?: Record<string, string>;
  jobId?: string;
}
```

### 7.2 ConvertResult

```typescript
interface ConvertResult {
  outputPath: string;
  durationMs: number;
}
```

### 7.3 ProgressEvent

```typescript
interface ProgressEvent {
  jobId: string;
  percent: number;
  stage: string;
}
```

---

## 8. 安全模型

### 8.1 权限声明（`capabilities/default.json`）

```json
[
  "core:default",
  "store:*",
  "shell:allow-open",
  "shell:allow-spawn",
  "dialog:allow-open",
  "opener:allow-open-path"
]
```

- `core:default`：核心 API
- `store:*`：设置/历史持久化
- `shell:allow-spawn`：FFmpeg 侧车启动
- `dialog:allow-open`：文件选择对话框
- `opener:allow-open-path`：打开输出文件

### 8.2 安全设计

- 文件类型校验在 Rust 后端完成，不信任前端 MIME
- 转换写临时文件，成功后原子拷贝
- 单文件 500 MB 上限
- 侧车二进制不随仓库提交大文件（脚本下载）

---

## 9. 构建与部署

### 9.1 本地开发

```bash
npm install
npm run dev          # 浏览器模式
npm run tauri dev    # 桌面模式
```

### 9.2 生产构建

```bash
npm run build
cargo tauri build    # 或 npx tauri build
```

### 9.3 侧车部署

FFmpeg 真实二进制通过脚本下载：

```bash
npm run download:ffmpeg
# 或
./scripts/download-ffmpeg.sh linux
./scripts/download-ffmpeg.ps1 windows
```

### 9.4 CI/CD

- **CI**（`.github/workflows/build.yml`）：
  - `cargo check` / `cargo test`
  - `tsc --noEmit`
  - `vitest run`

- **CD**（`.github/workflows/release.yml`）：
  - push `v*.*.*` tag 触发
  - 下载对应平台 FFmpeg
  - Windows / Linux / macOS 并行构建
  - 创建 Release Draft

---

## 10. 当前完成状态

### 已实现

- ✅ 图片格式互转 + SVG → 光栅
- ✅ 数据/代码转换（JSON/CSV/YAML/TOML/XML/Base64）
- ✅ 文档转换（TXT→PDF、MD↔HTML）
- ✅ 归档创建（ZIP/TAR.GZ）
- ✅ 多图 → PDF
- ✅ 音频互转（MP3/WAV/FLAC/AAC/OGG/M4A/OPUS）
- ✅ 视频 → GIF
- ✅ 设置/历史持久化
- ✅ 暗色/亮色/系统主题
- ✅ GitHub Actions CI/CD
- ✅ Windows 安装包（MSI/NSIS）

### 已延期（Deferred / v2.0+）

- LibreOffice Office 转换
- HEIC/AVIF 高级图片格式
- CSV ↔ XLSX
- 归档解压/重新打包
- 完整视频转换套件
- 字体转换
- PDF → Markdown
- 自动更新

---

## 11. 已知问题与优化方向

### 11.1 包体体积

当前 Windows 安装包约 **91 MB（MSI）/ 63 MB（NSIS）**，主要来源：

| 组件 | 大小 | 说明 |
|------|------|------|
| FFmpeg 侧车 | ~227 MB（未压缩） | 最大头 |
| Tauri Runtime + WebView2 | ~18 MB | 主程序 |
| 前端产物 | ~200 KB | 很小 |

**优化方向**：
- 分包下载 FFmpeg（首次启动时按需下载）
- 使用更精简的 FFmpeg build（仅保留必要 codec）
- 压缩侧车二进制（UPX 等）

### 11.2 待完善

- macOS / Linux 二进制尚未预置，需通过脚本下载
- 前端组件测试覆盖率低
- 更细粒度的进度报告（FFmpeg 输出解析）
- 输出目录自定义 UI 校验

---

## 12. 附录：关键文件速查

| 文件 | 作用 |
|------|------|
| `src-tauri/tauri.conf.json` | Tauri 应用主配置 |
| `src-tauri/capabilities/default.json` | 前端权限声明 |
| `src-tauri/src/lib.rs` | 后端入口 + 插件注册 |
| `src-tauri/src/commands/mod.rs` | IPC 命令 + 路由 |
| `src/lib/tauri.ts` | 前端 Tauri API 封装 |
| `src/lib/formats.ts` | 支持格式注册表 |
| `src/hooks/useConversion.ts` | 转换调度核心 |
| `src/components/converter/DropZone.tsx` | 文件输入入口 |
