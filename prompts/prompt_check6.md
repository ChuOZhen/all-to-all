# Check 6 — Multiple Images → PDF 检查

## 检查范围
- `src-tauri/src/converters/image_to_pdf.rs` 实现与测试。
- `src-tauri/src/converters/mod.rs` 子模块声明。
- `src-tauri/src/commands/mod.rs` 新增 `convert_images_to_pdf` 命令。
- `src-tauri/src/lib.rs` 命令注册更新。
- `src/lib/tauri.ts` 新增 `convertImagesToPdf` 封装。
- `src/hooks/useConversion.ts` 图像到 PDF 逻辑绑定。
- `README.md`。
- 编译与测试结果。

## 检查清单

### 环境与编译
- [ ] 6.1 `cargo check` / `cargo build` 无错误。
- [ ] 6.2 `npm run build`、`tsc --noEmit`、`vitest` 保持通过。

### 图像到 PDF 转换器
- [ ] 6.3 `src-tauri/src/converters/image_to_pdf.rs` 存在公开函数 `convert_images_to_pdf`，签名正确。
- [ ] 6.4 支持 1 张或多张图片生成 PDF。
- [ ] 6.5 A4 页面，图片保持纵横比居中。
- [ ] 6.6 输入为空时返回 `CONVERSION_FAILED`。
- [ ] 6.7 SVG 输入返回 `UNSUPPORTED_FORMAT`。
- [ ] 6.8 不支持的图片格式或目标格式非 PDF 返回 `UNSUPPORTED_FORMAT`。
- [ ] 6.9 文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 6.10 使用临时文件 + `atomic_copy`；失败清理临时文件。
- [ ] 6.11 转换过程中 emit 进度事件。
- [ ] 6.12 生产代码无 `unwrap()`。

### Tauri 命令
- [ ] 6.13 `src-tauri/src/converters/mod.rs` 新增 `pub mod image_to_pdf;`。
- [ ] 6.14 `src-tauri/src/commands/mod.rs` 新增 `convert_images_to_pdf` 命令。
- [ ] 6.15 `src-tauri/src/lib.rs` 注册 `convert_images_to_pdf`。

### 前端封装与绑定
- [ ] 6.16 `src/lib/tauri.ts` 新增 `convertImagesToPdf(inputPaths, outputPath, options)` typed wrapper。
- [ ] 6.17 `useConversion.ts` 在目标格式为 PDF 且全部排队项为图片时调用 `convertImagesToPdf`。
- [ ] 6.18 `useConversion.ts` 非 PDF/非图片路径仍保持原有逻辑。

### 测试
- [ ] 6.19 `cargo test` 至少包含三项 Rust 测试：单图→PDF、多图→PDF、SVG unsupported。
- [ ] 6.20 `vitest` 前端测试全部通过。

### 文档与规范
- [ ] 6.21 `README.md` 已更新 Multiple images → PDF 状态。
- [ ] 6.22 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
src-tauri/src/converters/mod.rs                (modified)
src-tauri/src/converters/image_to_pdf.rs       (new)
src-tauri/src/commands/mod.rs                  (modified)
src-tauri/src/lib.rs                           (modified)
src/lib/tauri.ts                               (modified)
src/hooks/useConversion.ts                     (modified)
README.md                                      (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 6 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
6.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
