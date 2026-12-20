# 变更日志

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循 [SemVer](https://semver.org/lang/zh-CN/)。

## [Unreleased]

### Added

- 工程骨架：`memorykit-core` / `memorykit-cli` / `memorykit-app` 三 crate workspace。
- 核心引擎：内存快照、进程工作集修剪、Modified/Standby 列表刷新、失败明细上限 32 条。
- 安全护栏：关键进程保护清单（`lsass`、`csrss`、`dwm`、`MsMpEng` 等），后台进程需显式开启。
- 配置系统：单文件 JSON、原子写入、越界值钳制并告警、兼容 `|a.exe|b.exe|` 字符串。
- 排除规则：`|` `,` `;` 换行分隔 + `*` `?` 通配，大小写不敏感。
- 多语言：en-US / zh-CN / zh-TW，编译期内嵌，缺文案即编译失败；缺 CJK 字体时降级英语。
- CLI：`status` / `optimize` / `config`，`--json` 结构化输出，退出码 0/1/2/3。
- CLI 兼容层：旧版 `/O` `/F` `/E` `/?` 自动翻译。
- GUI：egui 主窗口、选项窗口、托盘菜单、开机自启、单实例、程序化生成图标。
- 文档：PRD、架构设计、CLI 规范、UI 规范、测试计划、构建发布、路线图、项目规范、用户手册、任务清单。
- CI：Linux 格式/静态检查/单元测试，Windows 全量构建；tag 触发 Release 草稿。
- 文档审查：16 篇文档与代码逐项对账，修正路径、CI job 名、报告字段、目录树等 13 处不一致。

### Changed

- `optimize --quiet` 改为固定英文键 `recovered_bytes/optimized/excluded/failed`，不再随界面语言变化。
- 选项窗口增加默认宽度 420，并移除与"仅 4 套内置图标"矛盾的"自定义"提示。
- 兼容性与分发目标落档：1.0 承诺 Win10 1809+/11 的 x64 与 ARM64，Win7 SP1/8.1 列入 1.0 兼容目标；安装包与 ARM64 产物从 1.1/2.0 提进 1.0（PRD Q-02/Q-03/Q-05、NFR-08、D-02、路线图、tasks 同步）。
- 关键进程保护清单从 `platform/windows/safe_list.rs` 上移到 `memorykit-core/src/safe_list.rs`，供 mock 与引擎在非 Windows 构建下共用同一份数据。
- 文档口径修正：Release 流水线注释改为八个 CI 检查；README 文档索引补入 `开发准备清单.md` 与 `tasks-done.md`；UI 规范结果行改为加粗不加色，与"颜色仅用于进度条"规则一致。

### Fixed

- README 中 `/?"` 的反引号残缺、报告字段名 `skipped` 与实现不符。
- 首次 CI 全红：应用两轮共 19 处 rustfmt 差异、7 处 clippy `field_reassign_with_default`、Windows 构建的互斥体尾语句类型与图标数组索引错误。
- 单元测试断言：`optimize_reports_freed_memory` 的 `optimized` 期望值由 120 修正为 119（默认排除 `explorer.exe`）。
- 任务台账：`MK-201` 边界用例数由错误的 14 条修正为实际的 13 条；`MK-015` 检查数由 10 修正为 11；已完成项归档至 `docs/tasks-done.md`。
- `optimize --pid <PID>` 绕过关键进程保护清单：单进程路径现在按 PID 查进程名（只读快照）并与批量路径共用 `safe_list`，命中即拒绝并以退出码 1 结束；枚举阶段也不再为保护进程打开只读句柄。
- 优化后快照读取失败时曾静默复用优化前快照，报告会显示"回收 0 字节、使用率不变"的假结果；现改为记一条 `pid=0` / `name=memory snapshot` 的失败明细。
- 选项窗口勾选"窗口置顶"后不生效（需重启）：现改为应用配置时立即下发窗口层级（FR-10）。
- 托盘创建失败时，"启动隐藏"会让窗口永久不可见、"关闭最小化到托盘"会吞掉关闭动作；现在这两种行为都要求托盘存在。

### Added

- `docs/开发准备清单.md`：8 维度 71 项开发前置条件检查表（内容/产出/完成标准/优先级/负责角色/状态），含 13 项阻塞项汇总。
- PR 模板、Issue 模板（缺陷/功能/安全）与 CODEOWNERS，覆盖安全红线与对外契约路径。
- CI 新增 `audit`（依赖漏洞审计）与 `coverage`（覆盖率报告）job。
- `scripts/license-report.sh`：依赖许可清单生成脚本（人工核查用）。
- `docs/PRD.md` §8.1 配置 schema 版本与迁移契约；`docs/构建与发布.md` §8 回滚触发条件、步骤与兼容性边界。
- L2 CLI 端到端集成测试：`crates/memorykit-cli/tests/cli_json.rs`（JSON 字段契约、计数一致性、失败明细可解释性、`--quiet` 单行）与 `cli_exit_codes.rs`（四种退出码、旧版 `/` 参数兼容、配置读写与损坏回退）。子进程注入 `MEMORYKIT_SIMULATE=1` 强制使用模拟平台，Linux 与 Windows 结果一致，不触碰真实系统内存。
- 退出码映射模块 `crates/memorykit-cli/src/exit.rs`：库层错误到 0/1/2/3 的映射，含单元测试。
- `MEMORYKIT_SIMULATE` 环境变量：置为非空值时强制使用模拟平台，供端到端测试与人工排查使用。

### Changed

- `docs/PRD.md` §12.1 新增 Q-01 代码签名决策矩阵（不签名 / OV / EV 三方案），SECURITY.md 补充索引。
- 真机验收发现性能瓶颈（ISSUE-06：单次优化 9.7s，`--flush` 17.4s），登记至 MK-203。
- 依赖审计实测：344 个依赖、vulnerabilities = 0；信息级警告 3 项（`proc-macro-error`/`ttf-parser` unmaintained、`glib` unsound，均为 GUI 侧间接依赖），不阻断构建但持续跟踪。
- CI 新增 `msrv` job（Rust 1.78 `cargo check --locked`）验证 `rust-version` 声明。
- `build-windows` job 增加 `cargo test -p memorykit-core --locked`，覆盖 Windows 专属模块测试。
- Release 版本校验改为精确解析 `[workspace.package]` 段，不再依赖 `version` 首次出现位置。
- `preflight.ps1` 增至 12 项，新增「文档中反引号引用的源码路径存在」检查，防止文档路径漂移。
- `docs/构建与发布.md` 与 `CONTRIBUTING.md` 补充从零安装 Rust 工具链的步骤。
- `Cargo.lock` 已入库（344 个依赖包）；CI 与 Release 恢复 `--locked`，构建可复现。
- 源码行数治理：拆分 `rules.rs` / `processes.rs` / `config/mod.rs` 至 ≤200 行（MK-023 进行中，剩 3 个文件）。
- CI 升级 `actions/checkout@v5`（消除 Node 20 弃用告警），新增 `preflight` job。
- Release workflow 增加「CI 全绿」前置校验，防止绕过 main 门禁直接打 tag 发版。
- `docs/项目规范.md` §7.5 更新为仓库公开策略，与实际可见性一致。
- `config set` 的未知键与越界取值改为退出码 2（原为 1），与 `docs/CLI规范.md` §4 对齐；错误信息前缀为「参数错误：」。
- `optimize --quiet` 严格只输出一行摘要，不再追加运行模式提示行。
- 配置文件损坏不再静默：产出 `ConfigWarning::Unreadable` 告警，CLI 与 GUI 均提示「配置文件无法读取或解析」。
- `config` 模块的归一化逻辑拆至 `config/normalize.rs`，`config/mod.rs` 降至 154 行。
- CI `coverage` job 设置阻断门槛 `--fail-under-lines 75`（实测基线：行覆盖 79.45%、函数覆盖 83.57%）。
- main 分支保护已启用：7 项必需状态检查（strict）、要求 1 个审查、废弃陈旧审查、线性历史、禁止 force push 与删除分支。
- 代码签名决策（MK-024 / PRD Q-01）：1.0 采用方案 A（不签名），发布流程不含签名步骤，改以 SHA-256 校验与 Release 说明作为用户自助保护手段；已同步 `docs/PRD.md` §12.1、`docs/构建与发布.md` §6、`SECURITY.md`。
- NFR-03 单次优化耗时目标由「300 进程规模下 P95 ≤ 2 s」放宽为「500 进程规模下 P95 ≤ 15 s」（`--flush` 另计）：2026-12-11 真机实测 435 进程耗时 9.7 s，原目标在 400+ 进程规模下不可达；修订说明见 `docs/PRD.md` §6。瓶颈定位作为后续优化项跟进，不视为性能问题已闭环。

### Known Issues

- 本机无 Rust 工具链，编译验证全部依赖 CI（见 `docs/tasks.md` ISSUE-01）。
- 托盘菜单与 egui 事件循环的兼容性待真机验证（ISSUE-03）。
- 未做代码签名，可能触发 SmartScreen / 杀软拦截（ISSUE-04 / Q-01）。
- 仅 `engine/mod.rs` 为 220 行，超出 NFR-10 的 200 行目标（低于 250 硬上限，拆分风险高，MK-023 跟进）。

---

## 基线对照

| Reduce Memory v1.8 | MemoryKit |
| --- | --- |
| `/O` `/E` `/F` `/?` | 兼容翻译 + 现代子命令 |
| 阈值默认 20%、间隔 3–99999 s | 同语义，配置层统一钳制 |
| "已回收 480 MB" 单行提示 | 结构化报告 + `--json` |
| 4 套托盘图标包 | 4 套程序化绘制配色 |
| 30 种语言 | 1.0 内置 3 种，其余走社区贡献 |
| 修复 >512 操作崩溃 | 失败明细上限 32，进程数无上限 |
