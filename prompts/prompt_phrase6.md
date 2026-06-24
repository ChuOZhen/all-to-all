# Phase 6 — Multiple Images → PDF

## 本轮目标
实现将多张图片合并/转换为单一 PDF 的功能：新增 `convert_images_to_pdf` Tauri 命令，使用 `printpdf` 将 1 张或多张图片生成 PDF；更新前端 `useConversion` 在全局/批量目标为 PDF 且输入均为图片时调用该命令；补充 Rust 单元测试与 README。

## 上下文
引用 `CLAUDE.md`：
- §4 Format Registry — Image：Multiple images → PDF，`printpdf` crate，Phase 1。
- §5 IPC Command Contract：标准 `ConvertOptions`、`ConvertResult`、`ConvertError`、进度事件。
- §8 Conversion Pipeline Rules：校验、临时文件、进度、失败清理。
- §13 Code Quality Rules：无 `unwrap`、命令返回 `Result<T, ConvertError>`、模块测试 happy + error path、单文件 <400 行。
- §14 Agent Workflow：converter → command → formats.ts → UI → tests → README。

当前已完成状态（Round 5 ✅）：
- 图像、数据/代码、文档转换、归档创建均已实现。
- `src-tauri/src/utils/file.rs` / `progress.rs` 已提供通用工具。
- `src-tauri/src/commands/mod.rs` 已注册 `convert_file` 和 `create_archive`。
- `src/lib/formats.ts` 的 `GLOBAL_TARGET_FORMATS` 已包含 `PDF`。
- `src/hooks/useConversion.ts` 已处理归档目标（ZIP/TAR.GZ）的批量调用。

## 任务清单

### 1. Rust 依赖
`printpdf` 已在 Phase 4 添加，`image` 已在 Phase 2 添加。确认 `src-tauri/Cargo.toml` 中已有即可，本轮无需新增依赖。

### 2. 图像到 PDF 转换器 `src-tauri/src/converters/image_to_pdf.rs`
实现公开函数：
```rust
pub async fn convert_images_to_pdf(
    app: &tauri::AppHandle,
    job_id: &str,
    input_paths: &[std::path::PathBuf],
    output_path: &std::path::Path,
    options: &crate::commands::ConvertOptions,
) -> Result<crate::commands::ConvertResult, crate::commands::ConvertError>
```

功能要求：
- 校验 `input_paths` 非空；若为空返回 `CONVERSION_FAILED`。
- 校验每个输入路径存在、为文件，且扩展名为受支持的图片格式（PNG/JPG/JPEG/WEBP/BMP/TIFF/TIF/GIF）。SVG 不支持直接转为 PDF（返回 `UNSUPPORTED_FORMAT`）。
- 使用 `printpdf` 创建 PDF：
  - A4 页面尺寸（可调用 `printpdf::Mm` 或 `printpdf::Page::new(...)` 的标准 A4 构造）。
  - 对每张图片：
    - 用 `image::open(path)` 读取。
    - 转为 RGB/RGBA（如需要）。
    - 用 `printpdf::Image::from_dynamic_image(&img)` 创建 PDF 图像对象。
    - 添加新页面，`doc.add_page(Page::new(...))`。
    - 计算缩放比例，使图片按原比例fit到A4页面内（保留边距）。
    - 使用 `image.add_to_layer(layer, ImageTransform { translate_x, translate_y, scale_x, scale_y, ... })` 绘制。
  - 完成后保存到临时文件，再 `atomic_copy` 到 `output_path`。
- 进度事件：0% “Reading”，每张图片处理完成后 emit `(i + 1) / N * 100`（至少保证最后 100%）。
- 文件大小 > 500 MB 的单张图片返回 `FILE_TOO_LARGE`。
- 不支持的图片格式或目标格式非 PDF 返回 `UNSUPPORTED_FORMAT`。
- 临时文件写入失败清理临时文件。

