# Check 2 — Image Conversion Engine 检查

## 检查范围
- `src-tauri/Cargo.toml` 依赖变更。
- `src-tauri/src/utils/file.rs`、`progress.rs`。
- `src-tauri/src/converters/image.rs` 实现与测试。
- `src-tauri/src/commands/mod.rs` 命令调度与 `ConvertOptions` 变更。
- `src/lib/formats.ts`、`src/components/converter/FileRow.tsx`、`src/hooks/useConversion.ts`。
- `README.md`。
- 编译与测试结果。

## 检查清单

### 依赖与环境
- [ ] 2.1 `src-tauri/Cargo.toml` 已添加 `image`、`resvg`、`tiny-skia` 依赖和 `tempfile` dev-dependency。
- [ ] 2.2 `cargo check` / `cargo build` 无错误。
- [ ] 2.3 `npm run build`、`tsc --noEmit`、`vitest` 保持通过。

### 工具模块
- [ ] 2.4 `src-tauri/src/utils/file.rs` 存在并实现 `ensure_parent_dir`、`temp_output_path`、`atomic_copy`。
- [ ] 2.5 `src-tauri/src/utils/progress.rs` 存在并实现 `emit_progress`，事件名 `"conversion-progress"`，payload 包含 `jobId`、`percent`、`stage`。
- [ ] 2.6 `src-tauri/src/utils/mod.rs` 正确声明 `file`、`progress` 子模块。

### 图像转换器
- [ ] 2.7 `src-tauri/src/converters/image.rs` 存在公开函数 `convert`，签名与 prompt 一致。
- [ ] 2.8 支持 raster 输入（PNG/JPG/JPEG/WEBP/BMP/TIFF/GIF/AVIF） ↔ 上述任意 raster 输出。
- [ ] 2.9 支持 SVG 输入 → PNG/JPG/JPEG。
- [ ] 2.10 不支持的格式对返回 `UNSUPPORTED_FORMAT`（如 PNG→SVG）。
- [ ] 2.11 文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 2.12 转换时使用 OS 临时目录，成功后复制到 `output_path`；失败时清理临时文件。
- [ ] 2.13 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 2.14 JPEG/WEBP 等 lossy 格式使用 `options.quality`（默认 85，范围 1–100）。
- [ ] 2.15 生产代码无 `unwrap()`。

### Tauri 命令
- [ ] 2.16 `src-tauri/src/commands/mod.rs` 中 `ConvertOptions` 包含 `job_id: Option<String>`。
- [ ] 2.17 `convert_file` 签名已注入 `app: tauri::AppHandle`。
- [ ] 2.18 图片/SVG 输入调用 `converters::image::convert`；非图片返回 `UNSUPPORTED_FORMAT`。
- [ ] 2.19 `lib.rs` 仍正确注册 `convert_file`（无需新增命令）。

### 前端格式注册表与 UI
- [ ] 2.20 `src/lib/formats.ts` 新增 `IMAGE_TARGET_FORMATS`、`SVG_TARGET_FORMATS`、`getTargetFormatsForFile(fileName)`。
- [ ] 2.21 `FileRow.tsx` 使用 `getTargetFormatsForFile(item.name)` 替换硬编码 `FILE_TARGET_FORMATS`。
- [ ] 2.22 `useConversion.ts` 调用 `convertFile` 时传入 `jobId: item.id`。
- [ ] 2.23 浏览器 dev 模式仍保持模拟转换逻辑。

### 测试
- [ ] 2.24 `cargo test` 至少包含并两项 Rust 测试：PNG→JPG happy path、PNG→SVG unsupported format。
- [ ] 2.25 `vitest` 前端测试仍全部通过。

### 文档与规范
- [ ] 2.26 `README.md` supported formats 表格已加入图像转换。
- [ ] 2.27 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
src-tauri/Cargo.toml
src-tauri/src/utils/mod.rs
src-tauri/src/utils/file.rs          (new)
src-tauri/src/utils/progress.rs      (new)
src-tauri/src/converters/image.rs     (new)
src-tauri/src/commands/mod.rs         (modified)
src/lib/formats.ts                   (modified)
src/components/converter/FileRow.tsx (modified)
src/hooks/useConversion.ts           (modified)
README.md                            (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 2 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
2.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
