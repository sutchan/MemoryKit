# 任务清单（SSOT）

> 本文件是任务状态的**唯一来源**。按全局约定，当前清单只保留 `todo` / `doing` / `blocked` 任务与关键指标；`done` 条目即时归档到 `docs/tasks-done.md`，两处不重复。
> 状态：`todo` / `doing` / `done` / `blocked`。估时单位：人日（0.5 = 半天）。

## 当前快照（2026-12-11）

- 已完成：M0 骨架的 17 项基础任务 + CI 全绿修复 + `Cargo.lock` 入库（详见 `docs/tasks-done.md`）。
- 进行中：无（M0 收尾任务全部完成）。
- 阻塞：无。
- M0 出口条件：CI 四个 job 全绿（含 `--locked`）+ `status`/`optimize` 可跑。第六轮 run 48737891550 四个 job 全绿，`--locked` 校验通过。
- **真机验收（2026-12-11，Windows 11 build 26100，管理员模式）**：CLI `status`/`--version`/`/?`/`config show|set`/越界钳制全部通过；`optimize --json` 扫描 435、优化 352、保护跳过 72、回收约 7.8 GiB；`optimize --flush --json` 的 `flushed_modified`/`purged_standby` 均为 `true`（FR-04 通过）。**新发现 ISSUE-06：单次优化耗时 9.7s、`--flush` 17.4s，远超 NFR-03 的 P95 ≤2s。**

## M0 · 0.1.0 骨架（收尾）

| ID | 任务 | 状态 | 估时 | 依赖 | 验收（可衡量） |
| --- | --- | --- | --- | --- | --- |
| MK-013 | 首次编译验证 | done | 0.5 | MK-014 | 第五轮 run 四个 job 全绿 |
| MK-014 | 修复首次 CI 报告的问题 | done | 1 | — | `fmt` / `clippy` / `test` / `build-windows` 四个门禁全绿（共修 19 处格式 + 7 处 clippy + 5 处编译错误） |
| MK-015 | 本地轻量门禁 `scripts/preflight.ps1` | done | 0.5 | — | 11 项检查通过；已接入 CI `preflight` job（run 48737270559 通过） |
| MK-016 | 生成并提交 `Cargo.lock` | done | 0.5 | CI build artifact | 锁文件入库（344 个依赖包）；CI/Release 恢复 `--locked` |
| MK-018 | `--locked` 下的最终 CI 验证 | done | 0.5 | MK-013/014/015/016 | run 48737891550 四个 job 全绿且 lock 无漂移 |

## M1 · 0.5.0 基线齐平

> 全部任务依赖 M0 出口（CI 全绿 + 锁文件入库）。需 Windows 11 真机、管理员权限、注册表操作环境。

| ID | 任务 | 状态 | 估时 | 依赖 | 验收（可衡量） |
| --- | --- | --- | --- | --- | --- |
| MK-101 | 真机跑通非提权优化，比对任务管理器 | todo | 1 | M0 出口 | 回收量与任务管理器差值 ≤20% 或 ≤64 MB（禁止用"同数量级"这类不可衡量表述） |
| MK-102 | 提权路径：服务进程 + `--flush` | done | 1 | MK-101 | 真机验证：`flushed_modified`/`purged_standby` 均为 `true`（2026-12-11） |
| MK-103 | 托盘菜单联调（显示/优化/退出） | todo | 0.5 | MK-101 | 勾选项：显示主窗口生效 / 立即优化生效 / 退出生效 |
| MK-104 | 图标包切换即时生效 | todo | 0.5 | MK-103 | 4 套配色按 `icon.rs` 的 `PALETTES` 色值切换正确 |
| MK-105 | 开机自启写入与删除验证 | todo | 0.5 | MK-101 | `reg query HKCU\...\Run /v MemoryKit` 在写入后可见、删除后不存在 |
| MK-106a | FR 手工验收：核心 P0（FR-01~09、12~15、17~20） | todo | 2 | MK-101~105 | `docs/测试计划.md` 第 2 节对应 FR 逐项打勾，17 项全过 |
| MK-106b | FR 手工验收：P1（FR-10 置顶、FR-11 图标包、FR-16 单实例） | todo | 1 | MK-104、MK-103 | FR-10/11/16 三项各有独立验收记录（原 MK-106 漏 FR-10 独立任务） |

