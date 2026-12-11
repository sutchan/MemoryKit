//! 值对象：内存快照、优化参数、优化结果。

use serde::Serialize;
use std::time::{Duration, SystemTime};

use crate::rules::ExclusionRules;

/// 一次物理内存快照（字节）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct MemorySnapshot {
    /// 物理内存总量。
    pub total_bytes: u64,
    /// 当前可用物理内存（`ullAvailPhys`）。
    pub available_bytes: u64,
    /// 系统缓存（`SystemCache`），近似“可回收”的池子。
    pub cached_bytes: u64,
    /// 已提交量（commit charge）。
    pub commit_total_bytes: u64,
    /// 提交上限。
    pub commit_limit_bytes: u64,
}

impl MemorySnapshot {
    /// 已用物理内存 = 总量 - 可用量。
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.available_bytes)
    }

    /// 已用百分比（0.0 - 100.0）。
    pub fn used_percent(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        self.used_bytes() as f32 * 100.0 / self.total_bytes as f32
    }

    /// 已用百分比的整数形式，用于阈值比较与托盘提示。
    pub fn used_percent_rounded(&self) -> u8 {
        self.used_percent().round().clamp(0.0, 100.0) as u8
    }

    /// 相对更早的快照释放了多少字节（负数表示反而增长）。
    pub fn freed_since(&self, earlier: &MemorySnapshot) -> i64 {
        earlier.used_bytes() as i64 - self.used_bytes() as i64
    }
}

/// 进程维度的统计。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ProcessStats {
    /// 枚举到的进程数。
    pub scanned: u32,
    /// 成功清理工作集的进程数。
    pub optimized: u32,
    /// 操作失败（拒绝访问等）的进程数。
    pub failed: u32,
    /// 命中排除规则的进程数。
    pub excluded: u32,
    /// 工作集小于阈值而跳过的进程数。
    pub skipped_small: u32,
    /// 因安全护栏被主动跳过的关键进程数。
    pub skipped_protected: u32,
    /// 各进程工作集缩减量之和。
    pub released_bytes: u64,
}

/// 单次优化的输入参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptimizeOptions {
    /// 排除规则。
    pub exclusions: ExclusionRules,
    /// 是否包含服务与后台系统进程（需要管理员权限）。
    pub include_services: bool,
    /// 低于该工作集大小的进程直接跳过。
    pub min_working_set_bytes: u64,
    /// 是否顺带刷新 Modified Page List 并清理 Standby List（对应旧版 `/F`）。
    pub flush_lists: bool,
    /// 仅优化指定 PID。
    pub target_pid: Option<u32>,
}

impl Default for OptimizeOptions {
    fn default() -> Self {
        Self {
            exclusions: ExclusionRules::default(),
            include_services: true,
            min_working_set_bytes: 1024 * 1024,
            flush_lists: false,
            target_pid: None,
        }
    }
}

/// 单个进程的失败记录。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OptimizeFailure {
    /// 进程 ID。
    pub pid: u32,
    /// 进程名。
    pub name: String,
    /// 失败原因。
    pub reason: String,
}

/// 一次优化的完整结果，可序列化为 JSON 供 CLI 与日志使用。
#[derive(Debug, Clone, Serialize)]
pub struct OptimizeReport {
    /// 开始时间。
    pub started_at: SystemTime,
    /// 耗时。
    pub duration: Duration,
    /// 是否以管理员权限执行。
    pub elevated: bool,
    /// 进程统计。
    pub processes: ProcessStats,
    /// 优化前快照。
    pub before: MemorySnapshot,
    /// 优化后快照。
    pub after: MemorySnapshot,
    /// Modified Page List 是否刷新成功。
    pub flushed_modified: bool,
    /// Standby List 是否清理成功。
    pub purged_standby: bool,
    /// 失败明细（最多保留 32 条，避免报告膨胀）。
    pub failures: Vec<OptimizeFailure>,
}

impl OptimizeReport {
    /// 系统层面观测到的回收量（字节，可能为负）。
    pub fn system_freed_bytes(&self) -> i64 {
        self.after.freed_since(&self.before)
    }

    /// 面向用户的“已回收”文案数字：优先取系统层面观测值，为负时退回进程统计。
    pub fn recovered_bytes(&self) -> u64 {
        let observed = self.system_freed_bytes();
        if observed > 0 {
            observed as u64
        } else {
            self.processes.released_bytes
        }
    }
}
