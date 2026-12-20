# 安全说明

## 这个程序会对系统做什么

| 行为 | API | 权限 | 说明 |
| --- | --- | --- | --- |
| 读取内存总量/可用量 | `GlobalMemoryStatusEx` | 普通 | 只读 |
| 枚举进程与工作集 | `CreateToolhelp32Snapshot`、`K32GetProcessMemoryInfo` | 普通 | 只读 |
| 修剪进程工作集 | `K32EmptyWorkingSet` | 该进程的 `QUERY_INFORMATION\|SET_QUOTA` | 页面被移出工作集，数据不丢失 |
| 刷新 Modified / 清理 Standby | `NtSetSystemInformation(80,3/4)` | 管理员 + `SeProfileSingleProcessPrivilege` | 仅调整页列表状态 |
| 开启特权 | `AdjustTokenPrivileges` | 普通 | 只作用于自身进程令牌 |
| 开机自启 | 写 `HKCU\...\Run\MemoryKit` | 普通 | 单值，可随时删除 |

**不做**：不写驱动、不注入进程、不修改系统策略（页面文件、内存压缩、Superfetch）、不联网、不上报。

## 不会被触碰的进程

`System`、`Idle`、`Registry`、`Memory Compression`、`Secure System`、`smss.exe`、`csrss.exe`、`wininit.exe`、`winlogon.exe`、`services.exe`、`lsass.exe`、`lsaiso.exe`、`fontdrvhost.exe`、`wudfhost.exe`、`dwm.exe`、`SecurityHealthService.exe`、`MsMpEng.exe`、`NisSrv.exe`。

这份清单在代码中是硬约束（`crates/memorykit-core/src/safe_list.rs`），只能增不能减；删除条目需要独立的安全评审。批量的 `optimize` 与 `optimize --pid <PID>` 共用同一份清单，后者即使被显式指定也会被拒绝（退出码 1）。

## 杀软误报

内存类工具因调用 `EmptyWorkingSet` / `NtSetSystemInformation` 且通常未签名，容易被启发式规则命中。这是行业普遍现象，不代表程序有恶意行为。

自我保护手段：

1. 从官方 Release 下载，核对 `SHA256SUMS.txt`。
2. 使用 `signtool` 验签（1.0 后若启用签名）。
3. 自行从源码构建：`cargo build --release --workspace --locked`。
4. 将程序目录加入白名单，而不是关闭实时防护。

是否启用代码签名见 [`docs/PRD.md`](docs/PRD.md) §12.1 的决策矩阵（Q-01）；当前方案为「不签名 + SHA-256 校验」。

## 报告安全问题

请勿公开提交 Issue。请通过仓库的 Security Advisory（私有漏洞报告）提交，包含：受影响版本、复现步骤、预期与实际、是否可提权利用。48 小时内响应，修复后会在 CHANGELOG 中致谢（如你愿意署名）。

## 权限建议

- 日常使用：普通用户权限即可，满足大多数场景。
- 需要清理待机缓存或处理服务进程时：临时以管理员身份运行一次，用完退出；不建议长期以管理员身份驻留。
