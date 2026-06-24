# Phase 10 — FFmpeg 侧车：音频转换 + 视频 → GIF

## 本轮目标
集成 FFmpeg 侧车，实现 Phase 2 唯一剩余功能：
- 音频格式互转（MP3 / WAV / FLAC / AAC / OGG / M4A / OPUS ↔ 任意）
- 视频 → GIF

完成 Rust 转换器、Tauri 命令、前端封装、格式注册表更新与单元测试。

## 上下文
引用 `CLAUDE.md`：
- §1 技术栈：FFmpeg 通过 Tauri sidecar 集成。
- §2 目录结构：`src-tauri/src/converters/audio.rs`、`src-tauri/src/commands/audio.rs`（新增）。
- §4 Format Registry：Audio 与 Video 章节已明确 FFmpeg 为引擎；当前阶段只剩 FFmpeg 相关项为 P2，其余均已 Deferred。
- §5 IPC Command Contract：`convert_file` 标准签名；`ConvertOptions` 包含 `targetFormat`、`quality`、`extraParams`。
- §8 Conversion Pipeline Rules：验证 → 临时文件 → 原子拷贝 → 清理；进度事件每 5% 至少 emit 一次；单个文件 ≤ 500 MB。
- §13 Code Quality Rules：无 `unwrap()` 在生产代码；每个 converter 模块至少一个 happy path + 一个 error path 测试；单文件 <400 行。
- §14 Agent Workflow：新增 `converters/audio.rs` → 暴露命令 → 添加 typed invoke wrapper → 更新 `formats.ts` → 写测试 → 更新 README 支持格式表。

## 任务清单

### 任务 1：FFmpeg 侧车配置
- 文件：`src-tauri/tauri.conf.json`
- 操作：在 `bundle` 下新增/确认 `externalBin`（或 `sidecar`）配置，指向 `ffmpeg`。示例：
  ```json
  "externalBin": ["binaries/ffmpeg"]
  ```
- 文件：`src-tauri/binaries/.gitkeep` 已存在，补充说明 FFmpeg 二进制放置位置为 `src-tauri/binaries/ffmpeg(.exe)`。
- 文件：`src-tauri/Cargo.toml`
- 操作：添加 `tauri-plugin-shell = "2"`（如果尚未添加），用于在侧车模式下调用 FFmpeg。
- 注意：本任务只需配置与路径解析逻辑，**不需要**打包真实的跨平台 FFmpeg 二进制（可在测试中通过 mock 或文档说明后续补充）。

### 任务 2：创建音频/视频转换器
- 文件：`src-tauri/src/converters/audio.rs`（新建）
- 实现：
  1. `convert(app, job_id, input_path, output_path, options)` 入口函数。
  2. 支持的输入/输出扩展：`mp3`, `wav`, `flac`, `aac`, `ogg`, `m4a`, `opus`。
  3. 视频输入扩展：`mp4`, `mkv`, `avi`, `mov`, `webm` → 仅允许输出 `gif`。
  4. 调用 FFmpeg 侧车执行转换：
     - 音频 → 音频：`-i {input} -y {output}`（可扩展 `quality` / `bitrate` 参数）
     - 视频 → GIF：`-i {input} -vf "fps=10,scale=480:-1:flags=lanczos" -y {output}`（基础参数，可调整）
  5. 使用 `temp_output_path` 写临时文件，成功后 `atomic_copy`。
  6. 通过 `emit_progress` 发射进度事件（0% / 50% / 100% 三档即可）。
- 错误处理：
  - 不支持的格式对返回 `ConvertError::unsupported_format`
  - FFmpeg 返回非零退出码返回 `ConvertError::conversion_failed`
  - 文件过大返回 `ConvertError::file_too_large`

### 任务 3：注册 Tauri 命令
- 文件：`src-tauri/src/commands/mod.rs`
- 操作：
  1. 在 `convert_file` dispatch 中，新增对音频/视频扩展的路由（`mp3`, `wav`, `flac`, `aac`, `ogg`, `m4a`, `opus`, `mp4`, `mkv`, `avi`, `mov`, `webm`）。
  2. 路由到 `crate::converters::audio::convert`。

### 任务 4：更新前端格式注册表
- 文件：`src/lib/formats.ts`
- 操作：
  1. 为音频输入扩展（MP3/WAV/FLAC/AAC/OGG/M4A/OPUS）添加目标格式：互转所有音频格式 + GIF。
  2. 为视频输入扩展（MP4/MKV/AVI/MOV/WEBM）添加目标格式：GIF。
  3. 注意：视频 ↔ 其他视频格式属于 Deferred，不要添加。

### 任务 5：更新前端调用封装
- 文件：`src/lib/tauri.ts`
- 操作：确认 `convertFile` 已经可复用，无需新增命令。如有需要，在注释中说明音频/视频已支持。

### 任务 6：更新 UI 支持音频/视频类别图标
- 文件：`src/lib/formats.ts`（`FORMAT_CATEGORIES`）
- 操作：确认 `audio` 和 `video` 类别扩展名已包含完整列表。`getFormatCategory` 已能返回 `audio` / `video`。

### 任务 7：单元测试
- 文件：`src-tauri/src/converters/audio.rs`
- 要求：
  1. 至少一个 happy path：构造一个最小的 test input（可用已存在的 fixture 或生成一个最小的 WAV/MP3），转换为另一种格式，断言输出文件非空。
  2. 至少一个 error path：输入不支持的格式对，断言返回 `UNSUPPORTED_FORMAT`。
- 注意：如果 CI 环境没有 FFmpeg 二进制，测试可以用 `#[ignore]` 标记 FFmpeg 集成测试，或仅测试参数构建逻辑。但至少要有 unsupported 路径测试不依赖 FFmpeg。

### 任务 8：更新 README 支持格式表
- 文件：`README.md`
- 操作：在 “Supported Formats” 章节新增 Phase 2 音频/视频 → GIF 支持矩阵。

### 任务 9：回归测试
- `cargo test`（src-tauri）
- `npm test -- --run`
- `npx tsc --noEmit`

## 验收标准
- [ ] `src-tauri/tauri.conf.json` 已配置 `externalBin: ["binaries/ffmpeg"]`。
- [ ] `src-tauri/src/converters/audio.rs` 存在且 <400 行，实现音频互转 + 视频 → GIF。
- [ ] `convert_file` 命令能正确路由音频/视频文件到 audio converter。
- [ ] `src/lib/formats.ts` 中音频/视频目标格式正确更新。
- [ ] 至少 2 个 Rust 单元测试（happy path + unsupported format）。
- [ ] `cargo test` 全部通过，`npm test -- --run` 全部通过，`npx tsc --noEmit` 无错误。
- [ ] `README.md` 已更新音频/视频 → GIF 支持表。
- [ ] 无新增生产 `unwrap()`，无新增 TS `any`，单文件未超过 400 行。

## 注意事项
- **不要**实现 Phase 3 功能（完整视频转换、字体、PDF→Markdown 等）。
- **不要**实现 FFmpeg 以外的侧车（如 LibreOffice）。
- 视频 → 其他视频格式属于 Deferred，不要添加。
- FFmpeg 参数以稳定可用为优先，不必过度优化输出质量。
- 如果真实 FFmpeg 二进制暂时无法获取，测试可以只覆盖 unsupported 路径，但代码逻辑必须完整实现。
