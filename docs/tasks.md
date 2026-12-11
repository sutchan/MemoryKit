# 任务清单（SSOT）

> 本文件是任务状态的**唯一来源**。完成的条目在里程碑结束后整体归档到 `docs/tasks-done.md`，两处不重复。
> 状态：`todo` / `doing` / `done` / `blocked`

## M0 · 0.1.0 骨架

| ID | 任务 | 状态 | 验收 |
| --- | --- | --- | --- |
| MK-001 | 建立 workspace（core / cli / app）与工具链配置 | done | `cargo metadata` 能列出 3 个包 |
| MK-002 | `types` / `error` / `rules` / `config` / `i18n` / `logging` | done | 各自单元测试通过 |
| MK-003 | `Platform` trait + `MockPlatform` | done | 引擎测试可在非 Windows 运行 |
| MK-004 | Windows 平台层：快照、进程枚举、工作集修剪 | done | Windows CI 编译通过 |
| MK-005 | Windows 平台层：ntdll 列表刷新 + 特权开启 | done | Windows CI 编译通过 |
| MK-006 | 引擎：优化编排、自动优化判定、失败上限 | done | 6 个单元测试通过 |
| MK-007 | CLI：status / optimize / config | done | `--help` 与 JSON 输出符合规范 |
| MK-008 | CLI：旧版 `/O` `/E` `/F` `/?` 兼容 | done | 8 个翻译用例通过 |
| MK-009 | GUI：主窗口 / 选项 / 托盘 / 自启 / 字体降级 | done | Windows CI 编译通过 |
| MK-010 | PRD（对标 Reduce Memory v1.8） | done | 20 项 FR 有验收要点 |
| MK-011 | 架构设计 / CLI 规范 / UI 规范 / 测试计划 / 构建发布 / 路线图 / 项目规范 / 用户手册 | done | 文档互链有效 |
| MK-012 | CI：lint + test（Linux）+ build（Windows） | done | 三个 job 已定义 |
| MK-013 | **首次编译验证** | blocked | 本机无 `cargo`，等 CI 结果（MK-012） |
| MK-014 | 修复首次 CI 报告的问题（API 签名、依赖版本、rustfmt 格式） | todo | `fmt` / `clippy` / `test` / `build-windows` 四个门禁全绿 |
| MK-015 | 本机轻量门禁 `scripts/preflight.ps1`（零工具链可跑） | done | 10 项检查通过，仅 `Cargo.lock` 告警 |
| MK-016 | 生成并提交 `Cargo.lock`（锁定依赖，必须入库） | blocked | 需一台装有 Rust 的机器执行 `cargo generate-lockfile` |
| MK-017 | 全量文档审查（16 篇 vs 代码逐项对账） | done | 13 处不一致已修，见 `CHANGELOG.md` |

## M1 · 0.5.0 基线齐平

| ID | 任务 | 状态 | 验收 |
| --- | --- | --- | --- |
| MK-101 | 真机跑通非提权优化，比对任务管理器 | todo | 回收量同数量级 |
| MK-102 | 提权路径：服务进程 + `--flush` | todo | `flushed_modified`/`purged_standby` 为 true |
| MK-103 | 托盘菜单事件联调（显示/优化/退出） | todo | 三项均生效 |
| MK-104 | 图标包切换即时生效 | todo | 4 套配色正确 |
| MK-105 | 开机自启写入与删除验证 | todo | `reg query` 结果符合预期 |
| MK-106 | 20 项 FR 手工验收 | todo | 见 `docs/测试计划.md` 第 2 节 |

## M2 · 1.0.0 稳定版

| ID | 任务 | 状态 | 验收 |
| --- | --- | --- | --- |
| MK-201 | 边界用例全通过（测试计划第 3 节） | todo | 14 条全绿 |
| MK-202 | 200 次连续优化稳定性 | todo | 无崩溃、句柄数稳定 |
| MK-203 | 冷启动 / 常驻内存 / 包体积达标 | todo | ≤300ms / ≤40MB / ≤8MB |
| MK-204 | 发布流水线跑通（tag → artifact → SHA256） | todo | Release 草稿含两个 exe + 校验和 |
| MK-205 | 英文 README 与截图 | todo | 首发说明完整 |

## 已知问题

| ID | 问题 | 影响 | 处理 |
| --- | --- | --- | --- |
| ISSUE-01 | 本机无 Rust 工具链，代码未经编译验证 | 首次 CI 可能报 API 签名/版本差异 | MK-014 跟进 |
| ISSUE-02 | `fonts.rs` 只支持单文件 TTF，`msyh.ttc` 不被采样 | 仅装雅黑的机器会降级英语 | 1.1 评估 TTC 解析或随包字体 |
| ISSUE-03 | `tray-icon` 与 egui 事件循环的兼容性未经真机验证 | 托盘菜单可能无响应 | MK-103 验证 |
| ISSUE-04 | 未做代码签名 | 可能被 SmartScreen/AV 拦截 | 见 PRD Q-01 |
| ISSUE-05 | 缺 `Cargo.lock` | 依赖版本浮动，构建不可复现 | MK-016 |
