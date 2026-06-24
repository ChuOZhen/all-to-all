# Phase 2 — Image Conversion Engine（Raster ↔ Raster + SVG → PNG/JPG）

## 本轮目标
使用 Rust `image` 与 `resvg` 实现图像转换引擎，通过现有 `convert_file` Tauri 命令暴露给前端；更新格式注册表与 `FileRow` 目标格式选择；补充 Rust 单元测试。实现后，`JPG/PNG/WebP/BMP/TIFF/GIF/AVIF ↔ any` 以及 `SVG → PNG/JPG` 的转换在桌面端可用。

## 上下文
引用 `CLAUDE.md`：
- §4 Format Registry — Image： raster 格式互转 + SVG→PNG/JPG，quality 参数（lossy 格式），Phase 1。
- §5 IPC Command Contract：`convert_file` 标准签名、`ConvertOptions`、`ProgressEvent`、`ConvertError` 错误码。
- §8 Conversion Pipeline Rules：先校验格式/大小/完整性、临时文件、进度事件（最小 5%）、输出路径默认同目录。
- §13 Code Quality Rules：生产代码禁止 `unwrap`、所有命令返回 `Result<T, ConvertError>`、每个 converter 模块必须有 happy path + error path 单元测试、单文件 <400 行。
- §14 Agent Workflow：在 `src-tauri/src/converters/<module>.rs` 实现 converter → 在 `src-tauri/src/commands/<module>.rs` 暴露命令 → `src/lib/tauri.ts` 封装 → `src/lib/formats.ts` 更新注册表 → UI 绑定 → 测试 → README。

当前已完成状态（Round 1 ✅）：
- 项目脚手架、UI、Zustand store、Vitest 测试均已就位。
- `src-tauri/src/commands/mod.rs` 中 `convert_file` 为 placeholder，返回 `ENGINE_MISSING`。
- `src/lib/formats.ts` 仅有 `GLOBAL_TARGET_FORMATS` / `FILE_TARGET_FORMATS` 占位。
- `src/components/converter/FileRow.tsx` 直接使用 `FILE_TARGET_FORMATS`。
- `src/hooks/useConversion.ts` 在浏览器 dev 模式模拟转换，Tauri 环境调用真实 `convert_file`。

## 任务清单

### 1. Rust 依赖（`src-tauri/Cargo.toml`）
在 `[dependencies]` 新增：
```toml
image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp", "bmp", "tiff", "gif", "avif"] }
resvg = "0.42"
tiny-skia = "0.11"
```
在 `[dev-dependencies]` 新增：
```toml
tempfile = "3"
```

### 2. 通用工具模块
- `src-tauri/src/utils/file.rs`
  - `ensure_parent_dir(path: &Path) -> Result<(), ConvertError>`
  - `temp_output_path(input_path: &Path, target_ext: &str) -> Result<PathBuf, ConvertError>`：基于输入文件名 stem 与目标扩展名，生成 OS 临时目录下的路径。
  - `atomic_copy(from: &Path, to: &Path) -> Result<(), ConvertError>`：先 `std::fs::copy` 到临时目标同目录，再用 `std::fs::rename` 覆盖（保证写入原子性）。
- `src-tauri/src/utils/progress.rs`
  - `emit_progress(app: &AppHandle, job_id: &str, percent: u8, stage: &str)`：emit 事件名 `"conversion-progress"`，payload `{ jobId, percent, stage }`。
- 更新 `src-tauri/src/utils/mod.rs`，暴露 `file` 与 `progress` 子模块。

### 3. 图像转换器 `src-tauri/src/converters/image.rs`
实现公开函数：
```rust
pub async fn convert(
    app: &tauri::AppHandle,
    job_id: &str,
    input_path: &Path,
    output_path: &Path,
    options: &ConvertOptions,
) -> Result<ConvertResult, ConvertError>
```
功能要求：
- 校验输入文件存在；读取元数据，若文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- 从扩展名判断输入格式与目标格式（不区分大小写）。
- 支持矩阵：
  - Raster 输入（PNG/JPG/JPEG/WEBP/BMP/TIFF/GIF/AVIF） → PNG/JPG/JPEG/WEBP/BMP/TIFF/GIF/AVIF 任意输出。
  - SVG 输入 → PNG/JPG/JPEG。
  - 其他组合返回 `UNSUPPORTED_FORMAT`（如 raster → SVG）。
- 进度事件：0% “Reading”、50% “Encoding”、100% “Writing”。
- 写入 OS 临时目录的临时文件，成功后通过 `atomic_copy` 复制到 `output_path`；若失败清理临时文件。
- 输出目录不存在时自动创建。
- Raster 转换：使用 `image::open(input_path)` 得到 `DynamicImage`，再按目标格式编码：
  - PNG：`ImageOutputFormat::Png`
  - JPEG：`ImageOutputFormat::Jpeg(quality)`，quality 来自 `options.quality`，限制 1–100，默认 85。
  - WEBP：优先使用 `ImageOutputFormat::WebP`；若 `image`  crate 需要显式 quality，使用 `image::codecs::webp::WebPEncoder`。
  - BMP/TIFF/GIF/AVIF：对应 `ImageOutputFormat`。
