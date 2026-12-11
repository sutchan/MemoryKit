//! 引擎辅助函数：失败明细累积与测试友好的参数构造。

use crate::error::Error;
use crate::rules::ExclusionRules;
use crate::types::{OptimizeFailure, OptimizeOptions};

/// 报告中最多保留的失败明细条数（对应旧版“操作数超过 512 崩溃”的教训）。
pub(super) const MAX_FAILURES: usize = 32;

/// 在失败上限内向报告追加一条失败明细。
pub(super) fn push_failure(
    failures: &mut Vec<OptimizeFailure>,
    pid: u32,
    name: &str,
    err: &Error,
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
