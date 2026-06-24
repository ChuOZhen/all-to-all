# Phase 12 — 完整 `cargo tauri build` + 安装包端到端验证

## 本轮目标
在真实桌面端跑通 FileShift Pro 的完整构建 → 安装 → 转换流程，验证 v1.0 功能真正可用。

## 上下文
引用 `CLAUDE.md`：
- §1 技术栈：Tauri 2.x + React + TypeScript + Vite + Tailwind。
- §2 目录结构：`src-tauri/` 负责桌面打包，`tauri.conf.json` 控制 bundle 配置。
- §11 Phase 1 & Phase 2：已全部完成。本轮是 v1.0 发布前最后一次端到端验证。
- §15 MVP Acceptance Criteria：App runs on Windows 10+ / macOS 12+ / Ubuntu 22.04+。

引用 Check 11 报告：
- Windows + Linux 真实 FFmpeg 二进制已部署。
- `cargo build` 零 warning。
- `cargo tauri build` 未运行，未验证打包产物。

## 任务清单

### 任务 1：确认构建环境
- 在当前开发机上执行以下检查，确保 Tauri 构建环境完整：
  ```bash
  rustc --version
  cargo tauri --version
  node --version
  npm --version
  ```
- 确认 `src-tauri/binaries/` 下存在对应平台的真实 FFmpeg 二进制。
- 记录当前构建平台（Windows / Linux / macOS）。

### 任务 2：执行完整构建
- 在项目根目录执行：
  ```bash
  npm run build
  cargo tauri build
  ```
- 如果 `cargo tauri build` 因平台依赖缺失失败，先安装对应系统依赖（例如 Linux 的 libgtk 等），再重试。
- 构建完成后，确认产物目录 `src-tauri/target/release/bundle/` 下存在：
  - Windows: `.msi` 安装包（推荐）或 `.exe` 可执行文件
  - Linux: `.deb` / `.AppImage`
  - macOS: `.dmg` / `.app`

### 任务 3：验证打包产物完整性
- 检查构建产物目录中是否包含 FFmpeg 侧车二进制。
- 确认安装包大小合理（包含 FFmpeg 二进制后应显著 > 普通前端包）。
- 如果产物中缺少 FFmpeg 侧车，检查 `tauri.conf.json` 的 `bundle.externalBin` 配置和 `src-tauri/binaries/` 命名。

### 任务 4：安装并运行 App
- 使用生成的安装包安装 FileShift Pro。
- 启动 App，确认：
  - 界面正常加载，无白屏/崩溃
  - TopBar / SideNav / DropZone 显示正常
  - 设置面板可正常打开

### 任务 5：端到端转换验证
- 准备一个真实的 MP3 音频文件（测试用，可使用 `src-tauri/tests/audio_e2e.rs` 中生成的测试文件或任意合法 MP3）。
- 在 App 中：
  1. 将 MP3 拖入 DropZone 或点击选择文件
  2. 在 FileRow 中将目标格式设置为 WAV
  3. 点击 Convert All
  4. 等待转换完成
  5. 点击 Download / Open Output 打开输出文件
- 验证：
  - 输出文件 `.wav` 真实存在
  - 文件大小 > 0
  - 可以用系统播放器正常播放
-（可选）再验证一个 MP4 → GIF 转换，确保 FFmpeg 侧车在桌面端工作正常。

### 任务 6：记录问题与修复
- 如果构建/安装/转换过程中出现任何问题，记录并修复。
- 常见问题可能包括：
  - FFmpeg 侧车未被打包进安装包
  - 文件系统权限不足
  - 路径处理在打包后异常
  - 前端在 production build 后无法正确调用 Tauri 命令
  - 主题/样式在打包后丢失

### 任务 7：更新构建与发布文档
- 文件：`README.md`
- 新增或更新“Build from source”和“Release”章节：
  - 各平台构建命令
  - 依赖项安装说明
  - 打包产物位置
  - 已知平台限制
- 如果当前环境只能构建一个平台，请在文档中说明其他平台需要在对应操作系统上执行 `cargo tauri build`。

### 任务 8：回归测试
- `cargo test`
- `npm test -- --run`
- `npx tsc --noEmit`
- 如果构建脚本被修改，确保本地开发命令（`npm run dev` / `cargo tauri dev`）仍然可用。

## 验收标准
- [ ] `cargo tauri build` 在当前平台成功完成，无错误。
- [ ] 构建产物中存在对应平台的安装包（`.msi` / `.deb` / `.dmg` 或 `.AppImage` / `.exe`）。
- [ ] 安装后的 App 能正常启动，界面完整。
- [ ] 通过 UI 完成一次真实的 MP3 → WAV 转换，输出文件存在且可播放。
- [ ]（可选）MP4 → GIF 转换成功。
- [ ] `README.md` 已更新构建与发布说明。
- [ ] `cargo test`、`npm test -- --run`、`npx tsc --noEmit` 全部通过。
- [ ] 未引入新的 TypeScript `any`，未新增生产 Rust `unwrap()`，单文件未超过 400 行。

## 注意事项
- 本轮只验证和修复构建/打包问题，**不要**新增 Phase 3 或 Deferred 功能。
- 如果当前环境无法构建某些平台（例如在 Windows 上无法构建 macOS `.dmg`），请在 README 中说明，而不是强行配置交叉编译。
- 真实 MP3 文件建议使用无版权的测试文件或 e2e 测试生成的文件。
- 记录所有问题、修复过程和最终验证证据（截图、日志、输出文件信息）。
