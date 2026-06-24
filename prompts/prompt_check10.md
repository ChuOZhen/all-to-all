# Check 10 — FFmpeg 侧车集成核查

## 检查范围
- `src-tauri/tauri.conf.json` 侧车配置
- `src-tauri/Cargo.toml` 依赖
- `src-tauri/src/converters/audio.rs`
- `src-tauri/src/commands/mod.rs` 路由
- `src/lib/formats.ts` 格式注册表
- `src/lib/tauri.ts` 前端封装
- `README.md` 支持格式表
- 回归测试结果

## 检查清单

### 侧车配置
- [ ] 1.1 `src-tauri/tauri.conf.json` 中存在 `externalBin` 或等效 sidecar 配置，指向 `binaries/ffmpeg`。
- [ ] 1.2 `src-tauri/binaries/` 目录存在，且 `.gitkeep` 保留，文档中说明了 FFmpeg 二进制放置位置。
- [ ] 1.3 `Cargo.toml` 中包含 `tauri-plugin-shell = "2"`。

### 后端转换器
- [ ] 2.1 `src-tauri/src/converters/audio.rs` 存在且 <400 行。
- [ ] 2.2 `convert` 函数签名符合 §5 标准命令签名。
- [ ] 2.3 支持音频输入扩展：`mp3`, `wav`, `flac`, `aac`, `ogg`, `m4a`, `opus`。
- [ ] 2.4 支持视频输入扩展：`mp4`, `mkv`, `avi`, `mov`, `webm`，且仅允许输出 `gif`。
- [ ] 2.5 调用 FFmpeg 侧车进行转换，命令参数正确。
- [ ] 2.6 使用临时文件 + 原子拷贝，转换后清理临时文件。
- [ ] 2.7 发射进度事件（至少 0% / 50% / 100%）。
- [ ] 2.8 不支持的格式对返回 `UNSUPPORTED_FORMAT`，FFmpeg 失败返回 `CONVERSION_FAILED`。

### 命令路由
- [ ] 3.1 `src-tauri/src/commands/mod.rs` 中将音频/视频扩展路由到 `converters::audio::convert`。
- [ ] 3.2 `convert_file` 命令返回类型仍为 `Result<ConvertResult, ConvertError>`。

### 前端注册表
- [ ] 4.1 `src/lib/formats.ts` 中音频输入的目标格式包含所有音频格式 + GIF。
- [ ] 4.2 `src/lib/formats.ts` 中视频输入的目标格式仅包含 GIF。
- [ ] 4.3 `getFormatCategory` 正确返回 `audio` / `video` 类别。

### 测试与构建
- [ ] 5.1 `converters/audio.rs` 至少包含 2 个测试（happy path + unsupported format）。
- [ ] 5.2 `cargo test` 全部通过（无新增失败）。
- [ ] 5.3 `npm test -- --run` 全部通过。
- [ ] 5.4 `npx tsc --noEmit` 无错误。

### 文档
- [ ] 6.1 `README.md` 已新增音频/视频 → GIF 支持矩阵。

### 代码质量
- [ ] 7.1 无新增生产 Rust `unwrap()`。
- [ ] 7.2 无新增 TypeScript `any`。
- [ ] 7.3 单文件未超过 400 行。

## 预期文件树（新增/修改）
```
all to all/
├── README.md
├── src-tauri/
│   ├── Cargo.toml                    # 确保 tauri-plugin-shell 已添加
│   ├── tauri.conf.json               # 侧车配置
│   └── src/
│       ├── commands/mod.rs             # 新增音频/视频路由
│       └── converters/
│           ├── mod.rs                # 添加 pub mod audio;
│           └── audio.rs              # 新增
└── src/
    ├── lib/formats.ts                # 更新音频/视频目标格式
    └── lib/tauri.ts                  # 如有需要更新注释/类型
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```markdown
# Check 10 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
1.1 侧车配置 ... ✅/❌（备注）
1.2 binaries 目录 ... ✅/❌
1.3 Cargo.toml ... ✅/❌
2.1-2.8 转换器实现 ... ✅/❌
3.1-3.2 命令路由 ... ✅/❌
4.1-4.3 前端注册表 ... ✅/❌
5.1-5.4 测试与构建 ... ✅/❌
6.1 README ... ✅/❌
7.1-7.3 代码质量 ... ✅/❌

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 继续修复）
```
