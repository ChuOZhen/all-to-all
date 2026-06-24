# Phase 4 — Document Conversion（TXT → PDF，Markdown ↔ HTML）

## 本轮目标
在 Rust 后端实现文档转换模块：`TXT → PDF`（`printpdf`）、`Markdown → HTML`（`pulldown-cmark`）、`HTML → Markdown`（`html2md`）；通过现有 `convert_file` 命令暴露给前端；更新格式注册表；补充 Rust 单元测试。完成后，用户可以转换文本文档与 Markdown/HTML 文件。

## 上下文
引用 `CLAUDE.md`：
- §4 Format Registry — Document：
  - TXT → PDF：custom Rust，Phase 1
  - Markdown ↔ HTML：`pulldown-cmark`（Rust），Phase 1
- §5 IPC Command Contract：`convert_file` 标准签名、`ConvertOptions`、进度事件、`ConvertError`。
- §8 Conversion Pipeline Rules：校验、临时文件、进度、原子写入、失败清理。
- §13 Code Quality Rules：无 `unwrap`、命令返回 `Result<T, ConvertError>`、模块测试 happy + error path、单文件 <400 行。
- §14 Agent Workflow：converter → command → formats.ts → UI → tests → README。

当前已完成状态（Round 3 ✅）：
- 图像、数据/代码转换已完成并接入 `convert_file` 命令。
- `src-tauri/src/utils/file.rs` / `progress.rs` 已提供通用工具。
- `src-tauri/src/commands/mod.rs` 已按扩展名分发图片、数据请求。
- `src/lib/formats.ts` 的 `getTargetFormatsForFile` 已支持图片、数据；其他文件回退 `FILE_TARGET_FORMATS`。

## 任务清单

### 1. Rust 依赖（`src-tauri/Cargo.toml`）
在 `[dependencies]` 新增：
```toml
printpdf = "0.7"
pulldown-cmark = "0.11"
html2md = "0.2"
```

### 2. 文档转换器 `src-tauri/src/converters/document.rs`
实现公开函数：
```rust
pub async fn convert(
    app: &tauri::AppHandle,
    job_id: &str,
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    options: &crate::commands::ConvertOptions,
) -> Result<crate::commands::ConvertResult, crate::commands::ConvertError>
```

功能要求：
- 校验文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- 根据输入扩展名和目标格式分发：
  - `TXT → PDF`
  - `MD / MARKDOWN → HTML`
  - `HTML → MD / MARKDOWN`
- 不支持的格式对返回 `UNSUPPORTED_FORMAT`（例如 `MD → PDF`、`HTML → PDF`、`TXT → HTML` 等）。
- 每种转换都要 emit 进度事件：0% “Reading”、50% “Converting”、100% “Writing”。
- 使用 `utils::file::temp_output_path` + `atomic_copy`；失败清理临时文件。

#### TXT → PDF 实现要点
- 使用 `printpdf` 创建 PDF：
  - 新建 `PdfDocument::new("FileShift Pro Conversion", ...)`。
  - 添加页面，获取图层引用。
  - 使用 `doc.add_builtin_font(BuiltinFont::Helvetica)` 加载内置 Helvetica 字体。
  - 读取 TXT 文件文本（UTF-8），按行拆分。
  - 每行按固定字符宽度（约 90 字符/行）做简单折行；每页约 50 行，超出时新增页面。
  - 使用 `use_text` / `write_text` 将文本写入当前页。
- 输出 PDF 保存到临时文件，再 `atomic_copy` 到 `output_path`。

#### Markdown → HTML 实现要点
- 读取 Markdown 文本。
- 使用 `pulldown-cmark::Parser` + `pulldown_cmark::html::push_html` 生成 HTML。
- 输出完整 HTML 字符串（可包一层 `<!DOCTYPE html><html><body>...</body></html>`）。
- 保存到 `output_path`。

