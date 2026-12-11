use super::*;
use memorykit_core::types::{MemorySnapshot, OptimizeReport};

#[test]
fn bar_is_twenty_cells() {
    assert_eq!(usage_bar(0), "[....................]");
    assert_eq!(usage_bar(100), "[####################]");
    assert_eq!(usage_bar(50).chars().count(), 22);
}

#[test]
fn report_view_flattens_times() {
    let report = OptimizeReport {
        started_at: std::time::SystemTime::UNIX_EPOCH,
        duration: std::time::Duration::from_millis(42),
        elevated: true,
        processes: memorykit_core::ProcessStats {
            optimized: 3,
            released_bytes: 1024,
            ..Default::default()
        },
        before: MemorySnapshot::default(),
        after: MemorySnapshot::default(),
        flushed_modified: false,
        purged_standby: false,
        failures: Vec::new(),
    };
    let view = ReportView::from(&report);
    assert_eq!(view.duration_ms, 42);
    assert_eq!(view.optimized, 3);
    assert_eq!(view.recovered_bytes, 1024);
}
