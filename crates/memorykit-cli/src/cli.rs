//! 命令行定义。

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// MemoryKit：安全地回收 Windows 物理内存。
#[derive(Debug, Parser)]
#[command(
    name = "memorykit",
    version,
    about = "MemoryKit — 安全地回收 Windows 物理内存",
    long_about = None,
    disable_help_subcommand = true,
    after_help = "退出码：0 成功 / 1 运行失败 / 2 参数错误 / 3 需要管理员权限"
)]
pub struct Cli {
    /// 界面语言：auto / en-US / zh-CN / zh-TW
    #[arg(long, global = true, value_name = "LANG")]
    pub lang: Option<String>,

    /// 输出调试日志
    #[arg(long, global = true)]
    pub verbose: bool,

    /// 指定配置文件（默认 %APPDATA%\MemoryKit\config.json）
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// 子命令；缺省时打印帮助
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// 子命令。
#[derive(Debug, Subcommand)]
pub enum Command {
    /// 显示当前内存使用情况
    Status {
        /// 以 JSON 输出，便于脚本消费
        #[arg(long)]
        json: bool,
    },

    /// 执行一次内存优化
    Optimize {
        /// 同时刷新 Modified Page List 并清理 Standby List（需管理员）
        #[arg(long, short)]
        flush: bool,

        /// 排除进程，可重复；支持 | 分隔与 * ? 通配符
        #[arg(long, value_name = "LIST")]
        exclude: Vec<String>,

        /// 包含服务与后台进程（需管理员）
        #[arg(long)]
        include_services: bool,

        /// 仅优化指定 PID（命中关键进程保护清单时直接拒绝，退出码 1）
        #[arg(long, value_name = "PID")]
        pid: Option<u32>,

        /// 以 JSON 输出完整报告
        #[arg(long)]
        json: bool,

        /// 只输出一行摘要（适合计划任务）
        #[arg(long)]
        quiet: bool,
    },

    /// 查看或修改配置
    Config {
        /// 子操作
        #[command(subcommand)]
        action: ConfigAction,
    },
}

/// `config` 子命令的操作。
#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// 打印配置文件路径
    Path,

    /// 打印当前配置
    Show {
        /// 以 JSON 输出
        #[arg(long)]
        json: bool,
    },

    /// 修改一项配置并保存
    Set {
        /// 配置键，例如 threshold-percent
        key: String,
        /// 配置值
        value: String,
    },
}