#### HTML → Markdown 实现要点
- 读取 HTML 文本。
- 使用 `html2md::parse_html(html)` 生成 Markdown。
- 保存到 `output_path`。

### 3. Tauri 命令分发（`src-tauri/src/commands/mod.rs`）
- 在 `converters/mod.rs` 中新增 `pub mod document;`。
- 在 `commands/mod.rs` 新增常量：
  ```rust
  const DOCUMENT_INPUT_EXTS: &[&str] = &["txt", "md", "markdown", "html"];
  ```
- 在 `convert_file` 的分发逻辑中，图片、数据分支之后，返回 `UNSUPPORTED_FORMAT` 之前，增加文档分支：若 `input_ext` 在 `DOCUMENT_INPUT_EXTS` 中，调用 `crate::converters::document::convert(...)`。

### 4. 格式注册表与 UI 绑定
- `src/lib/formats.ts`：
  - 新增常量：
    - `TXT_TARGET_FORMATS = ["PDF"]`
    - `MD_TARGET_FORMATS = ["HTML"]`
    - `HTML_TARGET_FORMATS = ["MD"]`
  - 更新 `getTargetFormatsForFile(fileName)`：
    - 扩展名 `TXT` → 返回 `TXT_TARGET_FORMATS`
    - 扩展名 `MD` / `MARKDOWN` → 返回 `MD_TARGET_FORMATS`
    - 扩展名 `HTML` → 返回 `HTML_TARGET_FORMATS`
    - 保持图片、数据分支不变；其他仍回退 `FILE_TARGET_FORMATS`。
- `src/components/converter/FileRow.tsx`：已使用 `getTargetFormatsForFile`，本轮无需改动。

### 5. 前端类型与 Hook
- 本轮无需改动 TypeScript 类型与 `useConversion`，`convert_file` 命令签名已兼容。

### 6. Rust 单元测试（`src-tauri/src/converters/document.rs` 的 `#[cfg(test)]`）
至少四项：
- `test_txt_to_pdf_happy`：创建临时 TXT 文件，转换为 PDF，验证输出文件存在、大小 > 0、扩展名 `.pdf`。
- `test_markdown_to_html_happy`：创建临时 Markdown 文件（含标题、列表、链接），转换为 HTML，验证输出包含预期 HTML 标签。
- `test_html_to_markdown_happy`：创建临时 HTML 文件，转换为 Markdown，验证输出包含预期 Markdown 语法。
- `test_unsupported_document_pair`：尝试 `MD → PDF`（或 `HTML → PDF`），期望返回 `UNSUPPORTED_FORMAT`。

### 7. README
- 在 `README.md` supported formats 表格中新增 Document 部分，列出 TXT→PDF、Markdown↔HTML。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，新增依赖无编译错误。
- [ ] `cargo test` 通过文档转换 happy path 与 unsupported format 单元测试。
- [ ] `convert_file` 命令对 TXT/MD/HTML 输入调用 `converters::document::convert`。
- [ ] 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 文件大小超过 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 临时文件 + 原子写入；失败时清理临时文件。
- [ ] `src/lib/formats.ts` 的 `getTargetFormatsForFile` 对文档文件返回正确目标格式。
- [ ] `npm run build` / `tsc --noEmit` / `vitest` 保持通过。
- [ ] `README.md` 已更新。
- [ ] 生产 Rust 代码无 `unwrap`，TS 无 `any`，组件均为函数组件，单文件 <400 行。

## 注意事项
- 生产代码禁止 `unwrap()`；测试代码可以。
- `printpdf` 内置 Helvetica 字体足够 TXT→PDF；若 API 有变化，参考最新 `printpdf` 文档。
- TXT→PDF 为 MVP 实现，简单分页/折行即可，无需处理复杂排版。
- 保持浏览器 dev 模拟逻辑不变。
- 本轮只实现文档转换，不要混入归档/音频/视频/字体转换。
