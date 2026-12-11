//! 旧版 `Reduce Memory` 命令行参数的兼容层。
//!
//! 旧版用法：
//! ```text
//! ReduceMemory.exe /O
//! ReduceMemory.exe /O /E chrome.exe
//! ReduceMemory.exe /F
//! ReduceMemory.exe /?
//! ```
//! 本层把这类参数翻译成新语法，保证把旧快捷方式或计划任务指向 `memorykit.exe` 后仍能工作。

/// 检查是否是需要翻译的旧式参数。
pub fn is_legacy(args: &[String]) -> bool {
    args.iter()
        .any(|arg| arg.len() > 1 && arg.starts_with('/') && arg.chars().nth(1).is_some())
}

/// 把旧式参数翻译成新式 argv（不含程序名）。
pub fn translate(args: &[String]) -> Result<Vec<String>, String> {
    let mut optimize = false;
    let mut flush = false;
    let mut help = false;
    let mut excludes: Vec<String> = Vec::new();
    let mut index = 0usize;

    while index < args.len() {
        let arg = args[index].trim();
        let upper = arg.to_ascii_uppercase();
        match upper.as_str() {
            "/?" | "-?" | "/H" | "/HELP" => {
                help = true;
                index += 1;
            }
            "/O" | "/OPTIMIZE" => {
                optimize = true;
                index += 1;
            }
            "/F" | "/FLUSH" => {
                flush = true;
                index += 1;
            }
            "/E" | "/EXCLUDE" => {
                // 旧版把 /E 之后的全部参数当作进程名
                optimize = true;
                index += 1;
                while index < args.len() && !is_switch(&args[index]) {
                    let value = args[index].trim();
                    if !value.is_empty() {
                        excludes.push(value.to_string());
                    }
                    index += 1;
                }
            }
            other => return Err(format!("无法识别的旧版参数：{other}")),
        }
    }

    let mut translated = Vec::new();
    if help {
        translated.push("--help".to_string());
        return Ok(translated);
    }
    if !optimize && !flush {
        return Err("缺少 /O 或 /F 参数".to_string());
    }
    translated.push("optimize".to_string());
    if flush {
        translated.push("--flush".to_string());
    }
    if !excludes.is_empty() {
        translated.push("--exclude".to_string());
        translated.push(excludes.join("|"));
    }
    Ok(translated)
}

fn is_switch(value: &str) -> bool {
    value.len() > 1 && (value.starts_with('/') || value.starts_with('-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn detects_legacy_style() {
        assert!(is_legacy(&args(&["/O"])));
        assert!(!is_legacy(&args(&["status"])));
        assert!(!is_legacy(&args(&["--flush"])));
    }

    #[test]
    fn translates_optimize() {
        assert_eq!(translate(&args(&["/O"])).unwrap(), args(&["optimize"]));
    }

    #[test]
    fn translates_flush() {
        assert_eq!(
            translate(&args(&["/F"])).unwrap(),
            args(&["optimize", "--flush"])
        );
    }

    #[test]
    fn translates_exclusions() {
        let translated = translate(&args(&["/O", "/E", "chrome.exe", "code.exe"])).unwrap();
        assert_eq!(
            translated,
            args(&["optimize", "--exclude", "chrome.exe|code.exe"])
        );
    }

    #[test]
    fn combines_flush_and_exclusions() {
        let translated = translate(&args(&["/O", "/F", "/E", "a.exe"])).unwrap();
        assert_eq!(
            translated,
            args(&["optimize", "--flush", "--exclude", "a.exe"])
        );
    }

    #[test]
    fn translates_help() {
        assert_eq!(translate(&args(&["/?"])).unwrap(), args(&["--help"]));
    }

    #[test]
    fn rejects_unknown_switch() {
        assert!(translate(&args(&["/Z"])).is_err());
    }

    #[test]
    fn rejects_empty_command() {
        assert!(translate(&args(&[])).is_err());
    }
}
