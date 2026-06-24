# Check 1 — 脚手架与文件队列 UI 检查（基于 UI.html 原型）

## 检查范围
- 项目根目录下的 `src/` 与 `src-tauri/` 结构。
- Tailwind / Vite / TypeScript / Tauri 配置文件。
- Zustand store、类型定义、`TopBar`、`SideNav`、`BottomNav`、`DropZone`、`FileQueue`、`FileRow`、`GlobalControls` 组件。
- `UI.html` 视觉还原度。
- `README.md`。

## 检查清单
### 环境与结构
- [ ] 1.1 项目能通过 `npm install && npm run dev` 或 `cargo tauri dev` 启动。
- [ ] 1.2 `src-tauri/Cargo.toml` 与 `src-tauri/tauri.conf.json` 存在且 Tauri 2.x 配置正确。
- [ ] 1.3 `vite.config.ts`、`tsconfig.json`、`tailwind.config.js`（或 `.ts`）、`package.json` 存在并正确配置 React / TS / Vite / Tailwind / Zustand / Vitest。
- [ ] 1.4 目录结构符合 `CLAUDE.md` §2（`src/components/*`、`src/stores/*`、`src/hooks/*`、`src/lib/*`、`src/types/*`、`src-tauri/src/commands/*`、`converters/*`、`utils/*`）。
- [ ] 1.5 `src/types/index.ts` 中定义 `QueueItem`、`ConvertOptions` 等类型，且与 §5 / §7 一致。
- [ ] 1.6 `src/stores/fileQueueStore.ts` 使用 Zustand，实现 IDLE / QUEUED / CONVERTING / COMPLETED / ERROR / CANCELLED / REMOVED 状态转换与 `add` / `remove` / `update` 方法。
- [ ] 1.7 至少一个 Vitest 测试通过，覆盖 `fileQueueStore` 的 add / remove / status 路径。
- [ ] 1.8 无 TypeScript `any`，组件均为函数组件，单文件未超过 400 行。
- [ ] 1.9 `README.md` 已更新，包含项目简介、安装说明、技术栈。

### Tailwind 主题配置（对齐 UI.html）
- [ ] 2.1 `darkMode: "class"` 已启用。
- [ ] 2.2 Colors 包含全部 `UI.html` 自定义颜色（primary `#0047c9`、primary-container `#005cff`、secondary `#505f76`、background `#faf8ff`、surface `#faf8ff`、on-surface `#131b2e`、error `#ba1a1a`、outline-variant `#c3c5d9` 及所有 surface-container / fixed / on- 变体）。
- [ ] 2.3 Border radius：`DEFAULT: 0.25rem`、`lg: 0.5rem`、`xl: 0.75rem`、`full: 9999px`。
- [ ] 2.4 Spacing tokens：`container-max`、`lg`、`base`、`gutter`、`xl`、`md`、`xs`、`sm` 与 UI.html 一致。
- [ ] 2.5 Font family 与 font size 配置与 UI.html 完全一致（Geist / JetBrains Mono、headline-lg/headline-md/body-md/body-sm/code-md/label-caps）。
- [ ] 2.6 自定义细滚动条样式（width 6px、track 透明、thumb `#cbd5e1`）已应用。

### 布局组件还原（UI.html）
- [ ] 3.1 `TopBar`：`h-16`、`bg-surface dark:bg-surface-dim`、`border-b border-outline-variant dark:border-outline`、`md:pl-[280px]`，左侧 "Converter" 标题，右侧通知/帮助/头像。
- [ ] 3.2 `SideNav`：固定 `left-0 top-0 h-screen w-64`，`bg-surface-container-low dark:bg-surface-container-lowest`，`border-r`，`hidden md:flex`。包含 FileShift Logo、Converter / History / Settings 导航、Upgrade 按钮、Support / Account。
- [ ] 3.3 `BottomNav`：移动端 `md:hidden` 底部固定导航，含 Converter / History / Settings 图标与文字。
- [ ] 3.4 主内容区：`md:pl-64 pt-16 h-screen flex flex-col bg-background`，内部可滚动，`max-w-[1000px] mx-auto`。

### DropZone 还原（UI.html）
- [ ] 4.1 外层 `relative group cursor-pointer`。
- [ ] 4.2 内部容器：`border-2 border-dashed border-primary bg-surface-container-low rounded-xl p-xl min-h-[240px]`，居中 flex 列，`hover:bg-primary/5`。
- [ ] 4.3 图标容器：`bg-primary/10 p-lg rounded-full mb-md group-hover:scale-110 transition-transform`。
- [ ] 4.4 图标为 `cloud_upload`，大小 48px，颜色 `text-primary`。
- [ ] 4.5 标题与副标题文案、字体、颜色与原型一致。
- [ ] 4.6 拖拽交互：`dragover` 时内部容器添加 `bg-primary/10 scale-[1.01]`；`dragleave` 移除；`drop` 时将文件加入队列。

