//! 配置：schema、默认值、归一化（钳制）与原子落盘。
//!
//! 设计原则：**任何非法值都不报错中断，而是钳制到合法区间并产出警告**，
//! 保证用户手改 JSON 写错时程序仍能启动（对应 PRD 的 NFR-05）。

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::rules::ExclusionRules;
use crate::CONFIG_RELATIVE_PATH;

/// 配置 schema 版本，用于未来迁移。
pub const SCHEMA_VERSION: u32 = 1;

/// 自动优化间隔下限（秒），对应旧版“小于 3 视为 3”。
pub const INTERVAL_MIN_SECS: u32 = 3;
/// 自动优化间隔上限（秒）。
pub const INTERVAL_MAX_SECS: u32 = 99_999;
/// 内存占用阈值下限（百分比）。
pub const THRESHOLD_MIN_PERCENT: u8 = 10;
/// 内存占用阈值上限（百分比）。
pub const THRESHOLD_MAX_PERCENT: u8 = 99;
/// 内置托盘图标包数量。
pub const ICON_PACK_COUNT: u8 = 4;

/// 归一化过程中产生的提示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigWarning {
    /// 间隔被钳制到合法区间。
    IntervalClamped(u32, u32),
    /// 阈值被钳制到合法区间。
    ThresholdClamped(u8, u8),
    /// 图标包索引越界。
    IconPackClamped(u8),
    /// schema 版本比当前程序更新。
    NewerSchema(u32),
    /// 语言标签无法识别。
    UnknownLanguage(String),
}

impl ConfigWarning {
    /// 面向用户的说明。
    pub fn message(&self) -> String {
        match self {
            ConfigWarning::IntervalClamped(from, to) => {
                format!("自动优化间隔 {from}s 超出范围，已调整为 {to}s")
            }
            ConfigWarning::ThresholdClamped(from, to) => {
                format!("阈值 {from}% 超出范围，已调整为 {to}%")
            }
            ConfigWarning::IconPackClamped(value) => {
                format!("托盘图标包 {value} 不存在，已回退到第 1 套")
            }
            ConfigWarning::NewerSchema(version) => {
                format!("配置文件 schema v{version} 比程序支持的 v{SCHEMA_VERSION} 更新，已按兼容模式读取")
            }
            ConfigWarning::UnknownLanguage(tag) => format!("未知语言 {tag}，已回退到自动检测"),
        }
    }
}

/// 持久化配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// schema 版本。
    pub schema_version: u32,
    /// 界面语言：`auto` 或 `en-US` / `zh-CN` / `zh-TW`。
    pub language: String,
    /// 是否开机自启。
    pub start_with_windows: bool,
    /// 启动后隐藏主窗口。
    pub hide_on_start: bool,
    /// 关闭窗口时最小化到托盘。
    pub minimize_to_tray: bool,
    /// 主窗口置顶。
    pub always_on_top: bool,
    /// 托盘图标包（0..=3）。
    pub tray_icon_pack: u8,
    /// 是否启用阈值自动优化。
    pub auto_optimize_enabled: bool,
    /// 触发自动优化的内存占用阈值（百分比）。
    pub threshold_percent: u8,
    /// 自动优化检查间隔（秒）。
    pub interval_secs: u32,
    /// 排除进程规则。
    pub exclusions: ExclusionRules,
    /// 是否包含服务与后台进程。
    pub include_services: bool,
    /// 手动/自动优化时是否刷新 Modified Page List 并清理 Standby List。
    pub flush_lists: bool,
    /// 工作集小于该值（KiB）的进程跳过。
    pub min_working_set_kb: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            language: "auto".to_string(),
            start_with_windows: false,
            hide_on_start: false,
            minimize_to_tray: true,
            always_on_top: false,
            tray_icon_pack: 0,
            auto_optimize_enabled: false,
            threshold_percent: 20,
            interval_secs: 15,
            exclusions: ExclusionRules::parse("explorer.exe"),
            include_services: false,
            flush_lists: false,
            min_working_set_kb: 1024,
        }
    }
}

