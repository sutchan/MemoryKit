//! 读取物理内存快照。

use std::mem::{size_of, zeroed};

use windows_sys::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use crate::error::{last_error, Result};
use crate::types::MemorySnapshot;

/// 读取当前物理内存与提交信息。
///
/// `GetPerformanceInfo` 在部分精简版系统上可能不可用；失败时缓存与提交字段退化为 0，
/// 不影响总量/可用量这类核心指标。
pub fn snapshot() -> Result<MemorySnapshot> {
    let mut status: MEMORYSTATUSEX = unsafe { zeroed() };
    status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return Err(last_error("GlobalMemoryStatusEx"));
    }

    let mut perf: PERFORMANCE_INFORMATION = unsafe { zeroed() };
    let perf_ok = unsafe {
        GetPerformanceInfo(
            &mut perf,
            size_of::<PERFORMANCE_INFORMATION>() as u32,
        )
    };
    let page = perf.PageSize as u64;
    let (cached, commit_total, commit_limit) = if perf_ok != 0 && page > 0 {
        (
            perf.SystemCache as u64 * page,
            perf.CommitTotal as u64 * page,
            perf.CommitLimit as u64 * page,
        )
    } else {
        (0, 0, 0)
    };

    Ok(MemorySnapshot {
        total_bytes: status.ullTotalPhys,
        available_bytes: status.ullAvailPhys,
        cached_bytes: cached,
        commit_total_bytes: commit_total,
        commit_limit_bytes: commit_limit,
    })
}
