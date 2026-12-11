use super::*;

#[test]
fn every_language_has_all_keys() {
    for key_index in 0..Key::COUNT {
        let row = TABLE[key_index];
        assert!(!row.0.is_empty(), "缺少英文文案：index {key_index}");
        assert!(!row.1.is_empty(), "缺少中文文案：index {key_index}");
        assert!(!row.2.is_empty(), "缺少繁体文案：index {key_index}");
    }
}

#[test]
fn parses_language_tags() {
    assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhCn));
    assert_eq!(Lang::from_tag("zh_Hans"), Some(Lang::ZhCn));
    assert_eq!(Lang::from_tag("zh-HK"), Some(Lang::ZhTw));
    assert_eq!(Lang::from_tag("en"), Some(Lang::En));
    assert_eq!(Lang::from_tag("klingon"), None);
}

#[test]
fn resolve_auto_never_panics() {
    let lang = Lang::resolve("auto");
    assert!(Lang::ALL.contains(&lang));
    assert_eq!(Lang::resolve("zh-CN"), Lang::ZhCn);
}

#[test]
fn formats_bytes() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1024), "1.0 KB");
    assert_eq!(format_bytes(1024 * 1024 * 512), "512 MB");
    assert_eq!(format_bytes(1024 * 1024 * 1024 * 16), "16.0 GB");
}

#[test]
fn replaces_placeholders() {
    let text = tf(Lang::En, Key::TrayTooltip, &[("usage", "42")]);
    assert_eq!(text, "MemoryKit – 42% used");
}
