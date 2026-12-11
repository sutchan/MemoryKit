//! 优化引擎：把“配置 + 平台能力”编排成一次可审计的优化动作。

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crate::config::Config;
use crate::error::Result;
use crate::log_info;
use crate::platform::Platform;
use crate::rules::ExclusionRules;
use crate::types::{
    MemorySnapshot, OptimizeFailure, OptimizeOptions, OptimizeReport, ProcessStats,
};

/// 报告中最多保留的失败明细条数（对应旧版“操作数超过 512 崩溃”的教训）。
const MAX_FAILURES: usize = 32;

/// 优化引擎。
pub struct Engine {
    platform: Arc<dyn Platform>,
    config: Config,
    last_run_at: Option<Instant>,
    last_report: Option<OptimizeReport>,
}

impl Engine {
    /// 以默认配置创建。
    pub fn new(platform: Arc<dyn Platform>) -> Self {
        Self::with_config(platform, Config::default())
    }

    /// 以指定配置创建（内部会做归一化）。
    pub fn with_config(platform: Arc<dyn Platform>, config: Config) -> Self {
        let (config, _) = config.normalized();
        Self {
            platform,
            config,
            last_run_at: None,
            last_report: None,
        }
    }

    /// 当前配置。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 替换配置（已归一化）。
    pub fn replace_config(&mut self, config: Config) {
        let (config, warnings) = config.normalized();
        for warning in &warnings {
            log_info!("config: {}", warning.message());
        }
        self.config = config;
    }

    /// 平台句柄。
    pub fn platform(&self) -> &Arc<dyn Platform> {
        &self.platform
    }

    /// 是否管理员权限。
    pub fn is_elevated(&self) -> bool {
        self.platform.is_elevated()
    }

    /// 当前内存快照。
    pub fn snapshot(&self) -> Result<MemorySnapshot> {
        self.platform.snapshot()
    }

    /// 最近一次报告（只读）。
    pub fn last_report(&self) -> Option<&OptimizeReport> {
        self.last_report.as_ref()
    }

    /// 取走最近一次报告（GUI 用来弹出“已回收”提示）。
    pub fn take_report(&mut self) -> Option<OptimizeReport> {
        self.last_report.take()
    }

    /// 由配置推导出本次优化参数。
    pub fn options_from_config(&self) -> OptimizeOptions {
        OptimizeOptions {
            exclusions: self.config.exclusions.clone(),
            include_services: self.config.include_services,
            min_working_set_bytes: self.config.min_working_set_bytes(),
            flush_lists: self.config.flush_lists,
            target_pid: None,
        }
    }

    /// 用当前配置执行一次优化。
    pub fn optimize(&mut self) -> Result<OptimizeReport> {
        let options = self.options_from_config();
        self.optimize_with(options)
    }

    /// 用指定参数执行一次优化。
    pub fn optimize_with(&mut self, options: OptimizeOptions) -> Result<OptimizeReport> {
        let started_at = SystemTime::now();
        let clock = Instant::now();
        let before = self.platform.snapshot()?;
        let elevated = self.platform.is_elevated();
        let mut failures: Vec<OptimizeFailure> = Vec::new();

        let processes = match options.target_pid {
            Some(pid) => match self.platform.empty_working_set(pid) {
                Ok(()) => ProcessStats {
                    scanned: 1,
                    optimized: 1,
                    ..ProcessStats::default()
                },
                Err(err) => {
                    failures.push(OptimizeFailure {
                        pid,
                        name: format!("#{pid}"),
                        reason: err.user_message(),
                    });
                    ProcessStats {
                        scanned: 1,
                        failed: 1,
                        ..ProcessStats::default()
                    }
                }
            },
            None => self.platform.optimize_processes(&options)?,
        };

        let mut flushed_modified = false;
        let mut purged_standby = false;
        if options.flush_lists {
            match self.platform.flush_modified_list() {
                Ok(()) => flushed_modified = true,
                Err(err) => push_failure(&mut failures, 0, "modified page list", &err),
            }
            match self.platform.purge_standby_list() {
                Ok(()) => purged_standby = true,
                Err(err) => push_failure(&mut failures, 0, "standby list", &err),
            }
        }

        let after = self.platform.snapshot().unwrap_or(before);
        let report = OptimizeReport {
            started_at,
            duration: clock.elapsed(),
            elevated,
            processes,
            before,
            after,
            flushed_modified,
            purged_standby,
            failures,
        };

        log_info!(
            "optimize: {} 个进程已优化 / 排除 {} / 失败 {}，回收 {} MiB，耗时 {} ms，管理员={}",
            report.processes.optimized,
            report.processes.excluded,
            report.processes.failed,
            report.recovered_bytes() / (1024 * 1024),
            report.duration.as_millis(),
            elevated
        );

        self.last_run_at = Some(clock);
        self.last_report = Some(report.clone());
        Ok(report)
    }

    /// 现在是否满足自动优化条件（阈值 + 间隔）。
    pub fn should_auto_optimize(&self) -> bool {
        if !self.config.auto_optimize_enabled {
            return false;
        }
        if let Some(last) = self.last_run_at {
            let interval = Duration::from_secs(self.config.interval_secs as u64);
            if last.elapsed() < interval {
                return false;
            }
        }
        match self.platform.snapshot() {
            Ok(snapshot) => snapshot.used_percent_rounded() >= self.config.threshold_percent,
            Err(_) => false,
        }
    }

    /// 定时器心跳：满足条件则执行一次优化。
    pub fn tick(&mut self) -> Option<Result<OptimizeReport>> {
        if self.should_auto_optimize() {
            Some(self.optimize())
        } else {
            None
        }
    }

    /// 距下一次可执行自动优化的剩余秒数（用于界面倒计时）。
    pub fn seconds_until_next_auto_run(&self) -> Option<u64> {
        if !self.config.auto_optimize_enabled {
            return None;
        }
        let interval = Duration::from_secs(self.config.interval_secs as u64);
        match self.last_run_at {
            None => Some(0),
            Some(last) => {
                let elapsed = last.elapsed();
                if elapsed >= interval {
                    Some(0)
                } else {
                    Some(interval.as_secs().saturating_sub(elapsed.as_secs()))
                }
            }
        }
    }
}

fn push_failure(
    failures: &mut Vec<OptimizeFailure>,
    pid: u32,
    name: &str,
    err: &crate::error::Error,
) {
    if failures.len() >= MAX_FAILURES {
        return;
    }
    failures.push(OptimizeFailure {
        pid,
        name: name.to_string(),
        reason: err.user_message(),
    });
}

/// 便于上层构造只带排除规则的参数。
pub fn options_with_exclusions(raw: &str) -> OptimizeOptions {
    OptimizeOptions {
        exclusions: ExclusionRules::parse(raw),
        ..OptimizeOptions::default()
    }
}

#[cfg(test)]
mod tests;
