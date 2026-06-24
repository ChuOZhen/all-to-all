# Phase 3 — Data / Code Conversion（JSON ↔ CSV / YAML / TOML / XML + Base64）

## 本轮目标
在 Rust 后端实现数据与代码格式转换模块：`JSON ↔ CSV / YAML / TOML / XML`，以及 `Base64` 编码/解码；通过现有 `convert_file` 命令暴露给前端；更新格式注册表与 `FileRow` 目标格式选择；补充 Rust 单元测试。完成后，JSON/CSV/YAML/TOML/XML 文件可在这些格式间互转，文本/数据文件可被编码为 Base64，Base64 文件可被解码为原始字节。

## 上下文
引用 `CLAUDE.md`：
- §4 Format Registry — Data / Code：JSON ↔ CSV / YAML / TOML / XML（`serde` + `csv` crate），Base64 encode/decode（std Rust），均为 Phase 1。
- §5 IPC Command Contract：`convert_file` 标准签名、`ConvertOptions`（含 `extra_params`、`job_id`）、进度事件 `conversion-progress`、`ConvertError` 错误码。
- §8 Conversion Pipeline Rules：先校验、临时文件、进度事件、输出路径、原子写入、失败清理。
- §13 Code Quality Rules：生产代码无 `unwrap`、命令返回 `Result<T, ConvertError>`、每个 converter 模块至少 happy path + error path 测试、单文件 <400 行。
- §14 Agent Workflow：在 `src-tauri/src/converters/<module>.rs` 实现 → `commands/<module>.rs` 暴露/分发 → 更新 `src/lib/formats.ts` → UI 绑定 → 测试 → README。

当前已完成状态（Round 2 ✅）：
- 图像转换引擎完成，`src-tauri/src/converters/image.rs` 已接入 `convert_file` 命令。
- `src-tauri/src/utils/file.rs` / `progress.rs` 已提供临时文件与进度事件工具。
- `src/lib/formats.ts` 已有 `getTargetFormatsForFile`，目前仅处理图片/SVG，其他回退 `FILE_TARGET_FORMATS`。
- `src/hooks/useConversion.ts` 已传递 `jobId` 并在 Tauri 环境调用真实后端。

## 任务清单

### 1. Rust 依赖（`src-tauri/Cargo.toml`）
在 `[dependencies]` 新增：
```toml
serde_json = "1"
serde_yaml = "0.9"
toml = "0.8"
csv = "1.3"
quick-xml = { version = "0.36", features = ["serialize"] }
base64 = "0.22"
```

### 2. 数据转换器 `src-tauri/src/converters/data.rs`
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
- 以 `serde_json::Value` 为中间表示，支持以下格式集合双向互转：
  - JSON
  - CSV
  - YAML / YML
  - TOML
  - XML
- Base64：
  - **编码**：任意输入文件（优先数据/文本） → `.base64` 文本，内容为输入字节的 base64 编码。
  - **解码**：输入扩展名为 `base64`/`b64` → 解码为原始字节，写入 `output_path`（扩展名由用户选择的目标格式决定）。
- 当源格式与目标格式相同时（如 JSON → JSON），执行 JSON format / minify：
  - 默认 pretty-print（`serde_json::to_string_pretty`）。
  - 若 `options.extra_params["operation"] == "minify"`，使用 `serde_json::to_string`。
- 具体解析/序列化：
  - JSON → `serde_json::from_str` / `to_string_pretty` / `to_string`
  - YAML → `serde_yaml::from_str` / `to_string`
  - TOML → `toml::from_str` / `to_string_pretty`
  - XML → `quick_xml::de::from_str` / `quick_xml::se::to_string`（输出时包一层 `<data>` 根节点）
  - CSV → 使用 `csv::Reader` / `csv::Writer`：
    - CSV → JSON：第一行作为 header，每行转为对象，结果为数组。
    - JSON → CSV：要求 JSON 为数组，取第一个对象的所有 key 作为 header；缺失字段留空。
- 进度事件：0% “Reading”、50% “Converting”、100% “Writing”。
- 使用 `utils::file::temp_output_path` 生成临时文件，完成后 `atomic_copy` 到 `output_path`；失败时清理临时文件。
- 不支持的格式对返回 `UNSUPPORTED_FORMAT`（如 YAML → PNG 应由 dispatcher 路由前拦截，但 data converter 也要防御）。

