//! 内存中的模拟平台，用于单元测试与非 Windows 构建。

use std::sync::Mutex;

use crate::error::{Error, Result};
use crate::rules::ExclusionRules;
use crate::types::{MemorySnapshot, OptimizeOptions, ProcessStats};

use super::Platform;

struct MockState {
    total_bytes: u64,
    available_bytes: u64,
    freed_per_run: u64,
    elevated: bool,
    fail_optimize: Option<&'static str>,
    fail_flush: bool,
    excluded_hits: u32,
    snapshot_calls: u32,
    fail_snapshot_at: Option<u32>,
}

/// 可编程的假平台。
pub struct MockPlatform {
    state: Mutex<MockState>,
}

impl Default for MockPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl MockPlatform {
    /// 16 GiB 机器，已用 12 GiB。
    pub fn new() -> Self {
        Self {
            state: Mutex::new(MockState {
                total_bytes: 16 * 1024 * 1024 * 1024,
                available_bytes: 4 * 1024 * 1024 * 1024,
                freed_per_run: 512 * 1024 * 1024,
                elevated: false,
                fail_optimize: None,
                fail_flush: false,
                excluded_hits: 0,
                snapshot_calls: 0,
                fail_snapshot_at: None,
            }),
        }
    }

    /// 设置是否管理员。
    pub fn with_elevated(self, elevated: bool) -> Self {
        self.state.lock().unwrap().elevated = elevated;
        self
    }

    /// 设置每次优化释放的字节数。
    pub fn with_freed(self, bytes: u64) -> Self {
        self.state.lock().unwrap().freed_per_run = bytes;
        self
    }

    /// 设置当前已用百分比（0-100）。
    pub fn with_usage(self, percent: u8) -> Self {
        let mut state = self.state.lock().unwrap();
        let used = state.total_bytes / 100 * percent as u64;
        state.available_bytes = state.total_bytes.saturating_sub(used);
        drop(state);
        self
    }

    /// 让下一次 `optimize_processes` 失败。
    pub fn failing(self, op: &'static str) -> Self {
        self.state.lock().unwrap().fail_optimize = Some(op);
        self
    }

    /// 让第 `nth` 次快照读取失败（从 1 开始计数），用于验证“二次快照失败”的降级路径。
    pub fn failing_snapshot_at(self, nth: u32) -> Self {
        self.state.lock().unwrap().fail_snapshot_at = Some(nth);
        self
    }

    /// 让刷新列表失败（模拟未提权）。
    pub fn failing_flush(self) -> Self {
        self.state.lock().unwrap().fail_flush = true;
        self
    }

    /// 统计被排除命中的次数。
    pub fn excluded_hits(&self) -> u32 {
        self.state.lock().unwrap().excluded_hits
    }
}

impl Platform for MockPlatform {
    fn name(&self) -> &'static str {
        "mock"
    }

    fn snapshot(&self) -> Result<MemorySnapshot> {
        let mut state = self.state.lock().unwrap();
        state.snapshot_calls += 1;
        if Some(state.snapshot_calls) == state.fail_snapshot_at {
            return Err(Error::win32("GlobalMemoryStatusEx", 1));
        }
        Ok(MemorySnapshot {
            total_bytes: state.total_bytes,
            available_bytes: state.available_bytes,
            cached_bytes: state.available_bytes / 2,
            commit_total_bytes: state.total_bytes - state.available_bytes / 2,
            commit_limit_bytes: state.total_bytes * 2,
        })
    }

    fn is_elevated(&self) -> bool {
        self.state.lock().unwrap().elevated
    }

    fn optimize_processes(&self, options: &OptimizeOptions) -> Result<ProcessStats> {
        let mut state = self.state.lock().unwrap();
        if let Some(op) = state.fail_optimize {
            return Err(Error::win32(op, 5));
        }
        let scanned = 120u32;
        let excluded = if options.exclusions.is_empty() {
            0
        } else {
            // 用固定的假进程名做一次匹配，保证引擎拿到的统计可预期。
            let hits = [
                "explorer.exe",
                "svchost.exe",
                "chrome.exe",
                "code.exe",
                "system",
            ]
            .iter()
            .filter(|name| options.exclusions.is_match(name))
            .count() as u32;
            state.excluded_hits += hits;
            hits
        };
        let optimized = scanned.saturating_sub(excluded);
        state.available_bytes =
            (state.available_bytes + state.freed_per_run).min(state.total_bytes);
        Ok(ProcessStats {
            scanned,
            optimized,
            failed: 0,
            excluded,
            skipped_small: 0,
            skipped_protected: 0,
            released_bytes: state.freed_per_run,
        })
    }

    fn empty_working_set(&self, pid: u32) -> Result<()> {
        // 与 Windows 实现保持一致：先按 PID 查名字，命中保护清单直接拒绝。
        if let Some(name) = mock_process_name(pid) {
            if crate::safe_list::is_protected(name) {
                return Err(Error::Protected(name.to_string()));
            }
        }
        Ok(())
    }

    fn flush_modified_list(&self) -> Result<()> {
        if self.state.lock().unwrap().fail_flush {
            return Err(Error::PrivilegeDenied("刷新已修改页列表需要管理员权限"));
        }
        Ok(())
    }

    fn purge_standby_list(&self) -> Result<()> {
        if self.state.lock().unwrap().fail_flush {
            return Err(Error::PrivilegeDenied("清理待机列表需要管理员权限"));
        }
        Ok(())
    }

    fn is_simulated(&self) -> bool {
        true
    }
}

/// 供测试直接构造规则的工具函数。
pub fn rules(raw: &str) -> ExclusionRules {
    ExclusionRules::parse(raw)
}

/// 模拟平台的“PID → 进程名”映射：用于验证单进程路径的保护清单校验。
///
/// 0/4 = System（保护）、8 = lsass.exe（保护）、12 = svchost.exe（后台）、其余视为普通进程。
fn mock_process_name(pid: u32) -> Option<&'static str> {
    match pid {
        0 | 4 => Some("System"),
        8 => Some("lsass.exe"),
        12 => Some("svchost.exe"),
        _ => None,
    }
}
