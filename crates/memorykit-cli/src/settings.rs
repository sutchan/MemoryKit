//! `config set` 的键值映射。

use memorykit_core::config::{
    Config, INTERVAL_MAX_SECS, INTERVAL_MIN_SECS, THRESHOLD_MAX_PERCENT, THRESHOLD_MIN_PERCENT,
};
use memorykit_core::i18n::Lang;
use memorykit_core::rules::ExclusionRules;

/// 支持的配置键（与 `docs/CLI规范.md` 保持一致）。
pub const KEYS: &[&str] = &[
    "language",
    "start-with-windows",
    "hide-on-start",
    "minimize-to-tray",
    "always-on-top",
    "tray-icon-pack",
    "auto-optimize",
    "threshold-percent",
    "interval-secs",
    "exclusions",
    "include-services",
    "flush-lists",
    "min-working-set-kb",
];

/// 修改一项配置。
pub fn apply(config: &mut Config, key: &str, value: &str) -> Result<(), String> {
    let key = key.trim().to_ascii_lowercase();
    match key.as_str() {
        "language" => {
            let trimmed = value.trim();
            if !trimmed.eq_ignore_ascii_case("auto") && Lang::from_tag(trimmed).is_none() {
                return Err(format!("不支持的语言：{trimmed}"));
            }
            config.language = trimmed.to_string();
        }
        "start-with-windows" => config.start_with_windows = parse_bool(value)?,
        "hide-on-start" => config.hide_on_start = parse_bool(value)?,
        "minimize-to-tray" => config.minimize_to_tray = parse_bool(value)?,
        "always-on-top" => config.always_on_top = parse_bool(value)?,
        "auto-optimize" => config.auto_optimize_enabled = parse_bool(value)?,
        "include-services" => config.include_services = parse_bool(value)?,
        "flush-lists" => config.flush_lists = parse_bool(value)?,
        "tray-icon-pack" => {
            let pack: u8 = parse_number(value)?;
            if pack >= memorykit_core::config::ICON_PACK_COUNT {
                return Err(format!(
                    "图标包取值范围 0..={}",
                    memorykit_core::config::ICON_PACK_COUNT - 1
                ));
            }
            config.tray_icon_pack = pack;
        }
        "threshold-percent" => {
            let percent: u8 = parse_number(value)?;
            if !(THRESHOLD_MIN_PERCENT..=THRESHOLD_MAX_PERCENT).contains(&percent) {
                return Err(format!(
                    "阈值取值范围 {THRESHOLD_MIN_PERCENT}..={THRESHOLD_MAX_PERCENT}"
                ));
            }
            config.threshold_percent = percent;
        }
        "interval-secs" => {
            let seconds: u32 = parse_number(value)?;
            if !(INTERVAL_MIN_SECS..=INTERVAL_MAX_SECS).contains(&seconds) {
                return Err(format!(
                    "间隔取值范围 {INTERVAL_MIN_SECS}..={INTERVAL_MAX_SECS} 秒"
                ));
            }
            config.interval_secs = seconds;
        }
        "exclusions" => config.exclusions = ExclusionRules::parse(value),
        "min-working-set-kb" => config.min_working_set_kb = parse_number(value)?,
        other => return Err(format!("未知配置键：{other}（可用：{}）", KEYS.join(", "))),
    }
    Ok(())
}

/// 以 (键, 值) 列表形式导出配置，供 `config show` 使用。
pub fn describe(config: &Config) -> Vec<(&'static str, String)> {
    vec![
        ("language", config.language.clone()),
        ("start-with-windows", config.start_with_windows.to_string()),
        ("hide-on-start", config.hide_on_start.to_string()),
        ("minimize-to-tray", config.minimize_to_tray.to_string()),
        ("always-on-top", config.always_on_top.to_string()),
        ("tray-icon-pack", config.tray_icon_pack.to_string()),
        ("auto-optimize", config.auto_optimize_enabled.to_string()),
        ("threshold-percent", config.threshold_percent.to_string()),
        ("interval-secs", config.interval_secs.to_string()),
        ("exclusions", config.exclusions.to_legacy_string()),
        ("include-services", config.include_services.to_string()),
        ("flush-lists", config.flush_lists.to_string()),
        ("min-working-set-kb", config.min_working_set_kb.to_string()),
    ]
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        other => Err(format!("需要布尔值（true/false），收到：{other}")),
    }
}

fn parse_number<T: std::str::FromStr>(value: &str) -> Result<T, String> {
    value
        .trim()
        .parse::<T>()
        .map_err(|_| format!("需要数字，收到：{}", value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_interval() {
        let mut config = Config::default();
        apply(&mut config, "interval-secs", "30").unwrap();
        assert_eq!(config.interval_secs, 30);
    }

    #[test]
    fn rejects_out_of_range_interval() {
        let mut config = Config::default();
        assert!(apply(&mut config, "interval-secs", "1").is_err());
        assert!(apply(&mut config, "interval-secs", "100000").is_err());
    }

    #[test]
    fn sets_bool_variants() {
        let mut config = Config::default();
        apply(&mut config, "flush-lists", "yes").unwrap();
        assert!(config.flush_lists);
        apply(&mut config, "flush-lists", "off").unwrap();
        assert!(!config.flush_lists);
    }

    #[test]
    fn sets_exclusions_and_language() {
        let mut config = Config::default();
        apply(&mut config, "exclusions", "|a.exe|b.exe|").unwrap();
        assert_eq!(config.exclusions.len(), 2);
        apply(&mut config, "language", "zh-TW").unwrap();
        assert_eq!(config.language, "zh-TW");
        assert!(apply(&mut config, "language", "klingon").is_err());
    }

    #[test]
    fn rejects_unknown_key() {
        let mut config = Config::default();
        assert!(apply(&mut config, "nope", "1").is_err());
    }

    #[test]
    fn describe_covers_all_keys() {
        let config = Config::default();
        let described = describe(&config);
        assert_eq!(described.len(), KEYS.len());
        for (index, key) in KEYS.iter().enumerate() {
            assert_eq!(described[index].0, *key);
        }
    }
}
