//! 进程枚举与工作集修剪。

use std::mem::{size_of, zeroed};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};

use crate::error::{last_error, Error, Result};
use crate::types::{OptimizeOptions, ProcessStats};

use super::safe_list;

/// 一个进程的最小信息。
#[derive(Debug, Clone)]
pub struct ProcessEntry {
    /// 进程 ID。
    pub pid: u32,
    /// 可执行文件名。
    pub name: String,
    /// 当前工作集字节数；无权限读取时为 `None`。
    pub working_set: Option<u64>,
}

/// 枚举当前所有进程。
pub fn enumerate() -> Result<Vec<ProcessEntry>> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return Err(last_error("CreateToolhelp32Snapshot"));
        }

        let mut raw: PROCESSENTRY32W = zeroed();
        raw.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        let mut entries = Vec::with_capacity(256);
        let mut has_entry = Process32FirstW(snapshot, &mut raw) != 0;
        while has_entry {
            let pid = raw.th32ProcessID;
            let name = wide_to_string(&raw.szExeFile);
            entries.push(ProcessEntry {
                pid,
                name,
                working_set: working_set(pid),
            });
            has_entry = Process32NextW(snapshot, &mut raw) != 0;
        }

        let _ = CloseHandle(snapshot);
        Ok(entries)
    }
}

/// 批量修剪工作集。
pub fn optimize(options: &OptimizeOptions) -> Result<ProcessStats> {
    let entries = enumerate()?;
    let self_pid = std::process::id();
    let mut stats = ProcessStats {
        scanned: entries.len() as u32,
        ..ProcessStats::default()
    };

    for entry in entries {
        // PID 0 = Idle，PID 4 = System
        if entry.pid == 0 || entry.pid == 4 || entry.pid == self_pid {
            continue;
        }
        if safe_list::is_protected(&entry.name) {
            stats.skipped_protected += 1;
            continue;
        }
        if options.exclusions.is_match(&entry.name) {
            stats.excluded += 1;
            continue;
        }
        // 非管理员模式下不碰服务与后台进程，避免大量“拒绝访问”噪音
        if !options.include_services && safe_list::is_system(&entry.name) {
            stats.skipped_protected += 1;
            continue;
        }
        if let Some(bytes) = entry.working_set {
            if bytes < options.min_working_set_bytes {
                stats.skipped_small += 1;
                continue;
            }
        }
        match trim_working_set(entry.pid) {
            Ok(released) => {
                stats.optimized += 1;
                stats.released_bytes = stats.released_bytes.saturating_add(released);
            }
            Err(_) => stats.failed += 1,
        }
    }

    Ok(stats)
}

/// 修剪单个进程的工作集（对应 `/E pid` 与“仅优化该进程”）。
pub fn empty_working_set(pid: u32) -> Result<()> {
    let handle = open_for_trim(pid)?;
    let ok = unsafe { K32EmptyWorkingSet(handle) };
    let code = if ok == 0 {
        Some(unsafe { windows_sys::Win32::Foundation::GetLastError() })
    } else {
        None
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    match code {
        None => Ok(()),
        Some(code) => Err(Error::win32("K32EmptyWorkingSet", code)),
    }
}

fn trim_working_set(pid: u32) -> Result<u64> {
    let before = working_set(pid).unwrap_or(0);
    let handle = open_for_trim(pid)?;
    let ok = unsafe { K32EmptyWorkingSet(handle) };
    let code = if ok == 0 {
        Some(unsafe { windows_sys::Win32::Foundation::GetLastError() })
    } else {
        None
    };
    let after = if ok != 0 {
        counters(handle).map(|c| c.WorkingSetSize as u64).unwrap_or(before)
    } else {
        before
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    if let Some(code) = code {
        return Err(Error::win32("K32EmptyWorkingSet", code));
    }
    Ok(before.saturating_sub(after))
}

fn open_for_trim(pid: u32) -> Result<HANDLE> {
    // EmptyWorkingSet 需要 QUERY_INFORMATION + SET_QUOTA
    let handle = unsafe {
        OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA,
            0,
            pid,
        )
    };
    if handle.is_null() {
        return Err(last_error("OpenProcess"));
    }
    Ok(handle)
}

/// 读取某进程的工作集，失败返回 `None`。
fn working_set(pid: u32) -> Option<u64> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let value = counters(handle).map(|c| c.WorkingSetSize as u64);
    unsafe {
        let _ = CloseHandle(handle);
    }
    value
}

fn counters(handle: HANDLE) -> Option<PROCESS_MEMORY_COUNTERS> {
    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { zeroed() };
    counters.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            handle,
            &mut counters,
            size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
    };
    if ok == 0 {
        None
    } else {
        Some(counters)
    }
}

fn wide_to_string(buffer: &[u16]) -> String {
    let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_utf16_names() {
        let mut buffer = [0u16; 260];
        for (index, code) in "chrome.exe".encode_utf16().enumerate() {
            buffer[index] = code;
        }
        assert_eq!(wide_to_string(&buffer), "chrome.exe");
    }

    #[test]
    fn empty_buffer_is_empty_string() {
        let buffer = [0u16; 8];
        assert_eq!(wide_to_string(&buffer), "");
    }
}
