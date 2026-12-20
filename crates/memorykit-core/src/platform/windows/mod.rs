//! Windows 平台实现。
//!
//! 一次“优化”对应三类系统调用：
//! 1. `K32EmptyWorkingSet` —— 逐进程修剪工作集（用户态，无需管理员）；
//! 2. `NtSetSystemInformation(SystemMemoryListInformation)` —— 刷新
//!    Modified Page List / 清理 Standby List（需管理员 + `SeProfileSingleProcessPrivilege`）；
//! 3. `GlobalMemoryStatusEx` / `GetPerformanceInfo` —— 读取前后快照。

pub mod memory_info;
pub mod privileges;
pub mod processes;
pub mod syscalls;

/// 保护清单已上移到跨平台模块（`crate::safe_list`），此处保留旧路径以兼容引用。
pub use crate::safe_list;

use crate::error::Result;
use crate::types::{MemorySnapshot, OptimizeOptions, ProcessStats};

use super::Platform;

/// 真实 Windows 平台。
pub struct WindowsPlatform {
    elevated: bool,
}

impl WindowsPlatform {
    /// 创建平台实例：探测权限并尽力开启所需特权。
    ///
    /// 特权开启失败不影响主流程——非管理员用户依然可以修剪自己权限内的进程。
    pub fn new() -> Self {
        let elevated = privileges::is_elevated();
        privileges::enable(privileges::SE_PROFILE_SINGLE_PROCESS);
        privileges::enable(privileges::SE_INCREASE_QUOTA);
        if elevated {
            // 服务与 SYSTEM 进程需要调试特权才能 OpenProcess
            privileges::enable(privileges::SE_DEBUG);
        }
        Self { elevated }
    }

    /// 是否管理员。
    pub fn elevated(&self) -> bool {
        self.elevated
    }
}

impl Default for WindowsPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl Platform for WindowsPlatform {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn snapshot(&self) -> Result<MemorySnapshot> {
        memory_info::snapshot()
    }

    fn is_elevated(&self) -> bool {
        self.elevated
    }

    fn optimize_processes(&self, options: &OptimizeOptions) -> Result<ProcessStats> {
        processes::optimize(options)
    }

    fn empty_working_set(&self, pid: u32) -> Result<()> {
        processes::empty_working_set(pid)
    }

    fn flush_modified_list(&self) -> Result<()> {
        syscalls::flush_modified_list()
    }

    fn purge_standby_list(&self) -> Result<()> {
        syscalls::purge_standby_list()
    }
}
