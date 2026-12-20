//! MemoryKit 核心库。
//!
//! 设计要点：
//! - 所有 Windows 调用收敛在 [`platform`] 模块的 [`Platform`] trait 之后，
//!   其余模块（引擎、配置、规则、文案）与操作系统无关，可在 Linux CI 上测试。
//! - 一次“优化”被建模为可序列化的 [`OptimizeReport`]，GUI、CLI、日志共用同一份事实。
//! - 本库不触碰网络，不采集任何用户数据。

#![warn(missing_docs)]

pub mod config;
pub mod engine;
pub mod error;
pub mod i18n;
pub mod logging;
pub mod platform;
pub mod rules;
pub mod safe_list;
pub mod types;

pub use config::Config;
pub use engine::Engine;
pub use error::{Error, Result};
pub use platform::{default_platform, Platform};
pub use rules::ExclusionRules;
pub use types::{MemorySnapshot, OptimizeFailure, OptimizeOptions, OptimizeReport, ProcessStats};

/// 当前版本号，来自 `Cargo.toml`（全仓库唯一版本源）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 配置文件相对 `%APPDATA%` 的默认位置。
pub const CONFIG_RELATIVE_PATH: &str = r"MemoryKit\config.json";

/// 日志目录相对 `%LOCALAPPDATA%` 的默认位置。
pub const LOG_DIR_RELATIVE_PATH: &str = r"MemoryKit\logs";
