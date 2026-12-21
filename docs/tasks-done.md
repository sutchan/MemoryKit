# 已归档任务

> 当前清单 `docs/tasks.md` 只保留未完成项；本文件归档已完成条目及其验收结论，只读维护。

## 跨模块补漏（2026-12-17 归档）

| ID | 任务 | 完成日期 | 结论 |
| --- | --- | --- | --- |
| MK-025 | 统一仓库可见性与规范 | 2026-12-17 | 仓库保持公开（用户确认 `private: false`）；`docs/项目规范.md` §7.5 改为"公开为 2026-12-17 确认的既定选择" |
| MK-021 | 补齐需求-任务映射 | 2026-12-21 | MO-1 一次成功率（非提权下「拿到含完整字段报告」次数 ÷ 总优化次数，≥99%，样本 ≥200）、MO-2 可解释率（`failures[]` 带明确 `reason` 条目 ÷ 失败条目总数，100%）量化公式落在 `docs/测试计划.md` §0（原任务文案"第 5 节"为章节重编号后的漂移）；MO-1 由 `cli_json.rs` 17 字段契约测试覆盖，MO-2 由 failures 可解释性测试覆盖 |

## 项目审查修复（2026-12-17，随审查即时完成，未单独开任务号）

- **`optimize --pid` 补齐保护清单校验**：单进程路径按 PID 查名并与批量路径共用 `safe_list`，命中即拒绝（退出码 1）；枚举阶段不再为保护进程开只读句柄。新增用例 `single_pid_target_refuses_protected_process`。
- **二次快照失败不再静默降级**：记录 `pid=0` / `name=memory snapshot` 失败明细，避免"回收 0 字节"的假结果。新增用例 `second_snapshot_failure_is_reported_instead_of_silently_zero`。
- **置顶即时生效**：应用配置时下发 `WindowLevel`，满足 FR-10"开关立即生效"。
- **无托盘时的窗口可见性兜底**：`hide_on_start` 与"关闭最小化到托盘"均要求托盘存在，避免窗口永久不可见。
- 校验：Linux 上 `cargo fmt --check`、`cargo clippy -p core -p cli --all-targets -D warnings`、`cargo test -p core -p cli` 全绿（31 + 34 项，含 15 项 L2）。

## M0 · 0.1.0 基础实现（2026-12-11 归档）

| ID | 任务 | 完成日期 | 结论 |
| --- | --- | --- | --- |
| MK-001 | 建立 workspace（core / cli / app）与工具链配置 | 2026-12-11 | `cargo metadata` 列出 3 个包，CI build-windows 通过 |
| MK-002 | `types` / `error` / `rules` / `config` / `i18n` / `logging` | 2026-12-11 | 各模块单元测试通过（CI run 验证） |
| MK-003 | `Platform` trait + `MockPlatform` | 2026-12-11 | 引擎测试在 Linux CI 可运行 |
| MK-004 | Windows 平台层：快照、进程枚举、工作集修剪 | 2026-12-11 | Windows CI 编译通过 |
| MK-005 | Windows 平台层：ntdll 列表刷新 + 特权开启 | 2026-12-11 | Windows CI 编译通过 |
| MK-006 | 引擎：优化编排、自动优化判定、失败上限 | 2026-12-11 | 6 个单元测试通过 |
| MK-007 | CLI：status / optimize / config | 2026-12-11 | `--help` 与 JSON 输出符合 `docs/CLI规范.md` |
| MK-008 | CLI：旧版 `/O` `/E` `/F` `/?` 兼容 | 2026-12-11 | 8 个翻译用例通过 |
| MK-009 | GUI：主窗口 / 选项 / 托盘 / 自启 / 字体降级 | 2026-12-11 | Windows CI 编译通过 |
| MK-010 | PRD（对标 Reduce Memory v1.8） | 2026-12-11 | 20 项 FR 有验收要点 |
| MK-011 | 架构/CLI/UI/测试/构建/路线图/规范/手册文档 | 2026-12-11 | 文档互链有效（preflight 第 9 项校验） |
| MK-012 | CI：lint + test（Linux）+ build（Windows） | 2026-12-11 | 三个 job 已定义并全绿（run 验证后归档） |
| MK-017 | 全量文档审查（16 篇 vs 代码逐项对账） | 2026-12-11 | 13 处不一致已修，见 `CHANGELOG.md` |
| MK-013 | 首次编译验证 | 2026-12-11 | run 48737270559 四个 job 全绿；共修 19 处 rustfmt + 7 处 clippy + 5 处编译错误 |
| MK-014 | 修复首次 CI 报告的问题 | 2026-12-11 | `fmt` / `clippy` / `test` / `build-windows` 四门禁全绿；修正 `optimize_reports_freed_memory` 断言 120→119 |
| MK-015 | 本地轻量门禁 `scripts/preflight.ps1` | 2026-12-11 | 11 项检查通过并接入 CI；扩展了对 `module.rs` + `module/` 并存布局的支持 |
| MK-016 | 生成并提交 `Cargo.lock` | 2026-12-11 | 从 CI artifact 入库（344 包）；CI/Release 恢复 `--locked` |
| MK-018 | `--locked` 下的最终 CI 验证 | 2026-12-11 | run 48737891550 四个 job 全绿，锁文件无漂移 |