- SVG 转换：
  - 读取 SVG 文本。
  - 使用 `resvg::usvg::Tree::from_str` 解析（按最新 `resvg` API 调整）。
  - `resvg::render` 渲染到 `tiny-skia::Pixmap`。
  - 目标 PNG：直接 `pixmap.encode_png()` 写入。
  - 目标 JPG：将 pixmap 像素数据转为 `image::DynamicImage`，再用 JPEG 编码。
- 返回 `ConvertResult { output_path, duration_ms }`。

### 4. Tauri 命令调度（`src-tauri/src/commands/mod.rs`）
- 在 `ConvertOptions` 中增加可选字段 `job_id: Option<String>`（保持 camelCase serde 映射）。
- 更新 `convert_file` 签名，注入 `app: tauri::AppHandle`：
  ```rust
  pub async fn convert_file(
      app: tauri::AppHandle,
      input_path: String,
      output_path: String,
      options: ConvertOptions,
  ) -> Result<ConvertResult, ConvertError>
  ```
- 根据 `input_path` 扩展名判断类别：
  - 图片/SVG → 调用 `converters::image::convert`。
  - 其他 → 返回 `ConvertError::unsupported_format("Only image conversions are implemented in Phase 2")`。
- 使用 `options.job_id` 作为进度事件 `jobId`；若缺失，回退到空字符串或 `input_path`。

### 5. 格式注册表与 UI 绑定
- `src/lib/formats.ts`：
  - 新增 `IMAGE_TARGET_FORMATS = ["PNG", "JPG", "WEBP", "BMP", "TIFF", "GIF", "AVIF"]`。
  - 新增 `SVG_TARGET_FORMATS = ["PNG", "JPG"]`。
  - 新增函数 `getTargetFormatsForFile(fileName: string): string[]`，按扩展名类别返回合适的目标格式数组；非图片文件暂时回退 `FILE_TARGET_FORMATS`。
  - （可选）将 `GLOBAL_TARGET_FORMATS` 收窄为 Phase 1 实际支持的输出格式列表。
- `src/components/converter/FileRow.tsx`：
  - 将 `FILE_TARGET_FORMATS` 替换为 `getTargetFormatsForFile(item.name)`，使每张图片的目标格式与输入类型匹配。
- `src/hooks/useConversion.ts`：
  - 调用 `convertFile` 时传入 `jobId: item.id`，确保后端进度事件能被前端正确匹配。
  - 保持浏览器 dev 模式下的模拟逻辑不变。
  - 保持 `outputPath` 按目标格式扩展名生成并传入后端。

### 6. Rust 单元测试（`src-tauri/src/converters/image.rs` 的 `#[cfg(test)]`）
至少两项：
- `test_png_to_jpg_happy`：
  - 用 `tempfile::TempDir` 创建临时目录。
  - 用 `image` crate 生成 10×10 RGB PNG 并保存。
  - 调用 `convert` 转为 JPG。
  - 断言输出文件存在、扩展名为 `.jpg`、大小 > 0、`duration_ms > 0`。
- `test_unsupported_raster_to_svg`：
  - 生成临时 PNG，尝试以 `target_format = "SVG"` 转换。
  - 断言返回 `ConvertError`，code 为 `UNSUPPORTED_FORMAT`。

### 7. README
- 更新 `README.md` 的 supported formats 表格，加入图像 raster 互转与 SVG → PNG/JPG。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，新增依赖无编译错误。
- [ ] `cargo test` 通过图像转换 happy path 与 unsupported format 两个单元测试。
- [ ] `convert_file` 命令对图片输入调用 `converters::image::convert`，返回正确的 `output_path` 与 `duration_ms`。
- [ ] 转换过程中 emit 进度事件：0%、50%、100%。
- [ ] 文件大小超过 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 临时文件写入失败或转换失败时清理临时文件。
- [ ] `src/lib/formats.ts` 新增 `getTargetFormatsForFile`；`FileRow` 使用它显示目标格式。
- [ ] `useConversion` 传入 `jobId: item.id`。
- [ ] `npm run build` / `tsc --noEmit` / `vitest` 保持通过。
- [ ] `README.md` 已更新。
- [ ] 生产 Rust 代码无 `unwrap`，TS 无 `any`，组件均为函数组件，单文件 <400 行。

## 注意事项
- 生产代码禁止 `unwrap()`；测试代码可以使用 `unwrap()` 或 `?`。
- 保持浏览器 dev 模拟逻辑，便于在 `cargo tauri dev` 之外快速预览 UI。
- AVIF 若因系统缺少依赖导致 `image` crate 编译失败，可先关闭 AVIF 编码/解码，在报告中说明。
- SVG 渲染不必须支持所有高级特性（文字、滤镜），基本形状/路径正确即可。
- 本轮只实现图像转换，不要混入文档/音频/视频/归档转换。
