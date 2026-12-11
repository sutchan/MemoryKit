//! 配置归一化：把越界值钳制到合法区间并产出警告。
//!
//! 设计原则：任何非法值都不报错中断，而是钳制并告警，
//! 保证用户手改 JSON 写错时程序仍能启动（对应 PRD 的 NFR-05）。

use super::{
    Config, ConfigWarning, ICON_PACK_COUNT, INTERVAL_MAX_SECS, INTERVAL_MIN_SECS, SCHEMA_VERSION,
    THRESHOLD_MAX_PERCENT, THRESHOLD_MIN_PERCENT,
};

/// 最大的工作集阈值（KiB），对应 16 GiB。
const MAX_WORKING_SET_KB: u64 = 16 * 1024 * 1024;

/// 归一化一份配置，返回钳制后的配置与警告列表。
pub(super) fn normalized(mut config: Config) -> (Config, Vec<ConfigWarning>) {
    let mut warnings = Vec::new();

    if config.schema_version > SCHEMA_VERSION {
        warnings.push(ConfigWarning::NewerSchema(config.schema_version));
    }
    config.schema_version = SCHEMA_VERSION;

    if !(INTERVAL_MIN_SECS..=INTERVAL_MAX_SECS).contains(&config.interval_secs) {
        let clamped = config
            .interval_secs
            .clamp(INTERVAL_MIN_SECS, INTERVAL_MAX_SECS);
        warnings.push(ConfigWarning::IntervalClamped(
            config.interval_secs,
            clamped,
        ));
        config.interval_secs = clamped;
    }

    if !(THRESHOLD_MIN_PERCENT..=THRESHOLD_MAX_PERCENT).contains(&config.threshold_percent) {
        let clamped = config
            .threshold_percent
            .clamp(THRESHOLD_MIN_PERCENT, THRESHOLD_MAX_PERCENT);
        warnings.push(ConfigWarning::ThresholdClamped(
            config.threshold_percent,
            clamped,
        ));
        config.threshold_percent = clamped;
    }

    if config.tray_icon_pack >= ICON_PACK_COUNT {
        warnings.push(ConfigWarning::IconPackClamped(config.tray_icon_pack));
        config.tray_icon_pack = 0;
    }

    let language = config.language.trim();
    if !language.is_empty()
        && !language.eq_ignore_ascii_case("auto")
        && crate::i18n::Lang::from_tag(language).is_none()
    {
        warnings.push(ConfigWarning::UnknownLanguage(language.to_string()));
        config.language = "auto".to_string();
    } else if language.eq_ignore_ascii_case("auto") {
        config.language = "auto".to_string();
    } else {
        config.language = language.to_string();
    }

    if config.min_working_set_kb > MAX_WORKING_SET_KB {
        config.min_working_set_kb = MAX_WORKING_SET_KB;
    }

    (config, warnings)
}
