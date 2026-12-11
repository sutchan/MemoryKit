//! `memorykit` 命令行入口。

mod cli;
mod exit;
mod legacy;
mod output;
mod settings;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use memorykit_core::config::Config;
use memorykit_core::error::Error;
use memorykit_core::i18n::{t, Key, Lang};
use memorykit_core::logging::{self, Level};
use memorykit_core::rules::ExclusionRules;
use memorykit_core::types::OptimizeOptions;
use memorykit_core::{default_platform, Engine};

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let argv = if legacy::is_legacy(&raw) {
        match legacy::translate(&raw) {
            Ok(translated) => translated,
            Err(message) => {
                eprintln!("{message}");
                eprintln!("提示：旧版参数为 /O、/F、/E、/?；新版请使用 `memorykit optimize` 或 `memorykit --help`。");
                return ExitCode::from(2);
            }
        }
    } else {
        raw
    };

    let parsed = cli::Cli::try_parse_from(std::iter::once("memorykit".to_string()).chain(argv));
    let cli = match parsed {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            return ExitCode::from(if err.use_stderr() { 2 } else { 0 });
        }
    };

    match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{}", err.user_message());
            ExitCode::from(exit::code_for(&err))
        }
    }
}

fn run(cli: cli::Cli) -> Result<ExitCode, Error> {
    let config_path = cli.config.clone().unwrap_or_else(Config::resolve_path);
    let (config, warnings) = Config::load_or_default(&config_path);
    let lang = Lang::resolve(cli.lang.as_deref().unwrap_or(&config.language));

    logging::init(
        &log_file(),
        if cli.verbose {
            Level::Debug
        } else {
            Level::Info
        },
    );
    for warning in &warnings {
        eprintln!("warning: {}", warning.message());
    }

    let Some(command) = cli.command else {
        let mut cmd = <cli::Cli as clap::CommandFactory>::command();
        let _ = cmd.print_help();
        return Ok(ExitCode::SUCCESS);
    };

    match command {
        cli::Command::Status { json } => {
            let engine = Engine::with_config(default_platform(), config);
            let snapshot = engine.snapshot()?;
            let view = output::StatusView::new(
                &snapshot,
                engine.is_elevated(),
                engine.platform().is_simulated(),
            );
            if json {
                println!("{}", to_json(&view)?);
            } else {
                output::print_status(lang, &view);
            }
        }

        cli::Command::Optimize {
            flush,
            exclude,
            include_services,
            pid,
            json,
            quiet,
        } => {
            let mut engine = Engine::with_config(default_platform(), config);
            let mut options: OptimizeOptions = engine.options_from_config();
            if flush {
                options.flush_lists = true;
            }
            if include_services {
                options.include_services = true;
            }
            options.target_pid = pid;
            if !exclude.is_empty() {
                let mut rules = options.exclusions.clone();
                for raw in &exclude {
                    for pattern in ExclusionRules::parse(raw).patterns() {
                        rules.push(pattern);
                    }
                }
                options.exclusions = rules;
            }

            let report = engine.optimize_with(options)?;
            let view = output::ReportView::from(&report);
            if json {
                println!("{}", to_json(&view)?);
            } else {
                output::print_report(lang, &view, quiet);
                // `--quiet` 的契约是「只输出一行摘要」，因此不再追加提示行。
                if !quiet && !report.elevated && report.processes.released_bytes == 0 {
                    println!("{}", t(lang, Key::ModeStandardHint));
                }
            }
        }

        cli::Command::Config { action } => match action {
            cli::ConfigAction::Path => println!("{}", config_path.display()),
            cli::ConfigAction::Show { json } => {
                if json {
                    let body = serde_json::to_string_pretty(&config)
                        .map_err(|err| Error::Config(err.to_string()))?;
                    println!("{body}");
                } else {
                    for (key, value) in settings::describe(&config) {
                        println!("{key:<20} {value}");
                    }
                }
            }
            cli::ConfigAction::Set { key, value } => {
                let mut updated = config.clone();
                // 未知键或越界取值属于参数错误，按 CLI 规范以退出码 2 结束。
                if let Err(message) = settings::apply(&mut updated, &key, &value) {
                    eprintln!("参数错误：{message}");
                    return Ok(ExitCode::from(exit::USAGE));
                }
                let (updated, warnings) = updated.normalized();
                updated.save(&config_path)?;
                println!("{} = {}", key, value);
                for warning in warnings {
                    eprintln!("warning: {}", warning.message());
                }
            }
        },
    }

    Ok(ExitCode::SUCCESS)
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, Error> {
    serde_json::to_string_pretty(value).map_err(|err| Error::Config(err.to_string()))
}

fn log_file() -> PathBuf {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir)
            .join(memorykit_core::LOG_DIR_RELATIVE_PATH)
            .join("memorykit.log");
    }
    PathBuf::from("memorykit.log")
}
