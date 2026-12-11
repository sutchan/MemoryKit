//! L2 端到端测试（JSON 契约）：CLI 的 JSON 输出字段名与取值。
//!
//! 通过子进程调用真实二进制（`CARGO_BIN_EXE_memorykit`），验证
//! `docs/CLI规范.md` 第 2 节约定的 JSON 字段集合。
//!
//! 平台隔离：子进程统一带 `MEMORYKIT_SIMULATE=1`，强制使用模拟平台，
//! 因此在 Linux 与 Windows 上得到完全一致的结果，且不会触碰真实系统内存。

mod support;

use serde_json::Value;

use crate::support::{run, Sandbox};

/// `status --json` 的契约字段。
const STATUS_FIELDS: [&str; 8] = [
    "version",
    "total_bytes",
    "used_bytes",
    "available_bytes",
    "used_percent",
    "cached_bytes",
    "elevated",
    "simulated",
];

/// `optimize --json` 的契约字段。
const REPORT_FIELDS: [&str; 17] = [
    "started_at",
    "duration_ms",
    "elevated",
    "scanned",
    "optimized",
    "failed",
    "excluded",
    "skipped_small",
    "skipped_protected",
    "released_bytes",
    "system_freed_bytes",
    "recovered_bytes",
    "used_percent_before",
    "used_percent_after",
    "flushed_modified",
    "purged_standby",
    "failures",
];

/// `--quiet` 摘要必须包含的键。
const SUMMARY_KEYS: [&str; 4] = ["recovered_bytes=", "optimized=", "excluded=", "failed="];

fn sorted_keys(value: &Value) -> Vec<String> {
    let mut keys = value
        .as_object()
        .expect("JSON 顶层必须是对象")
        .keys()
        .cloned()
        .collect::<Vec<String>>();
    keys.sort();
    keys
}

fn sorted_expected(fields: &[&str]) -> Vec<String> {
    let mut expected = fields
        .iter()
        .map(|f| f.to_string())
        .collect::<Vec<String>>();
    expected.sort();
    expected
}

#[test]
fn status_json_has_exactly_the_contract_fields() {
    let sandbox = Sandbox::new("status");
    let result = run(&sandbox, &["status", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "status --json 应成功退出：{stderr}");

    let json = result.json();
    assert_eq!(
        sorted_keys(&json),
        sorted_expected(&STATUS_FIELDS),
        "status --json 字段与 CLI 规范不一致"
    );

    assert_eq!(json["version"], memorykit_core::VERSION);
    assert!(json["total_bytes"].as_u64().unwrap_or(0) > 0);
    assert!(json["used_percent"].as_u64().unwrap_or(101) <= 100);
    assert_eq!(json["simulated"], Value::Bool(true));
}

#[test]
fn optimize_json_has_exactly_the_contract_fields() {
    let sandbox = Sandbox::new("optimize");
    let result = run(&sandbox, &["optimize", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "optimize --json 应成功退出：{stderr}");

    let json = result.json();
    assert_eq!(
        sorted_keys(&json),
        sorted_expected(&REPORT_FIELDS),
        "optimize --json 字段与 CLI 规范不一致"
    );
}

#[test]
fn optimize_json_reports_consistent_counters() {
    let sandbox = Sandbox::new("counters");
    let result = run(&sandbox, &["optimize", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "stderr={stderr}");

    let json = result.json();
    let scanned = json["scanned"].as_u64().expect("scanned 必须是数字");
    let optimized = json["optimized"].as_u64().expect("optimized 必须是数字");
    let excluded = json["excluded"].as_u64().expect("excluded 必须是数字");
    let failed = json["failed"].as_u64().expect("failed 必须是数字");

    assert!(scanned > 0, "应至少枚举到一个进程");
    assert!(optimized > 0, "应至少优化一个进程");
    assert!(
        optimized + excluded + failed <= scanned,
        "分类计数不得超过扫描数"
    );
    assert_eq!(json["flushed_modified"], Value::Bool(false));
    assert_eq!(json["purged_standby"], Value::Bool(false));
}

#[test]
fn optimize_json_failures_are_explainable() {
    let sandbox = Sandbox::new("failures");
    let result = run(&sandbox, &["optimize", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "stderr={stderr}");

    // 失败明细最多 32 条，且每条都带 pid / name / reason（MO-2 可解释率 100%）。
    let json = result.json();
    let failures = json["failures"].as_array().expect("failures 必须是数组");
    assert!(failures.len() <= 32, "失败明细最多 32 条");
    for failure in failures {
        assert!(failure["pid"].is_u64(), "失败明细缺少 pid");
        assert!(failure["name"].is_string(), "失败明细缺少 name");
        assert!(
            failure["reason"].as_str().is_some_and(|r| !r.is_empty()),
            "失败明细缺少 reason"
        );
    }
}

#[test]
fn optimize_json_reports_flush_results() {
    let sandbox = Sandbox::new("flush");
    let result = run(&sandbox, &["optimize", "--flush", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "stderr={stderr}");

    let json = result.json();
    assert_eq!(json["flushed_modified"], Value::Bool(true));
    assert_eq!(json["purged_standby"], Value::Bool(true));
}

#[test]
fn optimize_quiet_uses_fixed_english_keys() {
    let sandbox = Sandbox::new("quiet");
    let result = run(&sandbox, &["optimize", "--quiet"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "stderr={stderr}");

    let line = result.stdout.trim();
    for key in SUMMARY_KEYS {
        assert!(line.contains(key), "摘要缺少 {key}");
    }
    assert_eq!(result.stdout.lines().count(), 1, "--quiet 只应输出一行");
}

#[test]
fn config_show_json_exposes_schema_version() {
    let sandbox = Sandbox::new("show");
    let result = run(&sandbox, &["config", "show", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "stderr={stderr}");

    let json = result.json();
    let schema_version = memorykit_core::config::SCHEMA_VERSION as u64;
    assert_eq!(json["schema_version"].as_u64(), Some(schema_version));
    let exclusions = &json["exclusions"];
    assert!(exclusions.is_array(), "排除规则以字符串数组形式导出");
}
