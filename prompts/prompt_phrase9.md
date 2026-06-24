# Phase 9 — Agent 4 验收问题修复与文档同步

## 本轮目标
修复 Agent 4 独立验收报告中的 2 个阻塞问题，并顺手修复 2 个低风险的轻微问题；同步更新 `CLAUDE.md`，使其与代码实际进度一致。

## 上下文
引用 `CLAUDE.md`：
- §5 标准 `ConvertError` 包含 `ENGINE_MISSING` 错误码，因此 `engine_missing` 辅助函数属于公共 API 的一部分，但当前未被调用。
- §11 Phase Gating 与 §15 MVP Acceptance Criteria 是项目进度的“单一事实来源”，但当前 Phase 1 全部复选框仍为 `[ ]`，与代码实际完成状态不符。
- §13 Code Quality Rules：无 `unwrap()` 在生产代码中；单文件 <400 行；注释应解释“为什么”。

引用 Agent 4 验收报告：
- 阻塞问题 1：`src-tauri/src/commands/mod.rs:37` 的 `engine_missing` 函数被标记为 dead code，产生 Rust warning。
- 阻塞问题 2：`CLAUDE.md` §11 Phase 1 所有复选框未勾选；§15 MVP Acceptance Criteria 同样未勾选，与 README 和实际代码不一致。
- 轻微问题 1：`src-tauri/src/converters/data.rs:282` 测试中存在未使用变量 `output`。
- 轻微问题 2：`src-tauri/src/lib.rs` 顶部注释仍写“Phase 1: Scaffold only — no conversion logic. Actual converters will be added in Phase 2+”，与当前大量转换逻辑已实现的事实不符。

## 任务清单

### 任务 1：消除 `engine_missing` dead code 警告
- 文件：`src-tauri/src/commands/mod.rs`
- 操作：给 `ConvertError::engine_missing` 函数添加 `#[allow(dead_code)]` 属性。
- 原因：`ENGINE_MISSING` 是 CLAUDE.md §5 定义的标准错误码，未来在 FFmpeg / LibreOffice 侧车缺失时会用到；保留函数但允许当前未使用。
- 禁止：不要删除该函数，因为会破坏 `ConvertError` 标准 API 的完整性。

### 任务 2：同步 `CLAUDE.md` Phase 1 复选框
- 文件：`CLAUDE.md`
- 操作：
  1. 将 §11 中 `Phase 1 — MVP (implement first)` 下的 13 个复选框全部改为 `[x]`。
  2. 将 §15 `MVP Acceptance Criteria` 下的 11 个复选框全部改为 `[x]`。
- 依据：Agent 4 逐项验证显示 Phase 1 全部功能已实现，且 `.github/workflows/build.yml` 已存在并运行 CI。

### 任务 3：修复测试中的未使用变量
- 文件：`src-tauri/src/converters/data.rs`
- 操作：将 `test_json_to_csv_happy` 中 `let output = dir.path().join("output.csv");` 改为 `let _output = dir.path().join("output.csv");`。

### 任务 4：更新 `lib.rs` 过时注释
- 文件：`src-tauri/src/lib.rs`
- 操作：将顶部注释更新为反映当前实际状态，例如：
  ```
  // FileShift Pro — backend library entry point.
  // CLAUDE.md §2 / §5 — Tauri 2.x application setup.
  //
  // Phase 1-6 implemented: image, data, document, archive, images-to-PDF conversion engines
  // are wired into the invoke handler. Audio / video / font converters are future work.
  ```

### 任务 5：验证无回归
- 在 `src-tauri` 目录下执行 `cargo test`，确认 19 个测试全部通过且 warning 数量减少（`engine_missing` warning 消失）。
- 在项目根目录执行 `npm test -- --run`。
- 在项目根目录执行 `npx tsc --noEmit`。

## 验收标准
- [ ] `cargo test` 19 个测试全部通过，且不再报 `engine_missing` dead code warning。
- [ ] `npm test -- --run` 19 个测试全部通过。
- [ ] `npx tsc --noEmit` 无错误。
- [ ] `CLAUDE.md` §11 Phase 1 全部 13 个条目已勾选 `[x]`。
- [ ] `CLAUDE.md` §15 全部 11 个 MVP 验收条件已勾选 `[x]`。
- [ ] `src-tauri/src/converters/data.rs:282` 的未使用变量已加下划线前缀。
- [ ] `src-tauri/src/lib.rs` 顶部注释已更新，不再称“Phase 1 only / no conversion logic”。
- [ ] 单文件未超过 400 行；未引入新的 TypeScript `any`；未在生产 Rust 代码中新增 `unwrap()`。

## 注意事项
- 本轮只改文档和清理 warning，**不要**引入任何新功能、重构转换器逻辑或修改 UI。
- 不要修改 `README.md` 或 `UI.html`。
- `engine_missing` 必须保留为公共 API；仅通过 `#[allow(dead_code)]` 抑制 warning。
- 所有修改完成后必须运行测试三连，确保零回归。
