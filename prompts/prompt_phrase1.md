# Phase 1 — Tauri 脚手架 + DropZone + FileQueue UI（基于 UI.html 原型）

## 本轮目标
搭建 Tauri 2.x + React 18 + TypeScript + Vite + Tailwind CSS 3 + Zustand 项目脚手架，并严格依据 `UI.html` 原型实现 `TopBar` / `SideNav` / `BottomNav` / `DropZone` / `FileQueue` / `FileRow` / `GlobalControls` 等 UI，使前端可以拖拽添加文件并展示文件队列。

## 上下文
引用 `CLAUDE.md`：
- §1 技术栈：Tauri 2.x, React 18 + TypeScript, Vite, Tailwind CSS 3, Zustand, Vitest, `cargo test`。
- §2 目录结构：`src-tauri/` 与 `src/` 的约定。
- §6 设计 Token 与 UI Component Rules（DropZone、FileRow、Badge、GlobalControls 等）。
- §7 File Queue State Machine 与 `QueueItem` 类型。
- §13 Code Quality Rules：无 `unwrap`，所有 Tauri 命令返回 `Result<T, ConvertError>`，React 函数组件，TS strict，单文件 <400 行。
- §14 Agent Workflow：本轮为脚手架 + UI，无需 Rust converter 逻辑。

引用 `UI.html` 原型：
- 主题为 class-based dark mode，自定义 Tailwind 配置包含完整颜色、圆角、间距、字体族、字号体系。
- 页面结构：固定 `TopBar`（h-16），左侧固定 `SideNav`（w-64 / 256px），主内容区 `md:pl-64 pt-16`，底部 `GlobalControls`，移动端显示 `BottomNav`。
- 主内容区最大宽度 `max-w-[1000px]` 居中，可滚动并带自定义细滚动条。
- `DropZone`：虚线边框、最小高度 240px、hover/dragover 高亮与缩放、图标 48px。
- `FileQueue`：卡片式列表，含表头、文件行、状态 Badge、目标格式选择、进度条、下载/删除按钮。
- `GlobalControls`：全局目标格式、Clear All、Convert All。

## 任务清单

1. **初始化项目**
   - 使用 Tauri CLI / `create-tauri-app` 或手动配置，生成 `src-tauri/Cargo.toml`、`tauri.conf.json`、`src/` 入口等。
   - 配置 Vite + React + TypeScript；启用 React strict mode。
   - 配置 Tailwind CSS 3，完整导入 `UI.html` 中的 `tailwind.config`（colors、borderRadius、spacing、fontFamily、fontSize），并启用 `darkMode: "class"`。
   - 配置 Zustand 与 Vitest。

2. **目录结构**
   - 按 §2 创建：
     - `src/components/layout/TopBar.tsx`、`SideNav.tsx`、`BottomNav.tsx`
     - `src/components/converter/DropZone.tsx`、`FileQueue.tsx`、`FileRow.tsx`、`GlobalControls.tsx`
     - `src/components/history/HistoryList.tsx`
     - `src/components/settings/SettingsPanel.tsx`
     - `src/components/ui/Button.tsx`、`Select.tsx`、`Badge.tsx`、`ProgressBar.tsx`
     - `src/stores/fileQueueStore.ts`、`historyStore.ts`、`settingsStore.ts`
     - `src/hooks/useConversion.ts`、`useDropZone.ts`
     - `src/lib/tauri.ts`、`formats.ts`、`utils.ts`
     - `src/types/index.ts`
   - 在 `src-tauri/src/` 下创建 `commands/mod.rs`、`converters/mod.rs`、`utils/mod.rs` 占位模块。

