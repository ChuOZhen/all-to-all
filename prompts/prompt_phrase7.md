# Phase 7 — Settings Persistence & History Page（Basic）

## 本轮目标
让 Settings 持久化到本地磁盘，并实现可用的 History 页面：
1. 接入 Tauri store plugin，持久化 `settings.json` 与 `history.json`。
2. SettingsPanel 增加输出目录等字段，主题切换即时生效。
3. HistoryList 显示最近转换记录，支持清空，条目数受 `historyLimit` 限制。
4. 补充 UI/Store 测试与 README 更新。

## 上下文
引用 `CLAUDE.md`：
- §9 Settings：
  - `outputDir`、`maxConcurrent`、`maxFileSizeMb`、`theme`、`historyLimit`、`defaultQuality`。
  - 使用 Tauri store plugin 持久化。
  - 默认 `theme: "system"`，首次启动读取 `prefers-color-scheme`。
- §10 History：
  - 存储在 `history.json`。
  - 字段：`id, inputName, outputName, targetFormat, sizeBytes, durationMs, timestamp, status`。
  - 受 `settings.historyLimit` 限制（FIFO 淘汰）。
  - 历史页面支持可排序列表、Re-convert、Reveal in Finder/Explorer（P2+）。
- §13 Code Quality Rules：生产代码无 `unwrap`、TS 无 `any`、组件均为函数组件、单文件 <400 行。
- §14 Agent Workflow：UI → store → tests → README。

当前已完成状态（Round 6 ✅）：
- `SettingsPanel` 与 `HistoryList` 已有占位 UI，但数据仅在内存中。
- `settingsStore.ts` / `historyStore.ts` 未接入持久化。
- `App.tsx` 未根据 theme 设置 `dark` class。

## 任务清单

### 1. Tauri Store Plugin 集成
- `package.json`：添加 `@tauri-apps/plugin-store` 依赖（版本与 Tauri 2.x 一致）。
- `src-tauri/Cargo.toml`：在 `[dependencies]` 新增 `tauri-plugin-store = "2"`。
- `src-tauri/src/lib.rs`：注册 store plugin：
  ```rust
  tauri::Builder::default()
      .plugin(tauri_plugin_store::init())
      .invoke_handler(tauri::generate_handler![convert_file, create_archive, convert_images_to_pdf])
      .run(tauri::generate_context!());
  ```
- `src-tauri/capabilities/default.json`：新增 store 权限，例如 `store:default`。若默认权限组不存在，使用具体权限：`store:allow-get`、`store:allow-set`、`store:allow-save`、`store:allow-load`、`store:allow-clear`、`store:allow-has`、`store:allow-delete`。

### 2. Store 封装层
新建 `src/lib/store.ts`（或 `src/lib/persist.ts`），提供 typed API：
- `loadSettings(): Promise<Partial<AppSettings>>`
- `saveSettings(settings: AppSettings): Promise<void>`
- `loadHistory(): Promise<HistoryEntry[]>`
- `saveHistory(entries: HistoryEntry[]): Promise<void>`

实现要点：
- 使用 `@tauri-apps/plugin-store` 的 `Store.load(name)`。
- `Store.load('settings.json')` / `Store.load('history.json')`。
- 读取时若无值，返回空对象 / 空数组。
- 写入后调用 `store.save()`。
- 在 Tauri 环境外（浏览器 dev）返回空，避免报错。

### 3. Settings Store 持久化（`src/stores/settingsStore.ts`）
- 初始加载：
  - 组件挂载时调用 `loadSettings()`，合并到默认值。
  - 若 `theme === "system"`，读取 `window.matchMedia("(prefers-color-scheme: dark)").matches`。
- `updateSettings`、`setTheme`、`resetSettings` 修改后，调用 `saveSettings` 持久化。
- 导出 `useSettingsStore.getState().loadSettings()` 或内部自初始化。

