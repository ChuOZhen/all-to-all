# Phase 5 — Archive Creation（Files → ZIP / TAR.GZ）

## 本轮目标
实现归档文件创建功能：将选中的多个文件打包为 `ZIP` 或 `TAR.GZ`。新增 `create_archive` Tauri 命令与前端封装；在全局目标格式中加入 ZIP/TAR.GZ；点击 “Convert All” 时根据全局目标调用归档命令；补充 Rust 单元测试与 README 更新。

## 上下文
引用 `CLAUDE.md`：
- §4 Format Registry — Archive：Files → ZIP（`zip` crate）、Files → TAR.GZ（`flate2` + `tar`），Phase 1。
- §5 IPC Command Contract：`convert_file` 为单文件命令；本轮新增多文件归档命令 `create_archive`，仍使用 `ConvertOptions` 携带目标格式。
- §8 Conversion Pipeline Rules：校验、临时文件、进度事件、失败清理。
- §13 Code Quality Rules：无 `unwrap`、命令返回 `Result<T, ConvertError>`、模块测试 happy + error path、单文件 <400 行。
- §14 Agent Workflow：converter → command → formats.ts → UI → tests → README。

当前已完成状态（Round 4 ✅）：
- 图像、数据/代码、文档转换均已实现并接入 `convert_file`。
- `src-tauri/src/utils/file.rs` / `progress.rs` 已提供通用工具。
- `src-tauri/src/commands/mod.rs` 已按扩展名分发图片/数据/文档请求。
- 全局目标格式 `GLOBAL_TARGET_FORMATS` 目前只包含图像/数据输出格式，不包含归档格式。

## 任务清单

### 1. Rust 依赖（`src-tauri/Cargo.toml`）
在 `[dependencies]` 新增：
```toml
zip = { version = "0.6", default-features = false, features = ["deflate"] }
tar = "0.4"
flate2 = "1"
```

### 2. 归档转换器 `src-tauri/src/converters/archive.rs`
实现公开函数：
```rust
pub async fn create_archive(
    app: &tauri::AppHandle,
    job_id: &str,
    input_paths: &[std::path::PathBuf],
    output_path: &std::path::Path,
    options: &crate::commands::ConvertOptions,
) -> Result<crate::commands::ConvertResult, crate::commands::ConvertError>
```

功能要求：
- 校验 `input_paths` 非空；若为空返回 `CONVERSION_FAILED`。
- 校验每个输入路径存在且为文件（本轮暂不支持目录递归；若遇到目录返回 `UNSUPPORTED_FORMAT` 或 `CONVERSION_FAILED` 并说明）。
- 根据 `options.target_format`（不区分大小写）决定归档类型：
  - `ZIP`：使用 `zip` crate，默认压缩 deflate。
  - `TAR.GZ` / `TARGZ`：使用 `tar` + `flate2::GzEncoder` 生成 `.tar.gz`。
  - 其他返回 `UNSUPPORTED_FORMAT`。
- 进度事件：0% “Packing”、50% 所有文件加入归档后、100% “Writing”。
- 写入 `output_path`（直接写入目标路径，不需要 `atomic_copy`，因为归档是新生成文件；但仍建议先写入临时文件再 rename 到目标路径）。
- 返回 `ConvertResult { output_path, duration_ms }`。

#### ZIP 实现要点
- 创建 `zip::ZipWriter<File>`。
- 遍历 `input_paths`，对每个文件：
  - 打开文件读取内容。
  - 使用 `zip::write::FileOptions::default().compression_method(CompressionMethod::Deflated)`。
  - 调用 `zip.start_file(filename, options)` + `zip.write_all(&bytes)`。
- `zip.finish()` 后关闭 writer。

#### TAR.GZ 实现要点
- 创建输出文件。
- 使用 `flate2::write::GzEncoder::new(output_file, Compression::default())`。
- 创建 `tar::Builder::new(gz_encoder)`。
- 遍历 `input_paths`，对每个文件调用 `tar.append_path_with_name(path, filename)`。
- `tar.finish()`，然后 `gz.finish()`。

### 3. Tauri 命令（`src-tauri/src/commands/mod.rs`）
- 新增命令：
  ```rust
  #[tauri::command]
  pub async fn create_archive(
      app: tauri::AppHandle,
      input_paths: Vec<String>,
      output_path: String,
      options: ConvertOptions,
  ) -> Result<ConvertResult, ConvertError>
  ```