### FileQueue / FileRow 还原（UI.html）
- [ ] 5.1 `FileQueue` 卡片：`bg-surface-container-lowest rounded-xl border border-outline-variant overflow-hidden shadow-sm`。
- [ ] 5.2 表头：`bg-surface-container-low border-b border-outline-variant`，左侧 "FILE QUEUE" 大写 label，右侧文件数量 Badge（`bg-secondary-container text-on-secondary-container px-xs rounded-full`）。
- [ ] 5.3 列表项使用 `divide-y divide-outline-variant`。
- [ ] 5.4 `FileRow`：`flex items-center px-md py-md gap-md transition-colors`。
- [ ] 5.5 行内包含：文件图标（Material Symbols，按类型着色）、文件名（`font-code-md truncate`）、大小（`font-body-sm text-on-surface-variant`）。
- [ ] 5.6 Converting 状态显示进度条：`w-full bg-outline-variant h-1 rounded-full overflow-hidden`，内层 `bg-primary transition-all duration-500`。
- [ ] 5.7 状态 Badge：
  - `Ready`：`bg-surface-container-high text-on-surface-variant text-[10px] font-bold uppercase tracking-tighter`
  - `Converting`：`bg-primary-container text-on-primary`
  - `Completed`：`bg-green-100 text-green-700`
  - `Error`：`bg-error-container text-error`
- [ ] 5.8 目标格式 `Select`：`bg-surface border border-outline-variant rounded px-sm py-1 text-body-sm focus:border-primary`。Converting 时 `disabled opacity-50 cursor-not-allowed`。
- [ ] 5.9 Completed 状态显示下载按钮：`bg-primary text-on-primary px-sm py-1 rounded font-label-caps hover:brightness-110 active:scale-95`。
- [ ] 5.10 删除/取消按钮：`p-xs hover:text-error transition-colors`。
- [ ] 5.11 删除动画：行 `opacity-0 translate-x-5 transition-all duration-300` 后移除；基础过渡 `transition-all duration-200`。

### GlobalControls 还原（UI.html）
- [ ] 6.1 容器：`bg-surface-container-high border-t border-outline-variant h-20 w-full flex items-center px-xl gap-lg`。
- [ ] 6.2 左侧 "Global Target:" label + Select。
- [ ] 6.3 分隔线：`h-8 w-[1px] bg-outline-variant`。
- [ ] 6.4 "Clear All" 按钮含 `layers_clear` 图标。
- [ ] 6.5 "Convert All (N Files)" 按钮：`bg-primary hover:bg-primary-container text-on-primary px-xl py-md rounded-lg font-bold flex items-center gap-md shadow-lg active:scale-95`。

## 预期文件树
```
all to all/
├── CLAUDE.md
├── README.md
├── UI.html
├── package.json
├── vite.config.ts
├── tsconfig.json
├── tailwind.config.js
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── index.css
│   ├── components/
│   │   ├── layout/
│   │   │   ├── TopBar.tsx
│   │   │   ├── SideNav.tsx
│   │   │   └── BottomNav.tsx
│   │   ├── converter/
│   │   │   ├── DropZone.tsx
│   │   │   ├── FileQueue.tsx
│   │   │   ├── FileRow.tsx
│   │   │   └── GlobalControls.tsx
│   │   ├── history/
│   │   │   └── HistoryList.tsx
│   │   ├── settings/
│   │   │   └── SettingsPanel.tsx
│   │   └── ui/
│   │       ├── Button.tsx
│   │       ├── Select.tsx
│   │       ├── Badge.tsx
│   │       └── ProgressBar.tsx
│   ├── stores/
│   │   ├── fileQueueStore.ts
│   │   ├── historyStore.ts
│   │   └── settingsStore.ts
│   ├── hooks/
│   │   ├── useConversion.ts
│   │   └── useDropZone.ts
│   ├── lib/
│   │   ├── tauri.ts
│   │   ├── formats.ts
│   │   └── utils.ts
│   └── types/
│       └── index.ts
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    └── src/
        ├── main.rs
        ├── lib.rs
        ├── commands/
        │   └── mod.rs
        ├── converters/
        │   └── mod.rs
        └── utils/
            └── mod.rs
```

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 1 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
1.1 启动 ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（推进下一轮 / 修复阻塞问题）
```
