# Phase 11 — FFmpeg 侧车二进制部署 + 端到端构建验证

## 本轮目标
将 FFmpeg 侧车从**占位符**升级为**真实可执行二进制**，并验证跨平台打包与真实转换流程，确保 v1.0 功能在桌面端真正可用。

## 上下文
引用 `CLAUDE.md`：
- §1 技术栈：FFmpeg 通过 Tauri sidecar 集成。
- §2 目录结构：`src-tauri/binaries/` 用于存放 sidecar 二进制。
- §8 Conversion Pipeline Rules：转换器调用外部引擎（FFmpeg）必须正确报告进度与错误。
- §11 Phase 2：FFmpeg sidecar 是 v1.0 唯一剩余任务，本轮完成后 Phase 2 全部结束。
- §14 Agent Workflow：修改侧车配置后必须回归测试，确保无新增 warning。

引用 Check 10 报告：
- `src-tauri/binaries/` 已存在占位文件（`ffmpeg-x86_64-pc-windows-msvc.exe`、`ffmpeg-x86_64-unknown-linux-gnu`）和 `README.md`，但都是空文件/占位符。
- 代码层面 100% 通过，但真实 FFmpeg 二进制未部署。

## 任务清单

### 任务 1：下载并放置真实 FFmpeg 二进制
- 目标平台（至少覆盖）：
  - Windows x86_64: `ffmpeg-x86_64-pc-windows-msvc.exe`
  - Linux x86_64: `ffmpeg-x86_64-unknown-linux-gnu`
  - macOS x86_64: `ffmpeg-x86_64-apple-darwin`
  - macOS ARM64: `ffmpeg-aarch64-apple-darwin`（可选但推荐）
- 操作：
  1. 从可复现的来源下载 FFmpeg 二进制（例如官方 `gyan.dev` Windows builds、`johnvansickel.com` static builds，或项目 `BtbN/FFmpeg-Builds` GitHub Releases）。
  2. 将下载的二进制重命名为 Tauri sidecar 期望的格式：
     - Windows: `ffmpeg-x86_64-pc-windows-msvc.exe`
     - Linux: `ffmpeg-x86_64-unknown-linux-gnu`
     - macOS x86_64: `ffmpeg-x86_64-apple-darwin`
     - macOS ARM64: `ffmpeg-aarch64-apple-darwin`
  3. 放置到 `src-tauri/binaries/` 目录。
  4. 更新 `src-tauri/binaries/README.md`，说明：
     - 二进制来源 URL 和版本
     - 校验和（SHA256）
     - 各平台文件名对应关系
     - 重新下载/更新的命令

### 任务 2：验证 sidecar 命名与 `tauri.conf.json` 一致
- 文件：`src-tauri/tauri.conf.json`
- 操作：确认 `bundle.externalBin` 包含：
  ```json
  "externalBin": [
    "binaries/ffmpeg"
  ]
  ```
- Tauri 会根据当前构建平台自动选择正确的文件名后缀，因此 `externalBin` 只需写 `binaries/ffmpeg`。

### 任务 3：验证 Rust 侧调用路径
- 文件：`src-tauri/src/converters/audio.rs`
- 操作：确认侧车调用代码类似：
  ```rust
  let mut cmd = app.shell().sidecar("ffmpeg")?;
  ```
- 如果当前代码中没有 `?` 或错误处理，补充 `ConvertError::engine_missing` 分支。
- 如果侧车文件不存在或无法启动，返回 `ConvertError::engine_missing`。

### 任务 4：端到端真实转换验证
- 文件：新建 `src-tauri/src/converters/audio_e2e.rs` 或直接在测试模块中
- 操作：
  1. 准备一个小的真实测试输入文件（如一个 `test.mp3` 或 `test.mp4`），可以放在 `src-tauri/tests/fixtures/` 或测试时动态生成。
  2. 编写 integration test，调用 `converters::audio::convert` 将真实输入转换为另一种格式（如 `mp3 → wav`）或 `mp4 → gif`。
  3. 断言输出文件存在且大小 > 0。
- 注意：该测试应满足以下至少一种方式，避免 CI 环境侧车缺失导致失败：
  - 使用 `#[ignore]` 标记，仅在本地手动运行（`cargo test -- --ignored`）
  - 或使用环境变量/特性开关控制
  - 或在 CI 已配置侧车时自动运行

### 任务 5：跨平台构建验证
- 操作：
  1. 在当前开发平台执行 `cargo tauri build`（或 `cargo build --release` 先确认无错误）。
  2. 确认构建产物中包含正确的 FFmpeg 侧车二进制。
  3. 如果可能，运行一次桌面 App 并通过 UI 触发一次真实转换（MP3→WAV 或 MP4→GIF），确认无崩溃、输出文件生成。

### 任务 6：更新部署文档
- 文件：`README.md`
- 操作：
  1. 在“Build from source”或新章节中说明 FFmpeg 侧车二进制的来源和放置位置。
  2. 提供一键下载脚本（如 `scripts/download-ffmpeg.sh` / `.ps1`），方便开发者或 CI 复现。
  3. 说明最终打包后的侧车位置。

### 任务 7：回归测试
- `cargo test`（确保新增 e2e 测试不影响原有测试）
- `npm test -- --run`
- `npx tsc --noEmit`
- `cargo build --release` 或 `cargo tauri build`（如果环境允许）

## 验收标准
- [ ] `src-tauri/binaries/` 下存在真实、非空的 FFmpeg 二进制（至少 Windows + Linux；macOS 可选但推荐）。
- [ ] `src-tauri/binaries/README.md` 包含二进制来源、版本、SHA256、文件名说明。
- [ ] `tauri.conf.json` 的 `externalBin` 配置正确指向 `binaries/ffmpeg`。
- [ ] Rust 侧车调用代码在 FFmpeg 缺失时返回 `ENGINE_MISSING`。
- [ ] 至少一个端到端测试或手动验证：真实 MP3→WAV 或 MP4→GIF 转换成功，输出文件非空。
- [ ] `cargo build --release` 或 `cargo tauri build` 无错误，产物包含 FFmpeg 侧车。
- [ ] `cargo test`、`npm test -- --run`、`npx tsc --noEmit` 全部通过。
- [ ] `README.md` 已更新 FFmpeg 侧车部署说明和下载脚本。
- [ ] 无新增生产 `unwrap()`，无新增 TS `any`，单文件未超过 400 行。

## 注意事项
- **不要**修改转换器核心逻辑；只关注二进制部署和构建验证。
- **不要**将受版权/许可限制的二进制提交到仓库；如果必须提交，请确保许可兼容（FFmpeg LGPL/GPL）。更推荐在 README 中说明下载方式，而不是直接提交大二进制。
- 二进制下载脚本应幂等：如果文件已存在且校验和正确，则不重新下载。
- 在 CI 中，侧车占位可能导致测试失败；请确保 e2e 测试可被跳过。
- 如果某些平台二进制无法获取（例如没有 ARM64 macOS），请在 README 中明确说明限制。
