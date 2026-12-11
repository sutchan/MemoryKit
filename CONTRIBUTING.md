# 贡献指南

## 开始之前

1. 读 [`docs/项目规范.md`](docs/项目规范.md)（编码、提交、文档规则）。
2. 读 [`docs/架构设计.md`](docs/架构设计.md)（模块边界：系统调用只能出现在 `platform/`）。
3. 在 [`docs/tasks.md`](docs/tasks.md) 找到或新增任务，再到 Issue 里链接它。

## 环境

若本机未安装 Rust，先按 [`docs/构建与发布.md`](docs/构建与发布.md) §1.1 的步骤安装 rustup 与 MSVC Build Tools。

```powershell
rustup show                 # 应识别 rust-toolchain.toml（stable）
cargo build --workspace     # Windows 上可编译 GUI
```

Linux/macOS 只能编译 core 与 cli，这是预期行为（GUI 依赖 Windows 目标）。
本机无工具链时不要臆测编译结论，以 CI 为准。

## 开发流程

```powershell
git switch -c feat/short-name
# ... 改动 ...
cargo fmt --all
cargo clippy -p memorykit-core -p memorykit-cli --all-targets -- -D warnings
cargo test -p memorykit-core -p memorykit-cli
```

GUI 改动需在 Windows 上 `cargo build -p memorykit-app` 并通过手工验收（`docs/测试计划.md` 第 4 节相关项）。

## PR 检查清单

- [ ] 关联 `docs/tasks.md` 中的任务 ID
- [ ] `cargo fmt` / `clippy -D warnings` / `test` 全绿
- [ ] 新增公开项有文档注释
- [ ] 未引入网络依赖、未记录隐私数据
- [ ] 若改了 CLI 参数或 JSON 字段，同步 `docs/CLI规范.md`
- [ ] 若改了界面，同步 `docs/UI-UX规范.md`
- [ ] 若改了行为，更新 `CHANGELOG.md` 的 Unreleased

## 常见贡献场景

### 新增一种界面语言

1. `crates/memorykit-core/src/i18n/mod.rs`：在 `Lang` 加枚举与 `ALL`、`from_tag`、`tag`、`display_name`、`auto_detect` 分支。
2. 在 `crates/memorykit-core/src/i18n/texts.rs` 的 `texts!` 表里为**每一条**文案补一列（三语必须同时给出，漏写直接编译失败）。
3. 字体：该语言若无系统字体支持，需在 `crates/memorykit-app/src/fonts.rs` 增加候选路径。

### 新增一套托盘图标

1. `crates/memorykit-app/src/icon.rs` 的 `PALETTES` 增加一组 RGB。
2. `crates/memorykit-core/src/config/mod.rs` 的 `ICON_PACK_COUNT` +1。
3. 同步 `docs/UI-UX规范.md` 第 7 节。

### 新增 Windows 系统调用

1. 在 `platform/windows/` 新建或扩展模块，保持文件 ≤200 行。
2. 用 `Result<T>` 返回，错误统一走 `Error::win32(op, code)`。
3. 在 `docs/架构设计.md` 第 4 节的 API 映射表补一行（含权限与失败表现）。
4. 在 `safe_list.rs` 评估是否需要新增保护项。

## 提交信息

```
feat(core): 支持 PurgeLowPriorityStandbyList
fix(app): 修复托盘退出被最小化拦截
docs(prd): 补充 FR-15 验收标准
```

一个提交一件事；格式化和功能改动分开提交。

## 行为准则

- 讨论技术，不针对个人。
- 不提交未经验证的「收益承诺」文案（例如"提升 30% 性能"）。
- 不引入与产品底线冲突的功能：网络、遥测、驱动、系统策略修改。