3. **Tailwind 主题配置（必须完全对齐 UI.html）**
   - Colors：包括 `primary` `#0047c9`、`primary-container` `#005cff`、`secondary` `#505f76`、`background` `#faf8ff`、`surface` `#faf8ff`、`on-surface` `#131b2e`、`error` `#ba1a1a`、`outline-variant` `#c3c5d9` 及原型中全部 surface / container / fixed / on- 颜色。
   - Border radius：`DEFAULT: "0.25rem"`、`lg: "0.5rem"`、`xl: "0.75rem"`、`full: "9999px"`。
   - Spacing tokens：`container-max`、`lg`（24px）、`base`（4px）、`gutter`（20px）、`xl`（32px）、`md`（16px）、`xs`（8px）、`sm`（12px）。
   - Font family：`code-md: JetBrains Mono`；`label-caps`、`headline-lg`、`body-md`、`body-sm`、`headline-md: Geist`。
   - Font size / line height / letter spacing / weight 完全对齐 UI.html。
   - 自定义滚动条样式（细滚动条，track 透明，thumb `#cbd5e1`）。

4. **核心类型与状态**
   - 在 `src/types/index.ts` 定义 `QueueItem` 与 §5 的 `ConvertOptions`。
   - 在 `src/stores/fileQueueStore.ts` 使用 Zustand 实现队列状态机：
     - `IDLE → QUEUED → CONVERTING → COMPLETED`
     - `ERROR → QUEUED`（重试）
     - `QUEUED → REMOVED`
     - `CONVERTING → CANCELLED`
   - 提供 `addFiles(fileList)`、`removeFile(id)`、`updateStatus(id, status, updates)`、`resetQueue()` 等 actions。

5. **布局组件（严格按 UI.html）**
   - `TopBar`：`bg-surface dark:bg-surface-dim`，`border-b border-outline-variant dark:border-outline`，固定高度 `h-16`，`md:pl-[280px]`，左侧显示 "Converter" 标题，右侧通知/帮助/头像。
   - `SideNav`：固定 `left-0 top-0 h-screen w-64`，`bg-surface-container-low dark:bg-surface-container-lowest`，`border-r border-outline-variant dark:border-outline`，`hidden md:flex`。包含 Logo "FileShift" + "Utility-Chic Engine"、导航项（Converter / History / Settings）、底部 "Upgrade to Pro" 按钮、Support / Account。
   - `BottomNav`：移动端底部固定，`md:hidden`，含 Converter / History / Settings 图标文字。
   - 主内容区：`md:pl-64 pt-16 h-screen flex flex-col bg-background`，内部可滚动区域 `flex-1 p-lg overflow-y-auto custom-scrollbar`，内容最大宽度 `max-w-[1000px] mx-auto space-y-xl`。

6. **DropZone 组件（严格按 UI.html）**
   - 外层 `section#drop-zone relative group cursor-pointer`。
   - 内部容器：`w-full border-2 border-dashed border-primary bg-surface-container-low rounded-xl p-xl text-center min-h-[240px] flex flex-col items-center justify-center hover:bg-primary/5 transition-all`。
   - 图标容器：`bg-primary/10 p-lg rounded-full mb-md group-hover:scale-110 transition-transform`。
   - 图标：`cloud_upload`，`text-primary text-[48px]`。
   - 标题：`font-headline-md text-headline-md text-on-surface`，含 "Click to browse" 高亮。
   - 副标题："Support for PDF, DOCX, JPG, PNG, and more. Max file size: 500MB."
   - 拖拽交互：`dragover` 时给内部容器添加 `bg-primary/10 scale-[1.01]`；`dragleave` 移除；`drop` 时收集文件并调用 store `addFiles()`。