### 4. History Store 持久化（`src/stores/historyStore.ts`）
- 初始加载：调用 `loadHistory()`。
- `addEntry`：添加新条目，按 FIFO 限制 `historyLimit`（从 settings store 读取当前 limit），持久化。
- `clearHistory`：清空并持久化。
- `removeEntry`：删除单条并持久化。
- 注意：`addEntry` 是 Zustand 中的 setter，无法直接访问 settings state。可通过在 `useConversion` 中调用 `addEntry` 时传入 `limit`，或让 history store 内部读取 `useSettingsStore.getState().settings.historyLimit`。

### 5. 主题实时生效
- 在 `src/App.tsx`（或 `main.tsx`）中添加 effect：
  - 监听 `settings.theme`。
  - 若 `theme === "dark"` → `document.documentElement.classList.add("dark")`。
  - 若 `theme === "light"` → 移除 `dark` class。
  - 若 `theme === "system"` → 根据 `matchMedia("(prefers-color-scheme: dark)")` 动态切换。
- 首次启动时应用一次。

### 6. SettingsPanel UI 完善
- 在现有控件基础上新增/完善：
  - **Output Directory**：文本输入框显示当前 `outputDir`，右侧 “Browse” 按钮。本轮使用文本输入占位（文件选择对话框可在 Phase 2 用 `tauri-plugin-dialog` 实现），允许用户粘贴路径。
  - 现有控件（theme、maxConcurrent、maxFileSizeMb、defaultQuality、historyLimit）保持不变，但改为自动保存。
  - “Reset to Defaults” 按钮保留。
- 所有变更通过 `updateSettings` 触发持久化。

### 7. HistoryList UI 完善
- 显示表头：Input → Output、Format、Size、Date、Status。
- 每条记录显示：
  - 状态图标（completed / error / converting / cancelled / queued）。
  - 输入文件名、输出文件名、目标格式、大小、耗时、时间戳。
  - 操作按钮：
    - **Clear History** 按钮在顶部。
    - 单条 **Remove** 按钮（使用 `removeEntry`）。
    - （可选）**Re-convert** 按钮：将记录重新加入队列（调用 `addFiles` / `addEntry`）。
- 按 `timestamp` 降序排列；显示不超过 `settings.historyLimit` 条。
- 空状态保持现有提示。

### 8. 测试
- `src/stores/historyStore.test.ts` 增加测试：
  - 添加超过 `historyLimit` 的条目，验证 oldest 被移除。
  - `clearHistory` 后为空。
- `src/stores/settingsStore.test.ts`（可选）：验证 `updateSettings` 合并默认值。

### 9. README
- 更新 README：标记 Settings 持久化与 History 页面为已完成；说明持久化文件位置（`settings.json`、`history.json`）。

## 验收标准
- [ ] `cargo check` / `cargo build` 通过，新增 `tauri-plugin-store` 无编译错误。
- [ ] 应用启动后，SettingsPanel 修改 theme/maxConcurrent 等，关闭并重新打开应用后设置保持。
- [ ] 完成一次转换后，HistoryList 显示记录；重启应用后记录仍存在。
- [ ] History 条目数不超过 `settings.historyLimit`。
- [ ] `dark`/`light`/`system` 主题切换正确反映到 UI。
- [ ] `tsc --noEmit`、`vitest`、`npm run build` 保持通过。
- [ ] 生产 Rust 代码无 `unwrap`（本轮新增 Rust 代码应极少），TS 无 `any`，组件均为函数组件，单文件 <400 行。
- [ ] `README.md` 已更新。

## 注意事项
- 在浏览器 dev 模式下，store 操作应优雅降级（返回空），避免调用 Tauri API 报错。
- 不要修改已有 converter 模块逻辑。
- 保持现有 UI 风格与 `UI.html` 一致。
- 文件选择对话框属于 Phase 2（`tauri-plugin-dialog`），本轮先用文本输入。
