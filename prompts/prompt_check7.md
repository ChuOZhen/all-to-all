# Check 7 — Settings Persistence & History Page 检查

## 检查范围
- `src-tauri/Cargo.toml` 依赖变更。
- `src-tauri/src/lib.rs` store plugin 注册。
- `src-tauri/capabilities/default.json` store 权限。
- `src/lib/store.ts`（或持久化封装）。
- `src/stores/settingsStore.ts`、`src/stores/historyStore.ts`。
- `src/App.tsx`（或 `main.tsx`）主题切换逻辑。
- `src/components/settings/SettingsPanel.tsx`。
- `src/components/history/HistoryList.tsx`。
- 测试与 README。

## 检查清单

### 后端与权限
- [ ] 7.1 `src-tauri/Cargo.toml` 已添加 `tauri-plugin-store = "2"`。
- [ ] 7.2 `src-tauri/src/lib.rs` 调用 `.plugin(tauri_plugin_store::init())` 注册 plugin。
- [ ] 7.3 `src-tauri/capabilities/default.json` 包含 store 权限（`store:default` 或具体 allow 权限）。
- [ ] 7.4 `package.json` 已添加 `@tauri-apps/plugin-store`。
- [ ] 7.5 `cargo check` / `cargo build` 无错误。

### 持久化封装
- [ ] 7.6 `src/lib/store.ts`（或同类文件）存在，并提供 `loadSettings` / `saveSettings` / `loadHistory` / `saveHistory`。
- [ ] 7.7 封装在 Tauri 环境外返回空，不报错。

### Settings Store
- [ ] 7.8 `settingsStore` 初始化时加载持久化设置。
- [ ] 7.9 `updateSettings`、`setTheme`、`resetSettings` 修改后持久化。
- [ ] 7.10 默认值与 `CLAUDE.md` §9 一致。

### History Store
- [ ] 7.11 `historyStore` 初始化时加载持久化历史。
- [ ] 7.12 `addEntry` 遵守 `historyLimit` 并持久化。
- [ ] 7.13 `clearHistory` 清空并持久化。
- [ ] 7.14 `removeEntry` 删除单条并持久化。

### 主题
- [ ] 7.15 `App.tsx` 或 `main.tsx` 监听 theme，正确切换 `html.dark`。
- [ ] 7.16 `theme === "system"` 时读取 `prefers-color-scheme`。

### UI
- [ ] 7.17 `SettingsPanel` 包含 outputDir（文本输入）、theme、maxConcurrent、maxFileSizeMb、defaultQuality、historyLimit 控件。
- [ ] 7.18 所有设置修改后自动保存。
- [ ] 7.19 `HistoryList` 显示输入/输出文件名、目标格式、大小、时间、状态。
- [ ] 7.20 `HistoryList` 提供 Clear History 按钮，可选 Re-convert / Remove 单条操作。
- [ ] 7.21 历史记录按时间降序排列，不超过 `historyLimit`。

### 测试与文档
- [ ] 7.22 `vitest` 通过，新增/更新 history limit 测试。
- [ ] 7.23 `tsc --noEmit` / `npm run build` 通过。
- [ ] 7.24 `README.md` 已更新 Settings / History 状态。
- [ ] 7.25 无 TS `any`，无 class 组件，单文件 <400 行。

## 预期文件变更
```
package.json                                   (modified)
src-tauri/Cargo.toml                           (modified)
src-tauri/src/lib.rs                           (modified)
src-tauri/capabilities/default.json            (modified)
src/lib/store.ts                               (new)
src/stores/settingsStore.ts                    (modified)
src/stores/historyStore.ts                     (modified)
src/stores/historyStore.test.ts              (modified/new)
src/App.tsx                                    (modified)
src/components/settings/SettingsPanel.tsx      (modified)
src/components/history/HistoryList.tsx         (modified)
README.md                                      (modified)
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 7 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
7.1 cargo check ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
