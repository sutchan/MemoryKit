use super::*;
use crate::error::Error;
use crate::platform::mock::MockPlatform;

fn engine(platform: MockPlatform) -> Engine {
    Engine::new(Arc::new(platform))
}

#[test]
fn optimize_reports_freed_memory() {
    let mut engine = engine(MockPlatform::new().with_freed(256 * 1024 * 1024));
    let report = engine.optimize().unwrap();
    // MockPlatform 默认枚举 120 个进程，其中 explorer.exe 命中默认排除规则
    assert_eq!(report.processes.optimized, 119);
    assert!(report.recovered_bytes() >= 256 * 1024 * 1024);
    assert!(!report.elevated);
    assert!(engine.last_report().is_some());
}

#[test]
fn exclusions_are_reported() {
    let mut engine = engine(MockPlatform::new());
    let options = options_with_exclusions("explorer.exe|chrome.exe");
    let report = engine.optimize_with(options).unwrap();
    assert_eq!(report.processes.excluded, 2);
    assert_eq!(report.processes.optimized, 118);
}

#[test]
fn single_pid_target_is_supported() {
    let mut engine = engine(MockPlatform::new());
    let options = OptimizeOptions {
        target_pid: Some(4242),
        ..OptimizeOptions::default()
    };
    let report = engine.optimize_with(options).unwrap();
    assert_eq!(report.processes.scanned, 1);
    assert_eq!(report.processes.optimized, 1);
    assert!(report.failures.is_empty());
}

#[test]
fn single_pid_target_refuses_protected_process() {
    // PID 8 在模拟平台上被映射为 lsass.exe：单进程路径必须与批量路径共用保护清单，
    // 且以策略性错误结束，而不是“个别进程失败但整体成功”。
    let mut engine = engine(MockPlatform::new());
    let options = OptimizeOptions {
        target_pid: Some(8),
        ..OptimizeOptions::default()
    };
    let err = engine
        .optimize_with(options)
        .expect_err("保护清单内的进程必须被拒绝");
    assert!(matches!(err, Error::Protected(_)));
    assert!(
        err.user_message().contains("lsass.exe"),
        "错误应指出命中的进程：{}",
        err.user_message()
    );
}

#[test]
fn second_snapshot_failure_is_reported_instead_of_silently_zero() {
    // 第 2 次快照（优化后）失败：报告必须留下可解释的失败明细，而不是假装回收 0 字节。
    let mut engine = engine(MockPlatform::new().failing_snapshot_at(2));
    let report = engine.optimize().unwrap();
    assert!(report
        .failures
        .iter()
        .any(|failure| failure.pid == 0 && failure.name == "memory snapshot"));
    assert_eq!(report.system_freed_bytes(), 0);
}

#[test]
fn flush_failures_are_recorded_not_fatal() {
    let mut engine = engine(MockPlatform::new().failing_flush());
    let options = OptimizeOptions {
        flush_lists: true,
        ..OptimizeOptions::default()
    };
    let report = engine.optimize_with(options).unwrap();
    assert!(!report.flushed_modified);
    assert!(!report.purged_standby);
    assert_eq!(report.failures.len(), 2);
}

#[test]
fn auto_optimize_respects_threshold() {
    let config = Config {
        auto_optimize_enabled: true,
        threshold_percent: 80,
        interval_secs: 3,
        ..Default::default()
    };

    let mut low = Engine::with_config(Arc::new(MockPlatform::new().with_usage(30)), config.clone());
    assert!(!low.should_auto_optimize());
    assert!(low.tick().is_none());

    let mut high = Engine::with_config(Arc::new(MockPlatform::new().with_usage(90)), config);
    assert!(high.should_auto_optimize());
    assert!(high.tick().is_some());
}

#[test]
fn auto_optimize_respects_interval() {
    let config = Config {
        auto_optimize_enabled: true,
        threshold_percent: 10,
        interval_secs: 60,
        ..Default::default()
    };
    let mut engine = Engine::with_config(Arc::new(MockPlatform::new().with_usage(95)), config);
    assert!(engine.tick().is_some());
    // 刚跑过，间隔未到
    assert!(!engine.should_auto_optimize());
    assert_eq!(engine.seconds_until_next_auto_run(), Some(60));
}
