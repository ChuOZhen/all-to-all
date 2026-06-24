# Phase 8 — GitHub Actions CI & Phase 1 收尾

## 本轮目标
建立 GitHub Actions CI 工作流，确保每次 push / PR 自动运行 Rust 测试、前端类型检查/测试和 Tauri 构建；补充 README 中的 CI badge 与构建说明；完成 Phase 1 最后收尾。

## 上下文
引用 `CLAUDE.md`：
- §11 Phase 1 — MVP：包含 GitHub Actions CI。
- §12 GitHub & Open Source：
  - Branch strategy：`main`（stable） ← `dev` ← feature branches。
  - Commit convention：Conventional Commits（`feat:`, `fix:`, `chore:`, `docs:`）。
  - README must include：install instructions、supported formats table、build-from-source guide、contributing guide。
- §13 Code Quality Rules：测试通过（`cargo test`、`vitest`）。
- §14 Agent Workflow：更新 README 支持格式表。

当前已完成状态（Round 7 ✅）：
- 图像、数据/代码、文档转换、归档、多图→PDF、Settings 持久化、History 页面均已完成。
- 项目已通过 `cargo test`、`vitest`、`tsc --noEmit`、`vite build`。
- 尚无 `.github/workflows` 目录。

## 任务清单

### 1. GitHub Actions 工作流（`.github/workflows/build.yml`）
新建文件，包含两个 job：

#### Job 1: `lint-and-test`（Ubuntu 最快）
触发条件：`push` 和 `pull_request` 到 `main` 和 `dev`。
步骤：
- Checkout 仓库。
- 安装 Rust stable（`dtolnay/rust-toolchain@stable`）。
- 安装 Node.js 20（`actions/setup-node@v4`）。
- 安装系统依赖（Tauri on Linux）：
  ```yaml
  - name: Install dependencies
    run: |
      sudo apt-get update
      sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
  ```
- 缓存 cargo 和 npm：
  ```yaml
  - uses: actions/cache@v4
    with:
      path: |
        ~/.cargo/registry
        ~/.cargo/git
        target
        node_modules
      key: ${{ runner.os }}-cargo-node-${{ hashFiles('**/Cargo.lock', '**/package-lock.json') }}
  ```
- 运行 Rust 检查与测试：
  ```yaml
  - name: cargo check
    working-directory: src-tauri
    run: cargo check
  - name: cargo test
    working-directory: src-tauri
    run: cargo test
  ```
- 运行前端安装与测试：
  ```yaml
  - name: Install frontend dependencies
    run: npm ci
  - name: Type check
    run: npx tsc --noEmit
  - name: Run vitest
    run: npx vitest run
  ```

#### Job 2: `build-tauri`（可选，Linux only）
如果仓库希望展示 Tauri 构建能力，可添加此 job；若构建过慢或依赖过重，可在 README 中说明此 job 为可选。
步骤：
- 同样安装 Rust、Node、Linux 依赖。
- `npm ci`
- `npm run tauri build`（或 `cargo tauri build`），需要 `tauri-cli`。

> 本轮最低要求：Job 1 必须存在并通过；Job 2 为可选加分项，如果构建失败可先注释掉并在 README 说明。

### 2. README 更新
- 在 README 顶部添加 CI badge：
  ```markdown
  [![CI](https://github.com/<owner>/<repo>/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/<owner>/<repo>/actions/workflows/build.yml)
  ```
  使用占位符 `<owner>/<repo>`，让后续替换。
- 确认 README 已包含：
  - 项目简介
  - 安装说明（Prerequisites + npm install）
  - 技术栈
  - 支持格式表（已随各 Phase 更新）
  - 构建说明（Development + Build）
  - 贡献指南（Contributing）
- 若缺少上述章节，补充。

### 3. Phase 1 最终验证
- 运行本地验证命令并确认全部通过：
  ```bash
  cargo check --manifest-path src-tauri/Cargo.toml
  cargo test --manifest-path src-tauri/Cargo.toml
  npm ci
  npm run build
  npx vitest run
  ```
- 若发现任何失败，修复后再提交。

### 4. 可选：项目配置补充
- 若仓库根目录没有 `.gitignore`，确认已存在（之前 Builder 已添加则无需改动）。
- 确认 `package.json` 中已有 `scripts`：
  - `dev` / `build` / `test`（调用 vitest）
  - 若没有 `test`，添加 `"test": "vitest run"`。

## 验收标准
- [ ] `.github/workflows/build.yml` 存在，并在 push/PR 到 `main`/`dev` 时触发。
- [ ] CI 至少包含 Rust `cargo check`、`cargo test` 和前端 `tsc --noEmit`、`vitest run`。
- [ ] README 顶部有 CI badge，并包含安装、技术栈、支持格式、构建、贡献指南。
- [ ] 本地验证（`cargo test`、`vitest`、`npm run build`）全部通过。
- [ ] 无 TS `any`，无 class 组件，单文件 <400 行。
- [ ] （可选）`npm run tauri build` 可在 CI 或本地成功。

## 注意事项
- CI 工作流中的仓库名用 `<owner>/<repo>` 占位符，避免假设具体名称。
- 如果完整 Tauri 构建在 CI 中因平台依赖失败，优先保证 `lint-and-test` job 可用，并将 build job 注释或标记为 experimental。
- 不要修改 converter 业务逻辑。
- 这是 Phase 1 最后一轮；完成后应标记 `CLAUDE.md` §11 Phase 1 所有条目已完成。