### 3. Tauri 命令分发（`src-tauri/src/commands/mod.rs`）
- 在 `converters/mod.rs` 中新增 `pub mod data;`。
- 在 `commands/mod.rs` 中新增常量 `DATA_INPUT_EXTS`，包含：`json`、`csv`、`yaml`、`yml`、`toml`、`xml`、`base64`、`b64`。
- 在 `convert_file` 的分发逻辑中，图片分支之后、返回 `UNSUPPORTED_FORMAT` 之前，增加数据分支：若 `input_ext` 在 `DATA_INPUT_EXTS` 中，调用 `crate::converters::data::convert(...)`。
- 保持现有图片分支与错误返回不变。

### 4. 格式注册表与 UI 绑定
- `src/lib/formats.ts`：
  - 新增 `DATA_TARGET_FORMATS = ["JSON", "CSV", "YAML", "TOML", "XML", "BASE64"]`。
  - 更新 `getTargetFormatsForFile(fileName)`：
    - 若扩展名为 JSON/CSV/YAML/YML/TOML/XML → 返回 `DATA_TARGET_FORMATS`。
    - 若扩展名为 BASE64/B64 → 返回 `["JSON", "CSV", "YAML", "TOML", "XML", "TXT"]`（解码目标）。
    - 保持图片/SVG 分支不变。
    - 其他文件仍回退 `FILE_TARGET_FORMATS`。
  - （可选）将 `GLOBAL_TARGET_FORMATS` 扩展为 Phase 1 已支持输出格式（PNG/JPG/WEBP/BMP/TIFF/GIF/JSON/CSV/YAML/TOML/XML/BASE64/PDF）。
- `src/components/converter/FileRow.tsx`：
  - 当前已使用 `getTargetFormatsForFile(item.name)`，应自动生效；本轮无需改动。若发现显示异常再修复。

### 5. 前端类型与 Hook
- `src/types/index.ts`：
  - `ConvertOptions` 已含 `extraParams?: Record<string, string>`，本轮无需额外字段。
- `src/hooks/useConversion.ts`：
  - 保持现有调用方式不变。确保当目标格式为 JSON/CSV/YAML/TOML/XML/BASE64 时，`targetFormat` 字段正确传递即可。

### 6. Rust 单元测试（`src-tauri/src/converters/data.rs` 的 `#[cfg(test)]`）
至少四项：
- `test_json_to_csv_happy`：创建 JSON 数组文件，转换为 CSV，验证输出文件存在且内容含表头/数据。
- `test_csv_to_yaml_happy`：创建 CSV 文件，转换为 YAML，验证输出可解析为相同数组。
- `test_base64_encode_decode_roundtrip`：创建一个文本文件，编码为 `.base64`，再解码回 `.txt`，内容与原始一致。
- `test_unsupported_data_pair`：尝试 CSV → PNG（或 YAML → JPG），期望返回 `UNSUPPORTED_FORMAT`。

### 7. README
- 在 `README.md` supported formats 表格中新增 Data / Code 部分，列出 JSON/CSV/YAML/TOML/XML 互转，以及 Base64 encode/decode。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，新增依赖无编译错误。
- [ ] `cargo test` 通过数据转换 happy path、Base64 编解码 roundtrip、unsupported format 单元测试。
- [ ] `convert_file` 命令对 JSON/CSV/YAML/TOML/XML/BASE64 输入调用 `converters::data::convert`。
- [ ] 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 文件大小超过 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 临时文件写入失败或转换失败时清理临时文件。
- [ ] `src/lib/formats.ts` 的 `getTargetFormatsForFile` 对数据文件返回正确目标格式。
- [ ] `npm run build` / `tsc --noEmit` / `vitest` 保持通过。
- [ ] `README.md` 已更新。
- [ ] 生产 Rust 代码无 `unwrap`，TS 无 `any`，组件均为函数组件，单文件 <400 行。

## 注意事项
- 生产代码禁止 `unwrap()`；测试代码可以。
- XML 序列化/反序列化可能不直接支持 `serde_json::Value` 的所有形态；若遇到问题，可包一层 `{ "data": value }` 作为根节点。
- CSV 必须能处理含表头的常规表格数据；JSON → CSV 要求 JSON 为对象数组。
- Base64 解码时若输入不是合法 base64，返回 `CONVERSION_FAILED` 并附带可读 message。
- 保持浏览器 dev 模拟逻辑不变，仅在 Tauri 环境使用真实后端。
- 本轮只实现数据/代码转换，不要混入文档/音频/视频/归档转换。