7. **FileQueue / FileRow 组件（严格按 UI.html）**
   - `FileQueue` 卡片：`bg-surface-container-lowest rounded-xl border border-outline-variant overflow-hidden shadow-sm`。
   - 表头：`px-md py-sm bg-surface-container-low border-b border-outline-variant flex justify-between items-center`；左侧 "FILE QUEUE"（`font-label-caps text-label-caps text-on-surface-variant uppercase tracking-wider`），右侧文件数量 Badge（`bg-secondary-container text-on-secondary-container px-xs rounded-full`）。
   - 列表容器：`divide-y divide-outline-variant`。
   - `FileRow`：
     - 布局：`flex items-center px-md py-md gap-md transition-colors`。
     - 图标：根据文件类型显示 Material Symbol（如 `description`、`image`、`article`），颜色分别为 `text-primary` / `text-tertiary`。
     - 文件名：`font-code-md text-code-md truncate`。
     - 大小：`font-body-sm text-body-sm text-on-surface-variant`。
     - 进度条（仅 converting）：`w-full bg-outline-variant h-1 rounded-full overflow-hidden`，内层 `bg-primary h-full transition-all duration-500`。
     - 状态 Badge：
       - `Ready`：`bg-surface-container-high text-on-surface-variant text-[10px] font-bold uppercase tracking-tighter`
       - `Converting 45%`：`bg-primary-container text-on-primary`
       - `Completed`：`bg-green-100 text-green-700`
       - `Error`：`bg-error-container text-error`（按 §6 Error 颜色）
     - 目标格式选择器：`bg-surface border border-outline-variant rounded px-sm py-1 text-body-sm focus:border-primary focus:ring-0 outline-none`。转换中应 `disabled opacity-50 cursor-not-allowed`。
     - 完成状态显示下载按钮：`bg-primary text-on-primary px-sm py-1 rounded font-label-caps text-label-caps hover:brightness-110 active:scale-95 transition-all`。
     - 删除/取消按钮：`p-xs hover:text-error transition-colors`。
   - 删除动画：行 `opacity: 0; transform: translateX(20px); transition: all 0.3s ease` 后移除；使用 `transition-all duration-200` 作为基础过渡。

8. **GlobalControls 组件（严格按 UI.html）**
   - 容器：`bg-surface-container-high border-t border-outline-variant h-20 w-full flex items-center px-xl gap-lg z-40`。
   - 左侧 "Global Target:" label + `Select`。
   - 分隔线：`h-8 w-[1px] bg-outline-variant`。
   - "Clear All" 按钮：含 `layers_clear` 图标。
   - 右侧 "Convert All (N Files)" 按钮：`bg-primary hover:bg-primary-container text-on-primary px-xl py-md rounded-lg font-bold flex items-center gap-md transition-all active:scale-95 shadow-lg`。

9. **测试**
   - 至少一个 Vitest 测试覆盖 `fileQueueStore` 的 add / remove / status 转换 happy path 与错误 path。

10. **README**
    - 更新 `README.md`：项目简介、安装说明、技术栈、运行命令。

## 验收标准
- [ ] `npm install && npm run dev`（或 `cargo tauri dev`）能启动，无编译错误。
- [ ] Tailwind 配置完全包含 `UI.html` 中的颜色、圆角、间距、字体、字号体系，并启用 `darkMode: "class"`。
- [ ] 页面布局与 `UI.html` 一致：TopBar（h-16, md:pl-[280px]）、SideNav（w-64, hidden md:flex）、BottomNav（md:hidden）、主内容区 `md:pl-64 pt-16`。
- [ ] `DropZone` 显示正确：虚线边框、min-h-[240px]、48px cloud_upload 图标、hover/dragover 高亮与缩放、文案与副文案。
- [ ] 拖拽文件后 `FileQueue` 出现对应 `FileRow`，表头显示文件数量 Badge。
- [ ] `FileRow` 显示文件图标、文件名（monospace）、大小、状态 Badge、目标格式选择器、删除按钮；converting 状态显示进度条；completed 状态显示下载按钮。
- [ ] Zustand store 实现 `QueueItem` 状态机，add / remove / update 行为正确，Vitest 通过。
- [ ] `GlobalControls` 显示 Global Target 选择器、Clear All、Convert All 按钮，样式与原型一致。
- [ ] 目录结构符合 §2，单文件 <400 行，无 TS `any`，组件均为函数组件。
- [ ] `README.md` 已更新。

## 注意事项
- 必须严格以 `UI.html` 为最高 UI 参考，`CLAUDE.md` §6 为辅助约束。
- 不要实现 Phase 2+ 功能（FFmpeg、LibreOffice、文档转换、音频/视频转换等）。
- Rust converter 模块本轮只创建空 `mod.rs` 占位，不要填充转换逻辑。
- 任何单文件不得超过 400 行，超过则拆分。
- 所有错误处理必须用户可读；不要阻塞 UI 主线程。
- Material Symbols 图标使用 `material-symbols-outlined` 字体；如打包后无法在线加载，可先保留占位或改用本地 SVG，但样式必须与原型一致。