- 将 `input_paths` 转为 `Vec<PathBuf>`，调用 `crate::converters::archive::create_archive(...)`。
- 在 `lib.rs` 中注册 `create_archive` 命令：`tauri::generate_handler![convert_file, create_archive]`。

### 4. 前端封装（`src/lib/tauri.ts`）
- 新增 `createArchive` 函数：
  ```typescript
  export async function createArchive(
    inputPaths: string[],
    outputPath: string,
    options: ConvertOptions,
  ): Promise<ConvertResult>
  ```
- 内部调用 Tauri 命令 `"create_archive"`。

### 5. 格式注册表与 UI 绑定
- `src/lib/formats.ts`：
  - 新增 `ARCHIVE_TARGET_FORMATS = ["ZIP", "TAR.GZ"]`。
  - 将 `ARCHIVE_TARGET_FORMATS` 追加到 `GLOBAL_TARGET_FORMATS` 中。
  - `getTargetFormatsForFile` 对归档输入（ZIP/TAR/TAR.GZ/GZ/7Z）可以返回空数组或仅回退（目前暂不提供归档解包，仅提供打包）。
- `src/components/converter/GlobalControls.tsx`：
  - 已使用 `GLOBAL_TARGET_FORMATS`，应自动显示 ZIP/TAR.GZ；本轮无需改动。
- `src/hooks/useConversion.ts`：
  - 在 `convertAll` 中检测当前全局目标格式：
    - 若为 `"ZIP"` 或 `"TAR.GZ"`，则收集所有 `queued` 状态文件的 `inputPath`，调用 `createArchive`。
    - 归档命令执行期间更新第一个排队项的状态为 `converting` / `completed`，并在出错时标记 `error`。
    - 非归档目标仍按原有单文件转换逻辑执行。
  - 在 `convertSingle` 中，如果目标格式是 ZIP/TAR.GZ，直接返回（因为归档由 `convertAll` 统一处理）或返回一个空操作。

### 6. Rust 单元测试（`src-tauri/src/converters/archive.rs` 的 `#[cfg(test)]`）
至少三项：
- `test_create_zip_happy`：创建两个临时文件，调用 `create_archive` 生成 ZIP，验证 ZIP 文件存在，并用 `zip::ZipArchive` 读取其中文件数量与名称。
- `test_create_tar_gz_happy`：同上，验证生成的 `.tar.gz` 可用 `tar::Archive<flate2::read::GzDecoder>` 读取。
- `test_unsupported_archive_format`：目标格式为 "7Z" 时返回 `UNSUPPORTED_FORMAT`。

### 7. README
- 在 `README.md` supported formats 表格中新增 Archive 部分，列出 Files → ZIP / TAR.GZ。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，新增依赖无编译错误。
- [ ] `cargo test` 通过 ZIP、TAR.GZ happy path 与 unsupported format 单元测试。
- [ ] `create_archive` 命令正确创建 ZIP / TAR.GZ，包含所有输入文件。
- [ ] 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] `src/lib/tauri.ts` 新增 `createArchive` typed wrapper。
- [ ] `useConversion.ts` 在全局目标为 ZIP/TAR.GZ 时调用 `createArchive`。
- [ ] `GLOBAL_TARGET_FORMATS` 包含 ZIP 与 TAR.GZ。
- [ ] `npm run build` / `tsc --noEmit` / `vitest` 保持通过。
- [ ] `README.md` 已更新。
- [ ] 生产 Rust 代码无 `unwrap`，TS 无 `any`，组件均为函数组件，单文件 <400 行。

## 注意事项
- 生产代码禁止 `unwrap()`；测试代码可以。
- 本轮只实现“文件 → 归档”，暂不支持归档解包或目录递归。
- 归档命令直接生成新文件，不需要像单文件转换那样按输入扩展名分发，而是通过目标格式判断。
- 保持浏览器 dev 模拟逻辑：在浏览器 dev 模式下，`convertAll` 遇到归档目标仍可走模拟路径或给出提示。
- 不要混入 Phase 2+ 的音频/视频/字体/文档（LibreOffice）等功能。
