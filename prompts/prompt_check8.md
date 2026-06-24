# Check 8 — GitHub Actions CI & Phase 1 收尾检查

## 检查范围
- `.github/workflows/build.yml` 工作流。
- `README.md` CI badge 与文档完整性。
- 本地验证结果。
- Phase 1 完成情况。

## 检查清单

### CI 工作流
- [ ] 8.1 `.github/workflows/build.yml` 存在。
- [ ] 8.2 触发条件为 `push` 和 `pull_request` 到 `main` 和 `dev`。
- [ ] 8.3 包含 `lint-and-test` job，至少执行：
  - `cargo check`
  - `cargo test`
  - `npm ci`
  - `npx tsc --noEmit`
  - `npx vitest run`
- [ ] 8.4 （可选）包含 `build-tauri` job 或明确说明为可选/注释。
- [ ] 8.5 使用了合适的缓存策略（cargo + npm）。
- [ ] 8.6 Linux 依赖安装步骤正确（若包含 Tauri 构建）。

### README
- [ ] 8.7 README 顶部有 CI badge，链接到 `.github/workflows/build.yml`。
- [ ] 8.8 README 包含项目简介。
- [ ] 8.9 README 包含安装说明。
- [ ] 8.10 README 包含技术栈。
- [ ] 8.11 README 包含支持格式表（图像、数据、文档、归档、多图 PDF）。
- [ ] 8.12 README 包含构建说明（Development + Production Build）。
- [ ] 8.13 README 包含贡献指南。

### 本地验证
- [ ] 8.14 `cargo check` 通过。
- [ ] 8.15 `cargo test` 通过。
- [ ] 8.16 `npm run build` 通过。
- [ ] 8.17 `npx vitest run` 通过。
- [ ] 8.18 无 TS `any`，无 class 组件，单文件 <400 行。

### Phase 1 完成
- [ ] 8.19 `CLAUDE.md` §11 Phase 1 所有条目已实现或标记为已完成。
- [ ] 8.20 未实现 Phase 2+ 功能（FFmpeg、LibreOffice、HEIC、完整视频/音频/字体转换、自动更新等）。

## 报告格式要求
请 Agent 3 按以下格式返回检查结果：

```
# Check 8 Report

## 总体状态
- 结果：通过 / 部分通过 / 不通过
- 阻塞问题数：N
- 轻微问题数：N

## 逐项结果
8.1 CI 工作流存在 ... ✅/❌（备注）
...

## 阻塞问题清单
- 问题描述 + 建议修复

## 轻微问题清单
- 问题描述

## 下一步建议
（Phase 1 完成 / 修复阻塞问题）
```
