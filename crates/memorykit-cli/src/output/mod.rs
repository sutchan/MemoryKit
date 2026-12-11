//! 终端输出：人类可读文本与 JSON 两种形态。

use serde::Serialize;
use std::time::UNIX_EPOCH;

use memorykit_core::i18n::{format_bytes, t, Key, Lang};
use memorykit_core::types::{MemorySnapshot, OptimizeReport};

/// `status` 的 JSON 视图。
#[derive(Debug, Serialize)]
pub struct StatusView {
    /// 程序版本。
    pub version: &'static str,
    /// 物理内存总量。
    pub total_bytes: u64,
    /// 已用。
    pub used_bytes: u64,
    /// 可用。
    pub available_bytes: u64,
    /// 使用率（0-100，整数）。
    pub used_percent: u8,
    /// 系统缓存。
    pub cached_bytes: u64,
    /// 是否管理员。
    pub elevated: bool,
    /// 是否为模拟平台。
    pub simulated: bool,
}

impl StatusView {
    /// 由快照构造。
    pub fn new(snapshot: &MemorySnapshot, elevated: bool, simulated: bool) -> Self {
        Self {
            version: memorykit_core::VERSION,
            total_bytes: snapshot.total_bytes,
            used_bytes: snapshot.used_bytes(),
            available_bytes: snapshot.available_bytes,
            used_percent: snapshot.used_percent_rounded(),
            cached_bytes: snapshot.cached_bytes,
            elevated,
            simulated,
        }
    }
}

/// 优化报告的 JSON 视图（时间被扁平化为 Unix 秒与毫秒）。
#[derive(Debug, Serialize)]
pub struct ReportView {
    /// 开始时间（Unix 秒）。
    pub started_at: u64,
    /// 耗时（毫秒）。
    pub duration_ms: u128,
    /// 是否管理员。
    pub elevated: bool,
    /// 枚举进程数。
    pub scanned: u32,
    /// 成功优化的进程数。
    pub optimized: u32,
    /// 失败进程数。
    pub failed: u32,
    /// 命中排除规则的进程数。
    pub excluded: u32,
    /// 工作集过小被跳过的进程数。
    pub skipped_small: u32,
    /// 受保护/后台被跳过的进程数。
    pub skipped_protected: u32,
    /// 进程工作集缩减量之和。
    pub released_bytes: u64,
    /// 系统层面观测到的回收量（可为负）。
    pub system_freed_bytes: i64,
    /// 展示给用户的回收量。
    pub recovered_bytes: u64,
    /// 优化前使用率。
    pub used_percent_before: u8,
    /// 优化后使用率。
    pub used_percent_after: u8,
    /// Modified 列表是否刷新成功。
    pub flushed_modified: bool,
    /// Standby 列表是否清理成功。
    pub purged_standby: bool,
    /// 失败明细。
    pub failures: Vec<FailureView>,
}

/// 失败明细视图。
#[derive(Debug, Serialize)]
pub struct FailureView {
    /// 进程 ID。
    pub pid: u32,
    /// 进程名。
    pub name: String,
    /// 原因。
    pub reason: String,
}

impl From<&OptimizeReport> for ReportView {
    fn from(report: &OptimizeReport) -> Self {
        Self {
            started_at: report
                .started_at
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            duration_ms: report.duration.as_millis(),
            elevated: report.elevated,
            scanned: report.processes.scanned,
            optimized: report.processes.optimized,
            failed: report.processes.failed,
            excluded: report.processes.excluded,
            skipped_small: report.processes.skipped_small,
            skipped_protected: report.processes.skipped_protected,
            released_bytes: report.processes.released_bytes,
            system_freed_bytes: report.system_freed_bytes(),
            recovered_bytes: report.recovered_bytes(),
            used_percent_before: report.before.used_percent_rounded(),
            used_percent_after: report.after.used_percent_rounded(),
            flushed_modified: report.flushed_modified,
            purged_standby: report.purged_standby,
            failures: report
                .failures
                .iter()
                .map(|failure| FailureView {
                    pid: failure.pid,
                    name: failure.name.clone(),
                    reason: failure.reason.clone(),
                })
                .collect(),
        }
    }
}

/// 打印状态。
pub fn print_status(lang: Lang, view: &StatusView) {
    let bar = usage_bar(view.used_percent);
    println!("{} v{}", t(lang, Key::AppTitle), view.version);
    println!("{}: {}", t(lang, Key::LabelTotal), format_bytes(view.total_bytes));
    println!("{}: {}", t(lang, Key::LabelUsed), format_bytes(view.used_bytes));
    println!("{}: {}", t(lang, Key::LabelFree), format_bytes(view.available_bytes));
    println!(
        "{}: {}% {}",
        t(lang, Key::LabelUsage),
        view.used_percent,
        bar
    );
    if view.cached_bytes > 0 {
        println!("Cache: {}", format_bytes(view.cached_bytes));
    }
    let mode = if view.elevated {
        t(lang, Key::ModeAdmin)
    } else {
        t(lang, Key::ModeStandard)
    };
    println!("{mode}");
    if view.simulated {
        println!("(simulated backend — 非 Windows 平台仅用于测试)");
    }
}

/// 打印优化报告。
pub fn print_report(lang: Lang, view: &ReportView, quiet: bool) {
    if quiet {
        println!(
            "{}={} optimized={} excluded={} failed={}",
            t(lang, Key::LabelRecovered),
            format_bytes(view.recovered_bytes),
            view.optimized,
            view.excluded,
            view.failed
        );
        return;
    }

    println!(
        "{}: {}",
        t(lang, Key::LabelRecovered),
        format_bytes(view.recovered_bytes)
    );
    println!(
        "{}: {} ms",
        t(lang, Key::ReportDuration),
        view.duration_ms
    );
    println!(
        "{}: {}  {}: {}  {}: {}  {}: {}",
        t(lang, Key::ReportScanned),
        view.scanned,
        t(lang, Key::BtnOptimize),
        view.optimized,
        t(lang, Key::ReportExcluded),
        view.excluded,
        t(lang, Key::ReportFailed),
        view.failed
    );
    println!(
        "{}: {}% → {}%",
        t(lang, Key::LabelUsage),
        view.used_percent_before,
        view.used_percent_after
    );
    if view.flushed_modified || view.purged_standby {
        println!(
            "flush_modified={} purge_standby={}",
            view.flushed_modified, view.purged_standby
        );
    }
    if !view.failures.is_empty() {
        println!("---");
        for failure in view.failures.iter().take(5) {
            println!("[{}] {} — {}", failure.pid, failure.name, failure.reason);
        }
    }
}

fn usage_bar(percent: u8) -> String {
    let filled = (percent as usize * 20 / 100).min(20);
    format!(
        "[{}{}]",
        "#".repeat(filled),
        ".".repeat(20 - filled)
    )
}

#[cfg(test)]
mod tests;
