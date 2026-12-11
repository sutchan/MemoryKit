//! 终端输出：人类可读文本与 JSON 两种形态。

use memorykit_core::i18n::{format_bytes, t, Key, Lang};

pub use views::{FailureView, ReportView, StatusView};

mod views;

/// 打印状态。
pub fn print_status(lang: Lang, view: &StatusView) {
    let bar = usage_bar(view.used_percent);
    println!("{} v{}", t(lang, Key::AppTitle), view.version);
    println!(
        "{}: {}",
        t(lang, Key::LabelTotal),
        format_bytes(view.total_bytes)
    );
    println!(
        "{}: {}",
        t(lang, Key::LabelUsed),
        format_bytes(view.used_bytes)
    );
    println!(
        "{}: {}",
        t(lang, Key::LabelFree),
        format_bytes(view.available_bytes)
    );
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
        // 计划任务与脚本消费的形态：键名固定为英文，不随界面语言变化。
        println!(
            "recovered_bytes={} optimized={} excluded={} failed={}",
            view.recovered_bytes, view.optimized, view.excluded, view.failed
        );
        return;
    }

    println!(
        "{}: {}",
        t(lang, Key::LabelRecovered),
        format_bytes(view.recovered_bytes)
    );
    println!("{}: {} ms", t(lang, Key::ReportDuration), view.duration_ms);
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
    format!("[{}{}]", "#".repeat(filled), ".".repeat(20 - filled))
}

#[cfg(test)]
mod tests;
