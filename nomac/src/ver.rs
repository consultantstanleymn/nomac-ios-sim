//! x86Sim version detection and `check --json` reading.
use serde_json::{json, Value};

/// The x86Sim version this nomac build was tested with.
pub const TESTED_X86SIM: &str = "0.12.0";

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

/// True when this x86Sim version is at least `min` (major, minor). An unknown version counts as old.
pub fn at_least(v: Option<&str>, min: (u32, u32)) -> bool {
    v.and_then(major_minor).is_some_and(|m| m >= min)
}

/// x86Sim 0.12.0 fixed the `ld` shim for Linux host links, the keychain entitlement default,
/// read-only resource files, ML Kit model code (SQRSHL) and the locale relaunch.
pub fn has_0_12_fixes(v: Option<&str>) -> bool {
    at_least(v, (0, 12))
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

/// Read `x86sim dev status`. When it says `simulator builds: not ready`, return the fix commands
/// from the `update` and `fail` lines (each is followed by a `-> COMMAND` line).
pub fn dev_builds_fix(status: &str) -> Option<String> {
    if !status.contains("simulator builds: not ready") {
        return None;
    }
    let mut fixes: Vec<String> = vec![];
    let mut want = false;
    for l in status.lines() {
        let t = l.trim_start();
        if let Some(c) = t.strip_prefix("-> ") {
            if want && !fixes.iter().any(|f| f == c.trim()) {
                fixes.push(c.trim().to_string());
            }
            want = false;
        } else {
            want = l.starts_with("update") || l.starts_with("fail");
        }
    }
    Some(if fixes.is_empty() {
        "run `x86sim dev status` and follow its `->` lines".to_string()
    } else {
        fixes.join(" ; then ")
    })
}

/// Runtime build and SDK facts from the check lines.
pub fn facts(lines: &[CheckLine]) -> Value {
    let mut o = json!({});
    for l in lines {
        if l.name.starts_with("Runtime") {
            o["runtime"] = json!(format!("{}: {}", l.name, l.detail));
            if l.detail.contains("no AOT image") && !l.fix.is_empty() {
                o["aot_fix"] = json!(l.fix);
            }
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
    fn version_gates() {
        assert!(has_0_12_fixes(Some("0.12.0")));
        assert!(has_0_12_fixes(Some("1.0.0")));
        assert!(!has_0_12_fixes(Some("0.11.0")));
        assert!(!has_0_12_fixes(None));
        assert!(at_least(Some("0.11.3"), (0, 11)));
    }

    #[test]
    fn reads_dev_status() {
        let t = "ok      Swift              Swift 6.4.2\ncheck   Swift compiler     x\n        -> x86sim dev setup swift-frontend\nupdate  xtool              commit a installed, x86Sim pins b\n        -> x86sim dev setup toolchain\nupdate  Tool files         29 from an older install\n        -> x86sim dev setup repair\nmode: full\nsimulator builds: not ready   real devices: not ready\n";
        assert_eq!(
            dev_builds_fix(t).unwrap(),
            "x86sim dev setup toolchain ; then x86sim dev setup repair"
        );
        assert!(dev_builds_fix("simulator builds: ready").is_none());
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
