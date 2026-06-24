# Check 11 — FFmpeg 侧车二进制部署 + 端到端构建验证核查

## 检查范围
- `src-tauri/binaries/` 目录内容与文档
- `src-tauri/tauri.conf.json` 侧车配置
- `src-tauri/src/converters/audio.rs` 侧车调用与错误处理
- 端到端测试/验证证据
- `README.md` 部署说明
- 回归测试结果

## 检查清单

### 二进制部署
- [ ] 1.1 `src-tauri/binaries/` 下存在真实、非空的 FFmpeg 二进制。
- [ ] 1.2 Windows x86_64 二进制文件名为 `ffmpeg-x86_64-pc-windows-msvc.exe`。
- [ ] 1.3 Linux x86_64 二进制文件名为 `ffmpeg-x86_64-unknown-linux-gnu`。
- [ ] 1.4（可选）macOS x86_64 二进制文件名为 `ffmpeg-x86_64-apple-darwin`。
- [ ] 1.5（可选）macOS ARM64 二进制文件名为 `ffmpeg-aarch64-apple-darwin`。
- [ ] 1.6 `src-tauri/binaries/README.md` 包含来源、版本、SHA256、文件名说明。

### 配置一致性
- [ ] 2.1 `tauri.conf.json` 中 `bundle.externalBin` 包含 `"binaries/ffmpeg"`。
- [ ] 2.2 `src-tauri/src/converters/audio.rs` 使用 `app.shell().sidecar("ffmpeg")` 调用侧车。
- [ ] 2.3 当侧车缺失或启动失败时，返回 `ConvertError::engine_missing`（code: `ENGINE_MISSING`）。

### 端到端验证
- [ ] 3.1 存在 e2e 测试或手动验证记录，证明真实 MP3→WAV 或 MP4→GIF 转换成功。
- [ ] 3.2 输出文件存在且大小 > 0。
- [ ] 3.3 e2e 测试不会导致 CI 失败（使用 `#[ignore]`、特性开关或环境变量）。

### 构建验证
- [ ] 4.1 `cargo build --release` 或 `cargo tauri build` 无错误。
- [ ] 4.2 构建产物目录中包含正确的 FFmpeg 侧车二进制。

### 文档
- [ ] 5.1 `README.md` 新增或更新了 FFmpeg 侧车部署章节。
- [ ] 5.2 提供了一键下载脚本（如 `scripts/download-ffmpeg.sh` / `.ps1`）。
- [ ] 5.3 脚本具有幂等性（已存在且校验和正确则跳过下载）。

### 回归测试
- [ ] 6.1 `cargo test` 全部通过。
- [ ] 6.2 `npm test -- --run` 全部通过。
- [ ] 6.3 `npx tsc --noEmit` 无错误。

### 代码质量
- [ ] 7.1 无新增生产 Rust `unwrap()`。
- [ ] 7.2 无新增 TypeScript `any`。
- [ ] 7.3 单文件未超过 400 行。

## 预期文件树（新增/修改）
```
all to all/
├── README.md
├── scripts/
│   └── download-ffmpeg.sh            # 新增（可选但推荐）
│   └── download-ffmpeg.ps1           # 新增（可选但推荐）
└── src-tauri/
    ├── binaries/
    │   ├── README.md                   # 更新
    │   ├── ffmpeg-x86_64-pc-windows-msvc.exe  # 真实二进制
    │   ├── ffmpeg-x86_64-unknown-linux-gnu    # 真实二进制
    │   ├── ffmpeg-x86_64-apple-darwin           # 真实二进制（可选）
    │   └── ffmpeg-aarch64-apple-darwin          # 真实二进制（可选）
    ├── tauri.conf.json                 # 确认 externalBin
    └── src/converters/audio.rs         # 确认 sidecar 调用 + 错误处理
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```markdown
# Check 11 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
1.1-1.6 二进制部署 ... ✅/❌
2.1-2.3 配置一致性 ... ✅/❌
3.1-3.3 端到端验证 ... ✅/❌
4.1-4.2 构建验证 ... ✅/❌
5.1-5.3 文档 ... ✅/❌
6.1-6.3 回归测试 ... ✅/❌
7.1-7.3 代码质量 ... ✅/❌

## 二进制信息
| 平台 | 文件名 | 大小 | SHA256 | 来源 |
|------|--------|------|--------|------|
| ... | ... | ... | ... | ... |

## 端到端验证证据
- 输入：...
- 输出：...
- 命令/截图/日志：...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进至 v1.0 发布 / 继续修复）
```
