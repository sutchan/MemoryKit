//! 极简文件日志：单文件轮转，不引第三方日志框架。
//!
//! 目的仅为排障（NFR-07）。默认只记录一次优化一行摘要，避免产生隐私敏感内容：
//! 日志里只出现进程名与 PID，不记录命令行、路径或用户数据。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// 日志级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// 错误。
    Error,
    /// 警告。
    Warn,
    /// 信息。
    Info,
    /// 调试。
    Debug,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
        }
    }

    /// 由字符串解析（DEBUG/INFO/WARN/ERROR）。
    pub fn from_str_loose(value: &str) -> Level {
        match value.trim().to_ascii_lowercase().as_str() {
            "error" => Level::Error,
            "warn" | "warning" => Level::Warn,
            "debug" | "trace" => Level::Debug,
            _ => Level::Info,
        }
    }
}

/// 单个日志文件的大小上限：1 MiB。
const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// 保留的历史文件数量。
const KEEP_FILES: u32 = 3;

struct Logger {
    path: PathBuf,
    level: Level,
    lock: Mutex<()>,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

/// 初始化日志。重复调用只会保留第一次的结果。
pub fn init(path: &Path, level: Level) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = LOGGER.set(Logger {
        path: path.to_path_buf(),
        level,
        lock: Mutex::new(()),
    });
}

/// 初始化失败或未初始化时静默丢弃日志，绝不影响主流程。
pub fn write(level: Level, message: &str) {
    let Some(logger) = LOGGER.get() else {
        return;
    };
    if level > logger.level {
        return;
    }
    let _guard = match logger.lock.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let _ = rotate_if_needed(&logger.path);
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&logger.path)
    {
        let stamp = timestamp();
        let _ = writeln!(file, "{stamp} [{}] {message}", level.label());
    }
}

fn rotate_if_needed(path: &Path) -> std::io::Result<()> {
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size < MAX_FILE_BYTES {
        return Ok(());
    }
    for index in (1..KEEP_FILES).rev() {
        let from = path.with_extension(format!("log.{index}"));
        let to = path.with_extension(format!("log.{}", index + 1));
        if from.exists() {
            let _ = fs::rename(&from, &to);
        }
    }
    if path.exists() {
        let _ = fs::rename(path, path.with_extension("log.1"));
    }
    Ok(())
}

/// 无依赖的本地时间戳（仅用于日志行前缀，精度到秒）。
fn timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = seconds / 86_400;
    let secs_of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        secs_of_day / 3600,
        (secs_of_day % 3600) / 60,
        secs_of_day % 60
    )
}

/// Howard Hinnant 的 days → (y, m, d) 算法。
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 记录信息级日志。
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::logging::write($crate::logging::Level::Info, &format!($($arg)*))
    };
}

/// 记录警告级日志。
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        $crate::logging::write($crate::logging::Level::Warn, &format!($($arg)*))
    };
}

/// 记录错误级日志。
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::logging::write($crate::logging::Level::Error, &format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_are_correct() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }

    #[test]
    fn level_parsing() {
        assert_eq!(Level::from_str_loose("DEBUG"), Level::Debug);
        assert_eq!(Level::from_str_loose("weird"), Level::Info);
        assert!(Level::Error < Level::Debug);
    }
}
