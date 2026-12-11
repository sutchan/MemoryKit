//! 平台抽象层。
//!
//! 上层（引擎、CLI、GUI）只依赖 [`Platform`]，因此：
//! - Linux / macOS CI 可以用 [`mock::MockPlatform`] 跑全部逻辑测试；
//! - 将来移植到 Linux（`/proc`、`cgroup`）无需改动引擎。

pub mod mock;

#[cfg(windows)]
pub mod windows;

use std::sync::Arc;

use crate::error::Result;
use crate::types::{MemorySnapshot, OptimizeOptions, ProcessStats};

/// 内存操作平台接口。
pub trait Platform: Send + Sync {
    /// 平台名称（写入日志与 `status` 输出）。
    fn name(&self) -> &'static str;

    /// 当前物理内存快照。
    fn snapshot(&self) -> Result<MemorySnapshot>;

    /// 当前进程是否具有管理员权限。
    fn is_elevated(&self) -> bool;

    /// 批量回收进程工作集。
    fn optimize_processes(&self, options: &OptimizeOptions) -> Result<ProcessStats>;

    /// 回收单个进程的工作集。
    fn empty_working_set(&self, pid: u32) -> Result<()>;

    /// 刷新 Modified Page List。
    fn flush_modified_list(&self) -> Result<()>;

    /// 清理 Standby List（含低优先级）。
    fn purge_standby_list(&self) -> Result<()>;

    /// 当前平台是否真的能执行优化（mock 为 `false`，仅用于测试）。
    fn is_simulated(&self) -> bool {
        false
    }
}

/// 当前平台的默认实现。
///
/// 设置环境变量 `MEMORYKIT_SIMULATE`（非空值）时强制使用模拟平台（不触碰真实系统内存），
/// 供端到端测试与人工排查使用；此时 `status` 的 `simulated` 字段为 `true`。
pub fn default_platform() -> Arc<dyn Platform> {
    if std::env::var_os("MEMORYKIT_SIMULATE").is_some_and(|value| !value.is_empty()) {
        return Arc::new(mock::MockPlatform::new());
    }
    native_platform()
}

/// 当前平台的原生实现。
#[cfg(windows)]
fn native_platform() -> Arc<dyn Platform> {
    Arc::new(windows::WindowsPlatform::new())
}

/// 非 Windows 平台返回可运行的模拟实现，保证 `status` 等命令不崩溃。
#[cfg(not(windows))]
fn native_platform() -> Arc<dyn Platform> {
    Arc::new(mock::MockPlatform::new())
}
