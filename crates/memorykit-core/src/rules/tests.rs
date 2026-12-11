#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_pipe_format() {
        let rules = ExclusionRules::parse("|Explorer.exe|chrome.exe|");
        assert_eq!(rules.len(), 2);
        assert!(rules.is_match("explorer.exe"));
        assert!(rules.is_match("CHROME.EXE"));
        assert!(!rules.is_match("firefox.exe"));
    }

    #[test]
    fn supports_commas_and_whitespace() {
        let rules = ExclusionRules::parse("a.exe, b.exe;c.exe\nd.exe");
        assert_eq!(rules.len(), 4);
        assert!(rules.is_match("d.exe"));
    }

    #[test]
    fn wildcard_matching() {
        let rules = ExclusionRules::parse("*code.exe|msedge*|svc_?.exe");
        assert!(rules.is_match("vscode.exe"));
        assert!(rules.is_match("msedgewebview2.exe"));
        assert!(rules.is_match("svc_a.exe"));
        assert!(!rules.is_match("svc_ab.exe"));
    }

    #[test]
    fn deduplicates_and_round_trips() {
        let rules = ExclusionRules::parse("a.exe|a.exe|A.EXE");
        assert_eq!(rules.len(), 1);
        assert_eq!(rules.to_legacy_string(), "|a.exe|");
    }

    #[test]
    fn deserializes_from_array() {
        let rules: ExclusionRules = serde_json::from_str(r#"["a.exe","b.exe"]"#).unwrap();
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn empty_matches_nothing() {
        let rules = ExclusionRules::default();
        assert!(!rules.is_match("anything.exe"));
        assert_eq!(rules.to_legacy_string(), "");
    }
}
