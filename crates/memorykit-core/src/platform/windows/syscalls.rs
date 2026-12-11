//! 直接调用 ntdll 的系统内存列表操作。
//!
//! `windows-sys` 未导出 `NtSetSystemInformation`，因此这里手写 ABI 声明。
//! 调用约定与结构在 Windows 7 – Windows 11 上保持稳定。

use std::ffi::c_void;

use crate::error::{Error, Result};

/// `SYSTEM_INFORMATION_CLASS::SystemMemoryListInformation`
const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;

/// `SYSTEM_MEMORY_LIST_COMMAND` 的取值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum MemoryListCommand {
    /// 清空所有工作集。
    EmptyWorkingSets = 2,
    /// 把 Modified Page List 上的脏页写回并转为 Standby。
    FlushModifiedList = 3,
    /// 清空 Standby List（含缓存页，代价是后续读盘变慢）。
    PurgeStandbyList = 4,
    /// 只清空低优先级 Standby List。
    PurgeLowPriorityStandbyList = 5,
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetSystemInformation(
        system_information_class: u32,
        system_information: *mut c_void,
        system_information_length: u32,
    ) -> i32;
}

/// 执行一条内存列表命令。
///
/// 成功返回 `Ok(())`；失败时把 NTSTATUS 原样放进错误里，
/// `0xC0000061`（STATUS_PRIVILEGE_NOT_HELD）会由上层翻译成“需要管理员权限”。
pub fn set_memory_list(command: MemoryListCommand) -> Result<()> {
    let mut value: u32 = command as u32;
    let status = unsafe {
        NtSetSystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            &mut value as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        )
    };
    if status >= 0 {
        Ok(())
    } else {
        Err(Error::win32("NtSetSystemInformation", status as u32))
    }
}

/// 刷新 Modified Page List（对应旧版 `/F` 的前半段）。
pub fn flush_modified_list() -> Result<()> {
    set_memory_list(MemoryListCommand::FlushModifiedList)
}

/// 清理 Standby List（对应旧版 `/F` 的后半段）。
pub fn purge_standby_list() -> Result<()> {
    set_memory_list(MemoryListCommand::PurgeStandbyList)
}