impl Config {
    /// 默认配置文件路径：`%APPDATA%\MemoryKit\config.json`。
    pub fn default_path() -> PathBuf {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join(CONFIG_RELATIVE_PATH);
        }
        PathBuf::from("config.json")
    }

    /// 实际路径：`MEMORYKIT_CONFIG` 环境变量优先，便于绿色版与测试。
    pub fn resolve_path() -> PathBuf {
        match std::env::var_os("MEMORYKIT_CONFIG") {
            Some(path) if !path.is_empty() => PathBuf::from(path),
            _ => Self::default_path(),
        }
    }

    /// 读取配置；文件不存在时返回默认配置。
    pub fn load(path: &Path) -> Result<(Self, Vec<ConfigWarning>)> {
        if !path.exists() {
            return Ok((Self::default(), Vec::new()));
        }
        let raw = fs::read_to_string(path)?;
        if raw.trim().is_empty() {
            return Ok((Self::default(), Vec::new()));
        }
        let parsed: Config = serde_json::from_str(&raw)
            .map_err(|err| Error::Config(format!("{}：{err}", path.display())))?;
        Ok(parsed.normalized())
    }

    /// 读取配置，任何错误都退化为默认值（GUI 启动路径使用）。
    pub fn load_or_default(path: &Path) -> (Self, Vec<ConfigWarning>) {
        Self::load(path).unwrap_or_else(|_| (Self::default(), Vec::new()))
    }

    /// 原子保存：先写临时文件再重命名，避免断电留下半截 JSON。
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body =
            serde_json::to_string_pretty(self).map_err(|err| Error::Config(err.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, body.as_bytes())?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    /// 归一化：钳制越界值并给出警告。
    pub fn normalized(mut self) -> (Self, Vec<ConfigWarning>) {
        let mut warnings = Vec::new();

        if self.schema_version > SCHEMA_VERSION {
            warnings.push(ConfigWarning::NewerSchema(self.schema_version));
        }
        self.schema_version = SCHEMA_VERSION;

        if !(INTERVAL_MIN_SECS..=INTERVAL_MAX_SECS).contains(&self.interval_secs) {
            let clamped = self
                .interval_secs
                .clamp(INTERVAL_MIN_SECS, INTERVAL_MAX_SECS);
            warnings.push(ConfigWarning::IntervalClamped(self.interval_secs, clamped));
            self.interval_secs = clamped;
        }

        if !(THRESHOLD_MIN_PERCENT..=THRESHOLD_MAX_PERCENT).contains(&self.threshold_percent) {
            let clamped = self
                .threshold_percent
                .clamp(THRESHOLD_MIN_PERCENT, THRESHOLD_MAX_PERCENT);
            warnings.push(ConfigWarning::ThresholdClamped(
                self.threshold_percent,
                clamped,
            ));
            self.threshold_percent = clamped;
        }

        if self.tray_icon_pack >= ICON_PACK_COUNT {
            warnings.push(ConfigWarning::IconPackClamped(self.tray_icon_pack));
            self.tray_icon_pack = 0;
        }

        let language = self.language.trim();
        if !language.is_empty()
            && !language.eq_ignore_ascii_case("auto")
            && crate::i18n::Lang::from_tag(language).is_none()
        {
            warnings.push(ConfigWarning::UnknownLanguage(language.to_string()));
            self.language = "auto".to_string();
        } else if language.eq_ignore_ascii_case("auto") {
            self.language = "auto".to_string();
        } else {
            self.language = language.to_string();
        }

        if self.min_working_set_kb > 16 * 1024 * 1024 {
            self.min_working_set_kb = 16 * 1024 * 1024;
        }

        (self, warnings)
    }

    /// 换算成引擎所需的最小工作集字节数。
    pub fn min_working_set_bytes(&self) -> u64 {
        self.min_working_set_kb.saturating_mul(1024)
    }
}

#[cfg(test)]
mod tests;
