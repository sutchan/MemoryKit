# CLI 规范

二进制名：`memorykit`（Windows: `memorykit.exe`）。

## 1. 全局选项

| 选项 | 说明 |
| --- | --- |
| `--lang <LANG>` | `auto` / `en-US` / `zh-CN` / `zh-TW`，覆盖配置文件 |
| `--config <PATH>` | 指定配置文件；默认 `%APPDATA%\MemoryKit\config.json` |
| `--verbose` | 输出 Debug 级日志（写入日志文件，不影响标准输出） |
| `-h, --help` | 帮助 |
| `-V, --version` | 版本 |

### 1.1 环境变量

| 变量 | 作用 |
| --- | --- |
| `MEMORYKIT_CONFIG` | 配置文件绝对路径；优先级高于 `--config` 与 `%APPDATA%\MemoryKit\config.json` |
| `MEMORYKIT_SIMULATE` | 置为非空值时强制使用模拟平台，不触碰真实系统内存；`status --json` 的 `simulated` 字段为 `true` |

`MEMORYKIT_SIMULATE` 仅供自动化测试与人工排查使用，正式使用不应设置。

## 2. 子命令

### 2.1 `status`

查看当前内存状态。

```bash
memorykit status
memorykit status --json
```

文本输出示例：

```
MemoryKit 内存管家 v0.1.0
总量: 32.0 GB
已用: 18.4 GB
可用: 13.6 GB
使用率: 58% [###########.........]
标准用户模式
```

JSON 输出（字段固定，供脚本消费）：

```json
{
  "version": "0.1.0",
  "total_bytes": 34359738368,
  "used_bytes": 19756849562,
  "available_bytes": 14602888806,
  "used_percent": 58,
  "cached_bytes": 4294967296,
  "elevated": false,
  "simulated": false
}
```

### 2.2 `optimize`

执行一次优化。

| 选项 | 说明 |
| --- | --- |
| `-f, --flush` | 同时刷新 Modified Page List 并清理 Standby List（需管理员） |
| `--exclude <LIST>` | 追加排除进程；可重复；支持 `\|` 分隔与 `*` `?` 通配 |
| `--include-services` | 包含服务与后台进程（需管理员） |
| `--pid <PID>` | 只优化指定进程；命中关键进程保护清单时直接拒绝（退出码 1，stderr 指明进程名） |
| `--json` | 输出完整报告 JSON |
| `--quiet` | 只输出一行 `key=value` 摘要，适合计划任务（键名固定英文，不随语言变化） |

```bash
memorykit optimize
memorykit optimize --flush
memorykit optimize --exclude "chrome.exe|msedge.exe" --include-services
memorykit optimize --pid 4321
memorykit optimize --quiet
```

JSON 报告字段：

```json
{
  "started_at": 1765000000,
  "duration_ms": 412,
  "elevated": true,
  "scanned": 268,
  "optimized": 201,
  "failed": 0,
  "excluded": 12,
  "skipped_small": 48,
  "skipped_protected": 7,
  "released_bytes": 812345344,
  "system_freed_bytes": 764411904,
  "recovered_bytes": 764411904,
  "used_percent_before": 74,
  "used_percent_after": 71,
  "flushed_modified": true,
  "purged_standby": true,
  "failures": []
}
```

`failures` 最多 32 条，元素为 `{pid, name, reason}`。以下情形也会产生一条 `pid=0` 或单进程条目：刷新 Modified / Standby 失败（`name` 为 `modified page list` 或 `standby list`）、优化后快照读取失败（`name` 为 `memory snapshot`，此时 `recovered_bytes` 与前后使用率均不可信，报告不再伪装成"回收 0 字节"）。

`--quiet` 的输出形如：

```
recovered_bytes=764411904 optimized=201 excluded=12 failed=0
```

四个键名是脚本契约的一部分，与界面语言无关。

`--quiet` 的契约是**只输出一行**：不追加提示行、警告行或任何其他内容。

### 2.3 `config`

| 操作 | 说明 |
| --- | --- |
| `config path` | 打印配置文件绝对路径 |
| `config show [--json]` | 打印当前配置 |
| `config set <KEY> <VALUE>` | 修改并保存（未知键或越界取值直接报错，退出码 2） |

可用键（与 `docs/PRD.md` 第 8 节一致）：

```
language  start-with-windows  hide-on-start  minimize-to-tray  always-on-top
tray-icon-pack  auto-optimize  threshold-percent  interval-secs  exclusions
include-services  flush-lists  min-working-set-kb
```

```bash
memorykit config path
memorykit config show
memorykit config set threshold-percent 30
memorykit config set interval-secs 60
memorykit config set exclusions "explorer.exe|dwm.exe"
```

布尔值接受 `true/false/1/0/yes/no/on/off`。

## 3. 旧版参数兼容

检测到以 `/` 开头的参数时自动翻译，不进入 clap 解析：

| 旧参数 | 等价新命令 |
| --- | --- |
| `/O` | `optimize` |
| `/F` | `optimize --flush` |
| `/E a.exe b.exe` | `optimize --exclude "a.exe\|b.exe"` |
| `/?` | `--help` |
| `/O /F /E a.exe` | `optimize --flush --exclude "a.exe"` |

无法识别的 `/X` 会报错并以退出码 2 结束，同时提示新语法。

## 4. 退出码

| 码 | 含义 | 脚本处理建议 |
| --- | --- | --- |
| 0 | 成功 | — |
| 1 | 运行失败（枚举失败、磁盘错误等） | 读 stderr 文本 |
| 2 | 参数错误 | 修正调用 |
| 3 | 需要管理员权限 | 以 UAC 提权重试，或去掉 `--flush` / `--include-services` |

触发退出码 2 的情形：clap 解析失败（未知选项、类型不匹配）、`config set` 的未知键或越界取值、
无法识别的旧版 `/X` 参数。

触发退出码 1 的已知情形：进程枚举失败、配置/日志写入失败、`optimize --pid` 命中关键进程保护清单（stderr 会写明 `受保护进程（lsass.exe），已跳过`）。

## 5. 脚本示例

### 5.1 Windows 计划任务（每 30 分钟静默优化）

```powershell
# taskschd.msc → 创建任务 → 触发器：每 30 分钟
# 操作：启动程序
#   程序：C:\Tools\MemoryKit\memorykit.exe
#   参数：optimize --quiet --exclude "explorer.exe|chrome.exe"
```

### 5.2 提权后同时刷新列表

```powershell
Start-Process memorykit.exe -ArgumentList "optimize --flush --json" -Verb RunAs -Wait
```

### 5.3 用 JSON 报告做告警

```powershell
$r = memorykit optimize --json | ConvertFrom-Json
if ($r.recovered_bytes -lt 100MB) { Write-EventLog -LogName Application -Source MemoryKit -EventId 100 -Message "回收量偏低" }
```

## 6. 稳定性承诺

- 1.0 起，`status --json` 与 `optimize --json` 的字段**只增不减**；新增字段不影响旧脚本。
- `--quiet` 的四个键名（`recovered_bytes` / `optimized` / `excluded` / `failed`）同样只增不减。
- 字段语义变更必须 bump MAJOR。
- 文本输出格式不承诺稳定，脚本请使用 `--json`。
