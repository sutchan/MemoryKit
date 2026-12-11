use super::*;

#[test]
fn defaults_are_valid() {
    let (config, warnings) = Config::default().normalized();
    assert!(warnings.is_empty(), "默认配置不应产生警告：{warnings:?}");
    assert_eq!(config.threshold_percent, 20);
    assert_eq!(config.interval_secs, 15);
    assert!(config.exclusions.is_match("explorer.exe"));
}

#[test]
fn clamps_interval_below_minimum() {
    let config = Config {
        interval_secs: 1,
        ..Default::default()
    };
    let (config, warnings) = config.normalized();
    assert_eq!(config.interval_secs, INTERVAL_MIN_SECS);
    assert_eq!(
        warnings,
        vec![ConfigWarning::IntervalClamped(1, INTERVAL_MIN_SECS)]
    );
}

#[test]
fn clamps_threshold_and_icon_pack() {
    let config = Config {
        threshold_percent: 100,
        tray_icon_pack: 9,
        ..Default::default()
    };
    let (config, warnings) = config.normalized();
    assert_eq!(config.threshold_percent, THRESHOLD_MAX_PERCENT);
    assert_eq!(config.tray_icon_pack, 0);
    assert_eq!(warnings.len(), 2);
}

#[test]
fn unknown_language_falls_back_to_auto() {
    let config = Config {
        language: "tlh".into(),
        ..Default::default()
    };
    let (config, warnings) = config.normalized();
    assert_eq!(config.language, "auto");
    assert_eq!(warnings.len(), 1);
}

#[test]
fn round_trip_through_disk() {
    let dir = std::env::temp_dir().join(format!("memorykit-cfg-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");

    let config = Config {
        threshold_percent: 55,
        exclusions: ExclusionRules::parse("a.exe|b.exe"),
        ..Default::default()
    };
    config.save(&path).unwrap();

    let (loaded, warnings) = Config::load(&path).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(loaded.threshold_percent, 55);
    assert_eq!(loaded.exclusions.len(), 2);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_yields_default() {
    let path = std::env::temp_dir().join("memorykit-does-not-exist/config.json");
    let (config, warnings) = Config::load(&path).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(config, Config::default());
}

#[test]
fn legacy_string_field_deserializes() {
    let json = r#"{"exclusions":"|x.exe|y.exe|","interval_secs":1}"#;
    let config: Config = serde_json::from_str(json).unwrap();
    let (config, warnings) = config.normalized();
    assert_eq!(config.exclusions.len(), 2);
    assert_eq!(config.interval_secs, 3);
    assert_eq!(warnings.len(), 1);
}
