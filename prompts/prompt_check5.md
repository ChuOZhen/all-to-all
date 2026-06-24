# Check 5 — Archive Creation 检查

## 检查范围
- `src-tauri/Cargo.toml` 依赖变更。
- `src-tauri/src/converters/archive.rs` 实现与测试。
- `src-tauri/src/commands/mod.rs` 新增 `create_archive` 命令与注册。
- `src-tauri/src/lib.rs` 命令注册更新。
- `src/lib/tauri.ts` 新增 `createArchive` 封装。
- `src/lib/formats.ts` 与 `useConversion.ts` 归档逻辑绑定。
- `README.md`。
- 编译与测试结果。

## 检查清单

### 依赖与环境
- [ ] 5.1 `src-tauri/Cargo.toml` 已添加 `zip`、`tar`、`flate2`。
- [ ] 5.2 `cargo check` / `cargo build` 无错误。
- [ ] 5.3 `npm run build`、`tsc --noEmit`、`vitest` 保持通过。

### 归档转换器
- [ ] 5.4 `src-tauri/src/converters/archive.rs` 存在公开函数 `create_archive`，签名正确。
- [ ] 5.5 支持生成 `ZIP`。
- [ ] 5.6 支持生成 `TAR.GZ`。
- [ ] 5.7 输入为空时返回 `CONVERSION_FAILED`。
- [ ] 5.8 不支持的归档格式返回 `UNSUPPORTED_FORMAT`。
- [ ] 5.9 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 5.10 生产代码无 `unwrap()`。

### Tauri 命令
- [ ] 5.11 `src-tauri/src/converters/mod.rs` 新增 `pub mod archive;`。
- [ ] 5.12 `src-tauri/src/commands/mod.rs` 新增 `create_archive` 命令。
- [ ] 5.13 `src-tauri/src/lib.rs` 注册 `create_archive`（`generate_handler![convert_file, create_archive]`）。

### 前端封装与绑定
- [ ] 5.14 `src/lib/tauri.ts` 新增 `createArchive(inputPaths, outputPath, options)` typed wrapper。
- [ ] 5.15 `src/lib/formats.ts` 新增 `ARCHIVE_TARGET_FORMATS = ["ZIP", "TAR.GZ"]` 并加入 `GLOBAL_TARGET_FORMATS`。
- [ ] 5.16 `useConversion.ts` 在全局目标为 ZIP/TAR.GZ 时调用 `createArchive`。
- [ ] 5.17 非归档目标仍按原有单文件转换逻辑执行。

### 测试
- [ ] 5.18 `cargo test` 至少包含三项 Rust 测试：ZIP happy path、TAR.GZ happy path、unsupported format。
- [ ] 5.19 `vitest` 前端测试全部通过。

### 文档与规范
- [ ] 5.20 `README.md` supported formats 已新增 Archive 部分。
- [ ] 5.21 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
src-tauri/Cargo.toml                           (modified)
src-tauri/src/converters/mod.rs                (modified)
src-tauri/src/converters/archive.rs            (new)
src-tauri/src/commands/mod.rs                  (modified)
src-tauri/src/lib.rs                           (modified)
src/lib/tauri.ts                               (modified)
src/lib/formats.ts                             (modified)
src/hooks/useConversion.ts                     (modified)
README.md                                      (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 5 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
5.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
