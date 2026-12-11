use super::*;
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
        target_pid: Some(4),
        ..OptimizeOptions::default()
    };
    let report = engine.optimize_with(options).unwrap();
    assert_eq!(report.processes.failed, 1);
    assert_eq!(report.failures.len(), 1);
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