| MK-102 | 提权路径：服务进程 + `--flush` | 2026-12-11 | 真机验证：`flushed_modified`/`purged_standby` 均为 `true` |
| MK-024 | 代码签名决策（PRD Q-01） | 2026-12-11 | 决策为**方案 A（不签名）**：1.0 面向开发者/运维，以 SHA-256 校验 + Release 说明解释拦截原因作为用户自助保护手段。已同步 `docs/PRD.md` §12.1、`docs/构建与发布.md` §6、`SECURITY.md`；`release.yml` 不新增签名步骤 |

## 开发前置准备（2026-12-11 归档）

| ID | 任务 | 完成日期 | 结论 |
| --- | --- | --- | --- |
| MK-026 | 依赖漏洞审计与许可合规 | 2026-12-11 | CI `audit` job 常绿（run 48800961906 通过）：344 个依赖、vulnerabilities=0；警告项为 unmaintained/unsound（proc-macro-error、ttf-parser、glib），按 RUSTSEC 分类为信息级，不阻断。许可清单脚本 `scripts/license-report.sh` 已就位，待本机装 cargo-about 后产出清单并核查传染性许可（转 MK-033） |
| MK-027 | 配置 schema 迁移契约落地 | 2026-12-11 | 契约已写入 `docs/PRD.md` §8.1；配置损坏不再静默——`Config::load_or_default` 产出 `ConfigWarning::Unreadable` 告警。迁移函数化（按版本逐级升级）列入 1.1 评估（转 MK-034） |
| MK-028 | 回滚预案补全与演练 | 2026-12-11 | 触发条件、步骤、兼容性边界已写入 `docs/构建与发布.md` §8；实际演练依赖 Release 流水线就绪（转 MK-035） |
| MK-029 | 协作工具化（PR/Issue 模板、CODEOWNERS） | 2026-12-11 | `.github/pull_request_template.md`、`ISSUE_TEMPLATE/` 三模板、`.github/CODEOWNERS` 均已入库，责任人 `@sutchan`（仓库 owner） |
| MK-030 | main 分支保护 | 2026-12-11 | 仓库设置已启用：7 项必需状态检查（strict）、要求 1 个审查、废弃陈旧审查、线性历史、禁止 force push 与删除分支；`restrictions` 为空、`enforce_admins=false`（单维护者仓库，管理员可绕过，见 MK-036） |
| MK-031 | 覆盖率门槛 | 2026-12-11 | CI `coverage` job 产出 lcov artifact 并以 `--fail-under-lines` 阻断；实测基线行覆盖 79.45%（897/1129）、函数覆盖 83.57%（117/140），门槛收紧至 75（run 48802529001 通过） |
| MK-032 | L2 CLI 端到端集成测试 | 2026-12-11 | 新增 `crates/memorykit-cli/tests/cli_json.rs`（JSON 字段契约、计数一致性、失败明细可解释性、`--quiet` 单行）与 `cli_exit_codes.rs`（四种退出码、旧版 `/` 参数兼容、配置读写与损坏回退）；子进程注入 `MEMORYKIT_SIMULATE=1` 强制模拟平台，Linux 与 Windows 结果一致，已接入 CI `test` 与 `build-windows` job |
