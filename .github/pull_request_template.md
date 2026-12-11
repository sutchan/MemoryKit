## 变更说明

<!-- 一句话说清改了什么、为什么改 -->

## 关联需求与任务

<!-- 必填：对应 docs/PRD.md 的 FR-xx / NFR-xx，或 docs/tasks.md 的 MK-xxx -->

- 需求 / 任务：

## 影响面

- [ ] 仅内部实现，无对外契约变化
- [ ] 改了 CLI 参数或 JSON 字段 → 已同步 `docs/CLI规范.md`
- [ ] 改了界面 → 已同步 `docs/UI-UX规范.md`
- [ ] 改了配置字段或默认值 → 已同步 `docs/PRD.md` §8
- [ ] 改了行为 → 已更新 `CHANGELOG.md` 的 `[Unreleased]`

## 测试方式

<!-- 必填：怎么验证这次改动生效 -->

- [ ] `cargo fmt --all -- --check` 通过
- [ ] `cargo clippy -p memorykit-core -p memorykit-cli --all-targets -- -D warnings` 通过
- [ ] `cargo test -p memorykit-core -p memorykit-cli` 通过
- [ ] 手工验证步骤：

## 安全与隐私自查

- [ ] 未引入网络依赖、未引入遥测
- [ ] 日志未新增记录命令行、文件路径、用户名
- [ ] 未修改 `safe_list.rs` 的关键进程保护清单（如需修改请单独说明理由）

## 截图 / 日志

<!-- 界面改动请附截图；非界面改动可留空 -->