### 3. Tauri 命令（`src-tauri/src/commands/mod.rs`）
- 新增命令：
  ```rust
  #[tauri::command]
  pub async fn convert_images_to_pdf(
      app: tauri::AppHandle,
      input_paths: Vec<String>,
      output_path: String,
      options: ConvertOptions,
  ) -> Result<ConvertResult, ConvertError>
  ```
- 内部将 `input_paths` 转为 `Vec<PathBuf>`，调用 `crate::converters::image_to_pdf::convert_images_to_pdf(...)`。
- 在 `src-tauri/src/converters/mod.rs` 中新增 `pub mod image_to_pdf;`。
- 在 `src-tauri/src/lib.rs` 中注册 `convert_images_to_pdf`：`tauri::generate_handler![convert_file, create_archive, convert_images_to_pdf]`。

### 4. 前端封装（`src/lib/tauri.ts`）
- 新增 typed wrapper：
  ```typescript
  export async function convertImagesToPdf(
    inputPaths: string[],
    outputPath: string,
    options: ConvertOptions,
  ): Promise<ConvertResult>
  ```
- 调用 Tauri 命令 `"convert_images_to_pdf"`。

### 5. 使用 `useConversion.ts` 触发图像到 PDF
- 修改 `convertAll`：
  - 收集所有 `queued` 状态项。
  - 判断目标格式（取第一个排队项的 `targetFormat`，因为全局目标会同步到每个项）。
  - 如果目标格式是 `"PDF"` 且所有排队项都是图片（可通过 `getFormatCategory(item.name) === "image"` 判断）：
    - 收集所有 `inputPath`。
    - 计算 `outputPath`（例如第一个文件所在目录 + `combined.pdf`）。
    - 调用 `convertImagesToPdf(inputPaths, outputPath, { targetFormat: "PDF", quality: settings.defaultQuality })`。
    - 更新第一个排队项状态为 `converting` / `completed` / `error`。
    - 在 `addEntry` 历史记录中记录合并后的 PDF。
  - 否则保持原有逻辑（ZIP/TAR.GZ 归档或单文件转换）。
- 修改 `convertSingle`：
  - 如果目标格式是 `"PDF"` 且输入是图片，直接返回（避免与批量命令冲突；批量逻辑在 `convertAll` 中处理）。
  - 非图片 + PDF 仍走原有 `convert_file` 文档转换路径。

### 6. Rust 单元测试（`src-tauri/src/converters/image_to_pdf.rs` 的 `#[cfg(test)]`）
至少三项：
- `test_single_image_to_pdf_happy`：创建一张临时 PNG，调用 `convert_images_to_pdf`，验证输出 PDF 存在、大小 > 0、文件头包含 `%PDF`。
- `test_multiple_images_to_pdf_happy`：创建两张临时 PNG，验证输出 PDF 存在且有效。
- `test_unsupported_svg_to_pdf`：尝试将 SVG 作为输入，期望返回 `UNSUPPORTED_FORMAT`。

### 7. README
- 在 `README.md` supported formats 中 Image 部分标注 “Multiple images → PDF (printpdf)” 已完成。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，无新增依赖错误。
- [ ] `cargo test` 通过单图/多图转 PDF happy path 与 SVG unsupported 单元测试。
- [ ] `convert_images_to_pdf` 命令正确生成 PDF，包含所有输入图片页面。
- [ ] 转换过程中 emit 进度事件。
- [ ] `src/lib/tauri.ts` 新增 `convertImagesToPdf` typed wrapper。
- [ ] `useConversion.ts` 在目标 PDF + 全部图片时调用 `convertImagesToPdf`。
- [ ] `npm run build` / `tsc --noEmit` / `vitest` 保持通过。
- [ ] `README.md` 已更新。
- [ ] 生产 Rust 代码无 `unwrap`，TS 无 `any`，组件均为函数组件，单文件 <400 行。

## 注意事项
- 生产代码禁止 `unwrap()`；测试代码可以。
- 图片绘制到 A4 页面时保持纵横比，居中显示。
- 保持浏览器 dev 模拟逻辑不变。
- 本轮只实现多图 → PDF，不要混入 Phase 2+ 功能。
