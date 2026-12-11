//! 轻量多语言：编译期内嵌文案表，零运行时依赖。
//!
//! 新增文案只需在 [`texts!`] 里加一行，三语必须同时给出，
//! 少写一种语言会直接编译失败——这是刻意的约束。

use std::fmt::Write as _;

/// 界面语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    /// 英语。
    #[default]
    En,
    /// 简体中文。
    ZhCn,
    /// 繁体中文。
    ZhTw,
}

impl Lang {
    /// 全部内置语言。
    pub const ALL: [Lang; 3] = [Lang::En, Lang::ZhCn, Lang::ZhTw];

    /// 由 BCP-47 风格标签解析（大小写不敏感，接受 `zh-Hans` 等变体）。
    pub fn from_tag(tag: &str) -> Option<Self> {
        let normalized = tag.trim().to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            "en" | "en-us" | "en-gb" => Some(Lang::En),
            "zh" | "zh-cn" | "zh-hans" | "zh-sg" => Some(Lang::ZhCn),
            "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" => Some(Lang::ZhTw),
            _ => None,
        }
    }

    /// 规范标签。
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en-US",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// 语言自身的名称，用于下拉框。
    pub fn display_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
        }
    }

    /// 依据系统 UI 语言自动选择；识别失败或多语言不支持时回退英语。
    pub fn auto_detect() -> Self {
        #[cfg(windows)]
        {
            // 0x0804 简体 / 0x0404、0x0C04 繁体
            let lang_id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            return match lang_id {
                0x0804 => Lang::ZhCn,
                0x0404 | 0x0C04 | 0x1404 => Lang::ZhTw,
                _ => Lang::En,
            };
        }
        #[cfg(not(windows))]
        {
            if let Ok(value) = std::env::var("LANG") {
                if let Some(lang) =
                    Lang::from_tag(value.split('.').next().unwrap_or(value.as_str()))
                {
                    return lang;
                }
            }
            Lang::En
        }
    }

    /// 解析 `auto` 或具体标签。
    pub fn resolve(config_value: &str) -> Self {
        if config_value.trim().eq_ignore_ascii_case("auto") || config_value.trim().is_empty() {
            return Lang::auto_detect();
        }
        Self::from_tag(config_value).unwrap_or_else(Self::auto_detect)
    }
}


mod texts;
pub use texts::Key;
use texts::TABLE;

/// 取一条文案。
pub fn t(lang: Lang, key: Key) -> &'static str {
    let row = TABLE[key as usize];
    match lang {
        Lang::En => row.0,
        Lang::ZhCn => row.1,
        Lang::ZhTw => row.2,
    }
}

/// 取一条含 `{name}` 占位符的文案并替换。
pub fn tf(lang: Lang, key: Key, pairs: &[(&str, &str)]) -> String {
    let mut out = t(lang, key).to_string();
    for (name, value) in pairs {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// 把字节数格式化成人类可读文本（1024 进制，保留 1 位小数）。
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let mut out = String::new();
    if unit == 0 {
        let _ = write!(out, "{bytes} {}", UNITS[0]);
    } else if value >= 100.0 {
        let _ = write!(out, "{value:.0} {}", UNITS[unit]);
    } else {
        let _ = write!(out, "{value:.1} {}", UNITS[unit]);
    }
    out
}


#[cfg(test)]
mod tests;