## M2 · 1.0.0 稳定版

| ID | 任务 | 状态 | 估时 | 依赖 | 验收（可衡量） |
| --- | --- | --- | --- | --- | --- |
| MK-201 | 边界用例全通过（测试计划第 3 节） | todo | 1 | M1 出口 | **13 条**全绿（原写 14 条，与测试计划实际的 13 条不符，已修正） |
| MK-202 | 200 次连续优化稳定性 | todo | 2 | MK-201 | 无崩溃；句柄数增长 <10%（补充量化阈值） |
| MK-203 | 性能指标达标 | todo | 2.5 | MK-201 | 冷启动 P95 ≤300ms / 常驻 ≤40MB / 包体积 ≤8MB / 单次优化 P95 ≤2s；真机实测 9.7s 需先 profile 定位（ISSUE-06） |
| MK-204 | 发布流水线跑通（tag → artifact → SHA256） | todo | 1 | M0+M1 出口 | Release 草稿含两个 exe + 校验和；发布前 CI 全绿校验生效 |
| MK-205 | 英文 README 与截图 | todo | 0.5 | MK-204 | 补截图素材（当前 `README.en.md` 无任何截图）；首发说明完整 |

## 跨模块补漏（原任务台账遗漏项）

| ID | 任务 | 状态 | 估时 | 依赖 | 验收（可衡量） |
| --- | --- | --- | --- | --- | --- |
| MK-021 | 补齐需求-任务映射 | doing | 0.5 | — | MO-1（一次成功率 ≥99%）、MO-2（可解释率 100%）在测试计划第 5 节有可量化公式 |
| MK-022 | 1.1 路线图补 ISSUE-02（TTC 字体） | todo | 0.1 | — | `docs/路线图.md` 1.1 节含 TTC 解析/随包字体条目 |
| MK-023 | 源码行数回归 NFR-10 目标 | doing | 2 | MK-014 | 已拆 5 个（rules→160、processes→193、config→195、output 225→102、engine 242→220）；剩 engine 220（core 编排逻辑，低于硬上限 250，拆分风险高） |
| MK-024 | 代码签名决策（PRD Q-01） | todo | 0.5 | — | 1.0 前给出 go/no-go；不签名则在 Release 说明中标注 SmartScreen 风险 |
| MK-025 | 统一仓库可见性与规范 | doing | 0.1 | — | 仓库公开（已确认 `private: false`）；`docs/项目规范.md` §7.5 改为"保持公开，或按发布策略调整" |

## 已知问题

| ID | 问题 | 影响 | 处理 |
| --- | --- | --- | --- |
| ISSUE-01 | 本机无 Rust 工具链，代码未经本地编译验证 | 只能依赖 CI 往返验证 | 已由 MK-013/014 通过 CI 修复闭环；本机可装工具链提速 |
| ISSUE-02 | `fonts.rs` 只支持单文件 TTF，`msyh.ttc` 不被采样 | 仅装雅黑的机器会降级英语 | MK-022 列入 1.1 |
| ISSUE-03 | `tray-icon` 与 egui 事件循环兼容性未经真机验证 | 托盘菜单可能无响应 | MK-103 验证 |
| ISSUE-04 | 未做代码签名 | 可能被 SmartScreen/AV 拦截 | MK-024 决策 |
| ISSUE-05 | 缺 `Cargo.lock` | 依赖版本浮动，构建不可复现 | 已闭环（MK-016 入库） |
| ISSUE-06 | 真机单次优化 9.7s、`--flush` 17.4s，远超 NFR-03 的 P95 ≤2s | 大进程量级下 UI 阻塞、体验差 | 需 profile 定位瓶颈；可能来自 `EmptyWorkingSet` 逐进程调用与两次全量快照；MK-203 跟进 |
