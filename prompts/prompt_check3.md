# Check 3 — Data / Code Conversion 检查

## 检查范围
- `src-tauri/Cargo.toml` 依赖变更。
- `src-tauri/src/converters/data.rs` 实现与测试。
- `src-tauri/src/commands/mod.rs` 命令分发更新。
- `src-tauri/src/converters/mod.rs` 子模块声明。
- `src/lib/formats.ts` 数据格式注册表更新。
- `README.md`。
- 编译与测试结果。

## 检查清单

### 依赖与环境
- [ ] 3.1 `src-tauri/Cargo.toml` 已添加 `serde_json`、`serde_yaml`、`toml`、`csv`、`quick-xml`、`base64`。
- [ ] 3.2 `cargo check` / `cargo build` 无错误。
- [ ] 3.3 `npm run build`、`tsc --noEmit`、`vitest` 保持通过。

### 数据转换器
- [ ] 3.4 `src-tauri/src/converters/data.rs` 存在公开函数 `convert`，签名与 prompt 一致。
- [ ] 3.5 支持 JSON ↔ CSV / YAML / TOML / XML（含 YML 别名）。
- [ ] 3.6 支持 Base64 编码：任意输入 → `.base64` 文本。
- [ ] 3.7 支持 Base64 解码：`.base64`/`.b64` 输入 → 原始字节。
- [ ] 3.8 JSON → JSON 默认 pretty-print；`extraParams.operation === "minify"` 时 minify。
- [ ] 3.9 CSV 解析/生成正确处理 header 与数组对象。
- [ ] 3.10 XML 输出包含根节点 `<data>`。
- [ ] 3.11 文件大小 > 500 MB 返回 `FILE_TOO_LARGE`。
- [ ] 3.12 使用临时文件 + `atomic_copy`；失败时清理临时文件。
- [ ] 3.13 转换过程中 emit 进度事件 0%、50%、100%。
- [ ] 3.14 生产代码无 `unwrap()`。

### Tauri 命令分发
- [ ] 3.15 `src-tauri/src/converters/mod.rs` 新增 `pub mod data;`。
- [ ] 3.16 `src-tauri/src/commands/mod.rs` 新增 `DATA_INPUT_EXTS` 常量。
- [ ] 3.17 `convert_file` 对数据扩展名路由到 `converters::data::convert`。
- [ ] 3.18 非图片/非数据输入仍返回 `UNSUPPORTED_FORMAT`。

### 前端格式注册表
- [ ] 3.19 `src/lib/formats.ts` 新增 `DATA_TARGET_FORMATS`。
- [ ] 3.20 `getTargetFormatsForFile(fileName)` 对 JSON/CSV/YAML/YML/TOML/XML 返回数据格式列表。
- [ ] 3.21 `getTargetFormatsForFile(fileName)` 对 BASE64/B64 返回解码目标格式列表。
- [ ] 3.22 `FileRow.tsx` 使用 `getTargetFormatsForFile` 自动生效，无需硬编码修改。

### 测试
- [ ] 3.23 `cargo test` 至少包含四项 Rust 测试：JSON→CSV、CSV→YAML、Base64 编解码 roundtrip、unsupported format。
- [ ] 3.24 `vitest` 前端测试全部通过。

### 文档与规范
- [ ] 3.25 `README.md` supported formats 已新增 Data / Code 部分。
- [ ] 3.26 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
src-tauri/Cargo.toml                         (modified)
src-tauri/src/converters/mod.rs              (modified)
src-tauri/src/converters/data.rs             (new)
src-tauri/src/commands/mod.rs                (modified)
src/lib/formats.ts                           (modified)
README.md                                    (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 3 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
3.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
