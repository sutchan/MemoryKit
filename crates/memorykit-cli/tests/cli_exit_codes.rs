//! L2 端到端测试（退出码与配置持久化）。
//!
//! 覆盖 `docs/CLI规范.md` 第 4 节的四种退出码（0/1/2/3），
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
    assert!(
        result.stderr.contains("未知配置键"),
        "stderr 应说明原因：{}",
        result.stderr
    );
}

#[test]
fn config_set_rejects_out_of_range_value_with_code_two() {
    let sandbox = Sandbox::new("bad-value");
    let result = run(&sandbox, &["config", "set", "threshold-percent", "999"]);
    assert_eq!(result.code, 2, "越界取值应返回退出码 2");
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
    assert!(
        result.stderr.contains("旧版参数"),
        "stderr 应提示新语法：{}",
        result.stderr
    );
}

#[test]
fn legacy_help_switch_prints_usage() {
    let sandbox = Sandbox::new("legacy-help");
    let result = run(&sandbox, &["/?"]);
    assert_eq!(result.code, 0, "stderr={}", result.stderr);
    assert!(result.stdout.contains("Usage"), "应输出帮助：{}", result.stdout);
}

#[test]
fn broken_config_falls_back_to_defaults_with_warning() {
    let sandbox = Sandbox::new("broken");
    sandbox.write_config("{ this is not json");

    let result = run(&sandbox, &["status", "--json"]);
    assert_eq!(result.code, 0, "配置损坏不应导致启动失败：{}", result.stderr);
    assert!(
        result.stderr.contains("配置文件"),
        "stderr 应提示配置问题：{}",
        result.stderr
    );
}
