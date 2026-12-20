//! L2 端到端测试（退出码与配置持久化）。
//!
//! 覆盖退出码 0/1/2（退出码 3 需要真实提权环境，由 `exit.rs` 单元测试覆盖），
//! 以及旧版 `/` 参数兼容层的翻译结果。
//!
//! 平台隔离：子进程统一带 `MEMORYKIT_SIMULATE=1`，强制使用模拟平台，
//! 因此在 Linux 与 Windows 上得到完全一致的结果。

mod support;

use crate::support::{run, Sandbox};

#[test]
fn config_path_points_at_the_active_config_file() {
    let sandbox = Sandbox::new("path");
    let result = run(&sandbox, &["config", "path"]);
    assert_eq!(result.code, 0, "stderr={}", result.stderr);
    assert_eq!(
        result.stdout.trim(),
        sandbox.config_path().display().to_string()
    );
}

#[test]
fn config_set_persists_and_reloads() {
    let sandbox = Sandbox::new("set");
    let result = run(&sandbox, &["config", "set", "threshold-percent", "42"]);
    assert_eq!(result.code, 0, "stderr={}", result.stderr);

    let show = run(&sandbox, &["config", "show", "--json"]);
    assert_eq!(show.code, 0, "stderr={}", show.stderr);
    assert_eq!(show.json()["threshold_percent"].as_u64(), Some(42));
}

#[test]
fn config_set_rejects_unknown_key_with_code_two() {
    let sandbox = Sandbox::new("bad-key");
    let result = run(&sandbox, &["config", "set", "not-a-key", "1"]);
    assert_eq!(result.code, 2, "未知配置键应返回退出码 2");
    let stderr = &result.stderr;
    assert!(stderr.contains("未知配置键"), "stderr 应说明原因：{stderr}");
}

#[test]
fn config_set_rejects_out_of_range_value_with_code_two() {
    let sandbox = Sandbox::new("bad-value");
    let result = run(&sandbox, &["config", "set", "threshold-percent", "999"]);
    assert_eq!(result.code, 2, "越界取值应返回退出码 2");
}

#[test]
fn protected_pid_exits_with_code_one() {
    // 模拟平台把 PID 8 映射为 lsass.exe：单进程路径必须拒绝保护进程（FR-19）。
    let sandbox = Sandbox::new("protected-pid");
    let result = run(&sandbox, &["optimize", "--pid", "8"]);
    assert_eq!(result.code, 1, "保护进程应返回退出码 1：{}", result.stderr);
    assert!(
        result.stderr.contains("受保护进程") && result.stderr.contains("lsass.exe"),
        "stderr 应说明命中的进程：{}",
        result.stderr
    );
}

#[test]
fn invalid_arguments_exit_with_code_two() {
    let sandbox = Sandbox::new("bad-arg");
    let result = run(&sandbox, &["optimize", "--pid", "not-a-number"]);
    assert_eq!(result.code, 2, "非法参数应返回退出码 2");
}

#[test]
fn unknown_legacy_switch_exits_with_code_two() {
    let sandbox = Sandbox::new("legacy");
    let result = run(&sandbox, &["/Z"]);
    assert_eq!(result.code, 2, "未知旧版参数应返回退出码 2");
    let stderr = &result.stderr;
    assert!(stderr.contains("旧版参数"), "stderr 应提示新语法：{stderr}");
}

#[test]
fn legacy_help_switch_prints_usage() {
    let sandbox = Sandbox::new("legacy-help");
    let result = run(&sandbox, &["/?"]);
    assert_eq!(result.code, 0, "stderr={}", result.stderr);
    let stdout = &result.stdout;
    assert!(stdout.contains("Usage"), "应输出帮助：{stdout}");
}

#[test]
fn broken_config_falls_back_to_defaults_with_warning() {
    let sandbox = Sandbox::new("broken");
    sandbox.write_config("{ this is not json");

    let result = run(&sandbox, &["status", "--json"]);
    let stderr = &result.stderr;
    assert_eq!(result.code, 0, "配置损坏不应导致启动失败：{stderr}");
    assert!(stderr.contains("配置文件"), "stderr 应提示配置问题");
}
