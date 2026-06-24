# Check 4 — Document Conversion 检查

## 检查范围
- `src-tauri/Cargo.toml` 依赖变更。
- `src-tauri/src/converters/document.rs` 实现与测试。
- `src-tauri/src/converters/mod.rs` 子模块声明。
- `src-tauri/src/commands/mod.rs` 命令分发更新。
- `src/lib/formats.ts` 文档格式注册表更新。
- `README.md`。
- 编译与测试结果。

## 检查清单

### 依赖与环境
- [ ] 4.1 `src-tauri/Cargo.toml` 已添加 `printpdf`、`pulldown-cmark`、`html2md`。
- [ ] 4.2 `cargo check` / `cargo build` 无错误。
- [ ] 4.3 `npm run build`、`tsc --noEmit`、`vitest` 保持通过。

### 文档转换器
- [ ] 4.4 `src-tauri/src/converters/document.rs` 存在公开函数 `convert`，签名正确。
- [ ] 4.5 支持 `TXT → PDF`。
- [ ] 4.6 支持 `Markdown → HTML`。
- [ ] 4.7 支持 `HTML → Markdown`。
- [ ] 4.8 不支持的格式对返回 `UNSUPPORTED_FORMAT`（如 `MD → PDF`、`HTML → PDF`）。
- [ ] 4.9 文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 4.10 使用临时文件 + `atomic_copy`；失败时清理临时文件。
- [ ] 4.11 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 4.12 生产代码无 `unwrap()`。

### Tauri 命令分发
- [ ] 4.13 `src-tauri/src/converters/mod.rs` 新增 `pub mod document;`。
- [ ] 4.14 `src-tauri/src/commands/mod.rs` 新增 `DOCUMENT_INPUT_EXTS` 常量。
- [ ] 4.15 `convert_file` 对文档扩展名路由到 `converters::document::convert`。
- [ ] 4.16 图片、数据、文档以外的输入仍返回 `UNSUPPORTED_FORMAT`。

### 前端格式注册表
- [ ] 4.17 `src/lib/formats.ts` 新增 `TXT_TARGET_FORMATS`、`MD_TARGET_FORMATS`、`HTML_TARGET_FORMATS`。
- [ ] 4.18 `getTargetFormatsForFile(fileName)` 对 TXT 返回 PDF。
- [ ] 4.19 `getTargetFormatsForFile(fileName)` 对 MD/MARKDOWN 返回 HTML。
- [ ] 4.20 `getTargetFormatsForFile(fileName)` 对 HTML 返回 MD。
- [ ] 4.21 `FileRow.tsx` 仍使用 `getTargetFormatsForFile`，无硬编码格式列表。

### 测试
- [ ] 4.22 `cargo test` 至少包含四项 Rust 测试：TXT→PDF、MD→HTML、HTML→MD、unsupported format。
- [ ] 4.23 `vitest` 前端测试全部通过。

### 文档与规范
- [ ] 4.24 `README.md` supported formats 已新增 Document 部分。
- [ ] 4.25 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
src-tauri/Cargo.toml                           (modified)
src-tauri/src/converters/mod.rs                (modified)
src-tauri/src/converters/document.rs           (new)
src-tauri/src/commands/mod.rs                  (modified)
src/lib/formats.ts                             (modified)
README.md                                      (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 4 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
4.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
