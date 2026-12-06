//! x86Sim version detection and `check --json` reading.
use serde_json::{json, Value};

/// The x86Sim version this nomac build was tested with.
pub const TESTED_X86SIM: &str = "0.11.0";

/// First `1.2.3` style word in `s`. A leading `v` is dropped.
pub fn parse_version(s: &str) -> Option<String> {
    for w in s.split_whitespace() {
        let w = w.trim_start_matches('v');
        let ok = !w.is_empty()
            && w.chars().next().is_some_and(|c| c.is_ascii_digit())
            && w.chars().all(|c| c.is_ascii_digit() || c == '.');
        if ok {
            return Some(w.trim_end_matches('.').to_string());
        }
    }
    None
}

/// (major, minor) of a version string.
pub fn major_minor(v: &str) -> Option<(u32, u32)> {
    let mut it = v.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    Some((a, b))
}

/// True when this x86Sim version has `snapshot --compact` and the schema 1 JSON contract.
pub fn has_compact(v: &str) -> bool {
    major_minor(v).is_some_and(|m| m >= (0, 11))
}

/// One line of a `check --json` answer.
pub struct CheckLine {
    pub name: String,
    pub level: String,
    pub detail: String,
    pub fix: String,
}

/// Read `checks` from the `check --json` object (schema 1).
pub fn check_lines(v: &Value) -> Vec<CheckLine> {
    let g = |c: &Value, k: &str| c.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    v.get("checks")
        .and_then(|c| c.as_array())
        .map(|a| {
            a.iter()
                .map(|c| CheckLine {
                    name: g(c, "name"),
                    level: g(c, "level"),
                    detail: g(c, "detail"),
                    fix: g(c, "fix"),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The command that fixes a missing Apple simulator parts check, or None when the check is fine.
pub fn sdk_fix(lines: &[CheckLine]) -> Option<String> {
    lines
        .iter()
        .find(|l| l.name.contains("simulator parts") && l.level != "ok")
        .map(|_| "x86sim dev setup sdk --xip PATH_TO_Xcode.xip (the Xcode .xip you downloaded from Apple), then run `nomac doctor` again".to_string())
}

/// Runtime build and SDK facts from the check lines.
pub fn facts(lines: &[CheckLine]) -> Value {
    let mut o = json!({});
    for l in lines {
        if l.name.starts_with("Runtime") {
            o["runtime"] = json!(format!("{}: {}", l.name, l.detail));
        }
        if l.name.contains("simulator parts") && l.level == "ok" {
            o["sdk"] = json!(l.detail);
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions() {
        assert_eq!(parse_version("0.11.0\n").as_deref(), Some("0.11.0"));
        assert_eq!(
            parse_version("x86sim v0.8.1 (build 5)").as_deref(),
            Some("0.8.1")
        );
        assert_eq!(parse_version("x86sim: unknown command version"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn compact_needs_0_11() {
        assert!(has_compact("0.11.0"));
        assert!(has_compact("1.0.0"));
        assert!(!has_compact("0.8.1"));
        assert!(!has_compact("0.10.9"));
        assert!(!has_compact("junk"));
    }

    #[test]
    fn finds_the_sdk_fix() {
        let bad = json!({"checks":[{"name":"Processor","level":"ok","detail":"x"},{"name":"Apple's simulator parts","level":"fail","detail":"not set up"}]});
        assert!(sdk_fix(&check_lines(&bad))
            .unwrap()
            .contains("dev setup sdk --xip"));
        let good = json!({"checks":[{"name":"Apple's simulator parts","level":"ok","detail":"CoreSimulator 1171.7 from Xcode.xip"}]});
        assert!(sdk_fix(&check_lines(&good)).is_none());
        assert_eq!(
            facts(&check_lines(&good))["sdk"],
            "CoreSimulator 1171.7 from Xcode.xip"
        );
    }
}
