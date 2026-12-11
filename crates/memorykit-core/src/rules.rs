//! 排除规则：解析与匹配。
//!
//! 兼容旧版 `Reduce Memory` 的书写习惯：用户在输入框里用 `|` 分隔进程名，
//! 例如 `|explorer.exe|chrome.exe|`。本模块同时接受 `,`、`;`、换行与空格分隔，
//! 并支持 `*` 通配符（大小写不敏感）。

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use std::fmt;

/// 进程排除规则集合。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExclusionRules {
    patterns: Vec<String>,
}

impl ExclusionRules {
    /// 从任意可迭代的原始条目构建（自动清理空白、去重、转小写）。
    pub fn new<I, S>(items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut rules = Self::default();
        for item in items {
            for part in split_entries(item.as_ref()) {
                rules.push(part);
            }
        }
        rules
    }

    /// 从旧版风格的单个字符串解析，例如 `"|a.exe|b*.exe|"`。
    pub fn parse(raw: &str) -> Self {
        Self::new([raw])
    }

    /// 规则条数。
    pub fn len(&self) -> usize {
        self.patterns.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.patterns.is_empty()
    }

    /// 规则原文（小写）。
    pub fn patterns(&self) -> &[String] {
        &self.patterns
    }

    /// 是否命中排除规则。
    pub fn is_match(&self, process_name: &str) -> bool {
        let name = process_name.trim().to_ascii_lowercase();
        self.patterns
            .iter()
            .any(|pattern| wildcard_match(pattern, &name))
    }

    /// 追加一条规则（重复则忽略）。
    pub fn push(&mut self, pattern: &str) {
        let normalized = pattern.trim().to_ascii_lowercase();
        if normalized.is_empty() || self.patterns.contains(&normalized) {
            return;
        }
        self.patterns.push(normalized);
    }

    /// 还原成旧版可读格式：`|a.exe|b.exe|`。
    pub fn to_legacy_string(&self) -> String {
        if self.patterns.is_empty() {
            return String::new();
        }
        let body = self.patterns.join("|");
        format!("|{body}|")
    }
}

impl From<Vec<String>> for ExclusionRules {
    fn from(value: Vec<String>) -> Self {
        Self::new(value)
    }
}

fn split_entries(raw: &str) -> impl Iterator<Item = &str> {
    raw.split(['|', ',', ';', '\n', '\r', '\t', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// 简易通配匹配：仅支持 `*` 与 `?`，大小写已统一为小写。
fn wildcard_match(pattern: &str, text: &str) -> bool {
    if !pattern.contains(['*', '?']) {
        return pattern == text;
    }
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

impl Serialize for ExclusionRules {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.patterns.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ExclusionRules {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RulesVisitor;

        impl<'de> Visitor<'de> for RulesVisitor {
            type Value = ExclusionRules;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("字符串或字符串数组形式的进程排除规则")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(ExclusionRules::parse(value))
            }

            fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut rules = ExclusionRules::default();
                while let Some(item) = seq.next_element::<String>()? {
                    for part in split_entries(&item) {
                        rules.push(part);
                    }
                }
                Ok(rules)
            }
        }

        deserializer.deserialize_any(RulesVisitor)
    }
}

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
