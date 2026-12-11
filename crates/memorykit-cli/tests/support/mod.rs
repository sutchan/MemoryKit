//! L2 集成测试的公共工具：以子进程方式运行真实 CLI，并提供隔离的临时环境。
//!
//! 隔离要点：配置文件位置由 `MEMORYKIT_CONFIG` 指定，日志目录由 `LOCALAPPDATA` 指定，
//! 二者都指向一次性临时目录，不触碰真实用户环境；目录在 `Drop` 时删除。

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// 被测二进制路径，由 Cargo 在编译集成测试时注入。
pub const BIN: &str = env!("CARGO_BIN_EXE_memorykit");

/// 并行用例的序号，保证临时目录名不冲突。
static COUNTER: AtomicU32 = AtomicU32::new(0);

/// 一次 CLI 调用的结果。
#[derive(Debug)]
pub struct Run {
    /// 进程退出码。
    pub code: i32,
    /// 标准输出。
    pub stdout: String,
    /// 标准错误。
    pub stderr: String,
}

impl Run {
    /// 解析标准输出为 JSON；不是合法 JSON 时直接失败并打印原文。
    pub fn json(&self) -> serde_json::Value {
        match serde_json::from_str(&self.stdout) {
            Ok(value) => value,
            Err(err) => panic!("标准输出不是合法 JSON（{err}）：\n{}", self.stdout),
        }
    }
}

/// 隔离的临时目录：配置与日志都写在这里。
#[derive(Debug)]
pub struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    /// 创建沙箱目录（名称含进程号与序号，避免并行用例互相覆盖）。
    pub fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let name = format!("memorykit-l2-{pid}-{seq}-{tag}");
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("创建临时目录失败");
        Self { root }
    }

    /// 沙箱根目录。
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 配置文件路径。
    pub fn config_path(&self) -> PathBuf {
        self.root.join("config.json")
    }

    /// 预置一份配置文件内容。
    pub fn write_config(&self, body: &str) {
        let path = self.config_path();
        if let Err(err) = std::fs::write(&path, body) {
            panic!("写入配置文件失败：{err}");
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// 在隔离环境中运行 CLI，返回退出码与输出。
///
/// 不注入额外命令行参数，以免干扰旧版 `/` 参数的翻译逻辑；
/// 配置文件位置改由 `MEMORYKIT_CONFIG` 环境变量指定。
/// `MEMORYKIT_SIMULATE=1` 强制使用模拟平台，使统计值在各平台一致且不触碰真实内存。
///
/// 子进程会继承 `LLVM_PROFILE_FILE`（`cargo llvm-cov` 设置），若不显式清除，
/// 子进程与测试进程会写同一个 profraw 文件并互相覆盖，导致覆盖率数据失真。
pub fn run(sandbox: &Sandbox, args: &[&str]) -> Run {
    let output = Command::new(BIN)
        .args(args)
        .env("MEMORYKIT_SIMULATE", "1")
        .env("MEMORYKIT_CONFIG", sandbox.config_path())
        .env("APPDATA", sandbox.root())
        .env("LOCALAPPDATA", sandbox.root())
        .env_remove("LLVM_PROFILE_FILE")
        .output()
        .expect("启动 CLI 失败");

    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    }
}
