# MemoryKit · 内存管家

用 Rust 重写的 Windows 内存优化工具：**看得见发生了什么**的一键回收。

对标 [Sordum Reduce Memory v1.8](https://www.sordum.org/9197/reduce-memory-v1-8/) 的功能集（工作集修剪、`/F` 列表刷新、阈值自动优化、托盘、开机自启、多语言，以及 `/O` `/E` `/F` `/?` 命令行），但为每个动作提供结构化报告——扫描了多少、优化了多少、谁被排除、谁失败、为什么。

> 独立实现：不包含、不反编译、不借鉴原项目的代码与图标资源，产品名与商标亦不相同。

## 特性

- **一键回收**：`EmptyWorkingSet` 修剪进程工作集，200 个进程量级约 0.3–1 s。
- **可选深度清理**：`/F` 等价能力，刷新 Modified Page List 并清理 Standby List（需管理员）。
- **安全护栏**：`lsass`、`csrss`、`dwm`、`MsMpEng` 等关键进程永不触碰，且不可通过配置解除。
- **可解释报告**：每次优化产出 `{scanned, optimized, excluded, failed, skipped_small, skipped_protected, failures[]}`，CLI 支持 `--json`。
- **阈值自动优化**：使用率超过阈值且间隔已到才触发，间隔 3–99999 秒（越界自动钳制）。
- **零网络**：不发任何请求、不含遥测；日志只有进程名与 PID。
- **单文件绿色版**：两个 exe，解压即用，无运行时依赖。

## 快速开始

```powershell
# 桌面端
.\memorykit-gui.exe

# 命令行
.\memorykit.exe status
.\memorykit.exe optimize
.\memorykit.exe optimize --flush --json      # 需管理员
.\memorykit.exe config set threshold-percent 30
```

旧写法依然可用：`memorykit.exe /O`、`/F`、`/E chrome.exe`、`/?`。

完整用法见 [`docs/用户手册.md`](docs/用户手册.md) 与 [`docs/CLI规范.md`](docs/CLI规范.md)。

## 从源码构建

```powershell
cargo build --release --workspace
# 产物：target\release\memorykit.exe、target\release\memorykit-gui.exe
```

质量门禁：

```powershell
cargo fmt --all
cargo clippy -p memorykit-core -p memorykit-cli --all-targets -- -D warnings
cargo test -p memorykit-core -p memorykit-cli
```

Windows 全量构建（含 GUI）由 CI 的 `build-windows` job 验证；本机缺工具链时以 CI 为准。

## 目录结构

```
crates/memorykit-core   逻辑与平台层（Platform trait，Linux 可测）
crates/memorykit-cli    memorykit.exe
crates/memorykit-app    memorykit-gui.exe（egui + 托盘）
docs/                   需求、架构、规范、测试、发布、路线图、任务
scripts/                本地轻量门禁（preflight.ps1，无需 Rust 工具链）
.github/workflows/      CI 与发布流水线
```

## 文档

| 文档 | 内容 |
| --- | --- |
| [docs/PRD.md](docs/PRD.md) | 产品需求（20 项 FR + 非功能指标 + 风险） |
| [docs/架构设计.md](docs/架构设计.md) | 模块职责、数据流、Windows API 映射、设计决策 |
| [docs/CLI规范.md](docs/CLI规范.md) | 命令、JSON 契约、退出码、旧参数兼容 |
| [docs/UI-UX规范.md](docs/UI-UX规范.md) | 布局、配色、状态机、文案规范 |
| [docs/测试计划.md](docs/测试计划.md) | 覆盖矩阵、边界用例、手工验收清单 |
| [docs/构建与发布.md](docs/构建与发布.md) | 构建、CI、版本管理、发布检查清单 |
| [docs/路线图.md](docs/路线图.md) | 0.1 → 2.0 里程碑 |
| [docs/项目规范.md](docs/项目规范.md) | 代码、文档、提交、安全红线 |
| [docs/开发准备清单.md](docs/开发准备清单.md) | 开发前置条件与逐项验收对照 |
| [docs/用户手册.md](docs/用户手册.md) | 面向使用者的操作说明与 FAQ |
| [docs/tasks.md](docs/tasks.md) | 任务唯一来源 |
| [docs/tasks-done.md](docs/tasks-done.md) | 已完成任务归档 |

## 兼容性

Windows 10 1809+ / Windows 11，x64 与 ARM64。Windows 7 SP1 / 8.1 为 1.0 兼容目标，需真机验证（旧系统不经 CI，问题以真机实测为准）。

## 许可证

[MIT](LICENSE)。使用前请阅读 [SECURITY.md](SECURITY.md) 中关于杀软误报的说明。
