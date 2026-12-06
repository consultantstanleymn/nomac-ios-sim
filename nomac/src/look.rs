//! Compact snapshot, change signature, small text helpers.
use serde_json::{json, Value};

/// FNV-1a 64 bit. Stable across Rust versions, unlike DefaultHasher.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn s<'a>(e: &'a Value, k: &str) -> &'a str {
    e.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

/// Field of an element. A compact snapshot (x86Sim 0.11) keeps app, pid, window and layer only
/// on elements that differ from the common value at the top, so fall back to the top value.
fn eff<'a>(e: &'a Value, snap: &'a Value, k: &str) -> &'a str {
    match s(e, k) {
        "" => s(snap, k),
        v => v,
    }
}

fn frame(e: &Value) -> [i64; 4] {
    let mut f = [0i64; 4];
    if let Some(a) = e.get("frame").and_then(|v| v.as_array()) {
        for (i, v) in a.iter().take(4).enumerate() {
            f[i] = v.as_f64().unwrap_or(0.0).round() as i64;
        }
    }
    f
}

/// Signature of the element list: ref, role, label, value and frame (rounded).
pub fn rev(elements: &[Value]) -> String {
    let mut buf = String::new();
    for e in elements {
        let f = frame(e);
        buf.push_str(&format!(
            "{}|{}|{}|{}|{},{},{},{}\n",
            s(e, "ref"),
            s(e, "role"),
            s(e, "label"),
            s(e, "value"),
            f[0],
            f[1],
            f[2],
            f[3]
        ));
    }
    format!("{:016x}", fnv1a(buf.as_bytes()))
}

/// Keep what an agent needs. Drop keyboard keys unless `all`. Hoist the app name.
pub fn compact(snap: &Value, all: bool, limit: usize) -> Value {
    compact_h(snap, all, limit, false)
}

/// Same, with `hints` to keep the (long) accessibility hints.
pub fn compact_h(snap: &Value, all: bool, limit: usize, hints: bool) -> Value {
    let empty = vec![];
    let els = snap
        .get("elements")
        .and_then(|v| v.as_array())
        .unwrap_or(&empty);
    let kept: Vec<&Value> = els
        .iter()
        .filter(|e| {
            all || (s(e, "role") != "key"
                && eff(e, snap, "layer") != "status"
                && !(s(e, "label").is_empty() && s(e, "value").is_empty() && s(e, "id").is_empty()))
        })
        .collect();
    let total = kept.len();
    let rev_all: Vec<Value> = kept.iter().map(|e| (*e).clone()).collect();
    // x86Sim builds that include PR #173 send their own `rev` (schema 1). Use it; hash the elements ourselves for older versions.
    let engine_rev = snap
        .get("rev")
        .and_then(|v| v.as_str())
        .filter(|r| !r.is_empty());
    let signature = engine_rev
        .map(|r| r.to_string())
        .unwrap_or_else(|| rev(&rev_all));
    let out: Vec<Value> = kept
        .iter()
        .take(limit)
        .map(|e| {
            let f = frame(e);
            let mut o = json!({"ref": s(e, "ref"), "role": s(e, "role"), "at": [f[0] + f[2] / 2, f[1] + f[3] / 2]});
            for k in ["label", "value", "hint", "id"] {
                if k == "hint" && !hints {
                    continue;
                }
                let v = s(e, k);
                if !v.is_empty() {
                    o[k] = json!(v);
                }
            }
            o
        })
        .collect();
    let front = snap
        .get("front")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .unwrap_or("");
    // A compact snapshot also carries the most common app at the top; use it when `front` is empty.
    let app = if front.is_empty() {
        s(snap, "app")
    } else {
        front
    };
    json!({
        "app": app,
        "screen": snap.get("screen").cloned().unwrap_or(Value::Null),
        "busy": snap.get("busy").cloned().unwrap_or(Value::Null),
        "count": total,
        "shown": out.len(),
        "rev": signature,
        "rev_source": if engine_rev.is_some() { "x86sim" } else { "nomac" },
        "elements": out,
    })
}

/// One line per element, for --text.
pub fn to_text(c: &Value) -> String {
    let mut t = format!(
        "app {} rev {} ({} of {} elements)\n",
        c["app"].as_str().unwrap_or(""),
        c["rev"].as_str().unwrap_or(""),
        c["shown"],
        c["count"]
    );
    if let Some(a) = c["elements"].as_array() {
        for e in a {
            t.push_str(&format!(
                "@{} {} \"{}\"{} ({},{})\n",
                e["ref"].as_str().unwrap_or("").trim_start_matches('@'),
                e["role"].as_str().unwrap_or(""),
                e["label"].as_str().unwrap_or(""),
                e.get("value")
                    .and_then(|v| v.as_str())
                    .map(|v| format!(" value=\"{}\"", v))
                    .unwrap_or_default(),
                e["at"][0],
                e["at"][1]
            ));
        }
    }
    t
}

/// Split a line like: fill Email="a b" Password=x  into words. Handles single and double quotes.
pub fn split_words(line: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for ch in line.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => {
                quote = Some(ch);
                has = true;
            }
            None if ch.is_whitespace() => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            None => cur.push(ch),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Terms from the deny list that appear in `text` (case-insensitive).
pub fn deny_hits(text: &str, deny: &[String]) -> Vec<String> {
    let low = text.to_lowercase();
    deny.iter()
        .filter(|d| !d.is_empty() && low.contains(&d.to_lowercase()))
        .cloned()
        .collect()
}

/// Read the `sdk` and `minos` values from llvm-objdump LC_BUILD_VERSION output.
pub fn parse_build_version(out: &str) -> Option<(String, String, String)> {
    let mut in_blk = false;
    let (mut plat, mut sdk, mut minos) = (String::new(), String::new(), String::new());
    for l in out.lines() {
        let t = l.trim();
        if t.starts_with("cmd LC_BUILD_VERSION") {
            in_blk = true;
            continue;
        }
        if in_blk {
            if let Some(v) = t.strip_prefix("platform ") {
                plat = v.into();
            } else if let Some(v) = t.strip_prefix("sdk ") {
                sdk = v.into();
            } else if let Some(v) = t.strip_prefix("minos ") {
                minos = v.into();
            } else if t.starts_with("tool ") || t.starts_with("Load command") {
                break;
            }
        }
    }
    if sdk.is_empty() {
        None
    } else {
        Some((plat, sdk, minos))
    }
}

/// Bundle ids of user apps from `listapps` output.
/// 0.11.0 (`listapps --json`): {"schema":1,"apps":{BUNDLE:{"ApplicationType":"User",...}}}. Older: one text line per app.
pub fn parse_user_apps(out: &str) -> Vec<String> {
    if let Some(v) = crate::runner::parse_json(out) {
        if let Some(apps) = v.get("apps").and_then(|a| a.as_object()) {
            return apps
                .iter()
                .filter(|(_, a)| a["ApplicationType"] == "User")
                .map(|(k, _)| k.clone())
                .collect();
        }
    }
    out.lines()
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() >= 2 && t[1] == "User" {
                Some(t[0].to_string())
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap() -> Value {
        json!({"front":["com.x.app"],"screen":[393.0,852.0],"busy":false,"elements":[
          {"ref":"e1","role":"heading","label":"Sign in","frame":[10.4,20.0,100.0,30.0],"oid":"a","pid":1},
          {"ref":"e2","role":"key","label":"q","frame":[0,0,10,10]},
          {"ref":"e3","role":"textfield","label":"Email","value":"you@x.io","frame":[10,60,100,20]},
          {"ref":"e4","role":"group","frame":[0,0,1,1]},
          {"ref":"e5","role":"text","label":"9:41","layer":"status","frame":[0,0,10,10]}
        ]})
    }

    #[test]
    fn compact_drops_keys_and_empty() {
        let c = compact(&snap(), false, 100);
        assert_eq!(c["count"], 2);
        assert_eq!(c["app"], "com.x.app");
        assert_eq!(c["elements"][0]["at"], json!([60, 35]));
        assert!(c["elements"][0].get("oid").is_none());
    }

    #[test]
    fn compact_all_keeps_keys() {
        assert_eq!(compact(&snap(), true, 100)["count"], 5);
    }

    #[test]
    fn hints_only_when_asked() {
        let mut s2 = snap();
        s2["elements"][0]["hint"] = json!("long hint");
        assert!(compact(&s2, false, 9)["elements"][0].get("hint").is_none());
        assert_eq!(
            compact_h(&s2, false, 9, true)["elements"][0]["hint"],
            "long hint"
        );
    }

    #[test]
    fn uses_the_engine_rev_when_present() {
        let mut s2 = snap();
        s2["schema"] = json!(1);
        s2["rev"] = json!("00000000000000ab");
        let c = compact(&s2, false, 9);
        assert_eq!(c["rev"], "00000000000000ab");
        assert_eq!(c["rev_source"], "x86sim");
        assert_eq!(compact(&snap(), false, 9)["rev_source"], "nomac");
    }

    #[test]
    fn limit_caps_shown_not_count() {
        let c = compact(&snap(), false, 1);
        assert_eq!(c["shown"], 1);
        assert_eq!(c["count"], 2);
    }

    #[test]
    fn rev_is_stable_and_changes_with_value() {
        let a = compact(&snap(), false, 100)["rev"].clone();
        let b = compact(&snap(), false, 100)["rev"].clone();
        assert_eq!(a, b);
        let mut s2 = snap();
        s2["elements"][2]["value"] = json!("other");
        assert_ne!(a, compact(&s2, false, 100)["rev"]);
    }

    #[test]
    fn rev_ignores_subpixel_jitter() {
        let mut s2 = snap();
        s2["elements"][0]["frame"] = json!([10.2, 20.1, 100.3, 29.9]);
        assert_eq!(
            compact(&snap(), false, 9)["rev"],
            compact(&s2, false, 9)["rev"]
        );
    }

    const NEW_COMPACT: &str = include_str!("../tests/fixtures/x86sim-0.11.0/snapshot-compact.json");
    const NEW_FULL: &str = include_str!("../tests/fixtures/x86sim-0.11.0/snapshot-full.json");
    const NEW_HOME: &str =
        include_str!("../tests/fixtures/x86sim-0.11.0/snapshot-home-compact.json");

    #[test]
    fn reads_the_0_11_compact_snapshot() {
        let v: Value = serde_json::from_str(NEW_COMPACT).unwrap();
        let c = compact(&v, false, 60);
        assert_eq!(c["app"], "com.apple.mobilecal");
        // Two status bar elements keep their own layer and are dropped; five app elements stay.
        assert_eq!(c["count"], 5);
        assert_eq!(c["elements"][4]["label"], "Continue");
        assert_eq!(c["elements"][4]["at"], json!([196, 788]));
        assert_eq!(c["rev"], "662f0b2fa0351a1d");
        assert_eq!(c["rev_source"], "x86sim");
        assert!(c["elements"][0].get("app").is_none());
    }

    #[test]
    fn compact_and_full_0_11_give_the_same_look() {
        let a: Value = serde_json::from_str(NEW_COMPACT).unwrap();
        let b: Value = serde_json::from_str(&NEW_FULL[NEW_FULL.find('{').unwrap()..]).unwrap();
        assert_eq!(
            compact(&a, false, 60)["elements"],
            compact(&b, false, 60)["elements"]
        );
        assert_eq!(compact(&a, false, 60)["rev"], compact(&b, false, 60)["rev"]);
    }

    #[test]
    fn home_screen_icons_keep_id_and_value() {
        let v: Value = serde_json::from_str(NEW_HOME).unwrap();
        let c = compact(&v, false, 60);
        assert_eq!(c["app"], "com.apple.springboard");
        assert_eq!(c["elements"][0]["id"], "Calendar");
        assert_eq!(c["elements"][0]["role"], "icon");
    }

    #[test]
    fn hoisted_status_layer_is_inherited() {
        let v = json!({"layer":"status","front":["a"],"elements":[{"ref":"e1","role":"text","label":"9:41"}]});
        assert_eq!(compact(&v, false, 9)["count"], 0);
        assert_eq!(compact(&v, true, 9)["count"], 1);
    }

    #[test]
    fn lists_user_apps_in_both_shapes() {
        let j = include_str!("../tests/fixtures/x86sim-0.11.0/listapps.json");
        assert_eq!(parse_user_apps(j), vec!["com.example.Sdk27Proof"]);
        assert_eq!(
            parse_user_apps("com.apple.x  System  X\ncom.example.app  User  Example\n"),
            vec!["com.example.app"]
        );
        assert!(parse_user_apps("").is_empty());
    }

    #[test]
    fn splits_quotes() {
        assert_eq!(
            split_words(r#"fill Email="a b" 'x y'"#),
            vec!["fill", "Email=a b", "x y"]
        );
        assert_eq!(split_words(r#"tap """#), vec!["tap", ""]);
    }

    #[test]
    fn deny_is_case_insensitive() {
        let d = vec!["SecretApp".to_string(), "".to_string()];
        assert_eq!(deny_hits("open secretapp now", &d), vec!["SecretApp"]);
        assert!(deny_hits("nothing", &d).is_empty());
    }

    #[test]
    fn parses_build_version() {
        let o = "Load command 9\n       cmd LC_BUILD_VERSION\n   cmdsize 32\n  platform iossimulator\n       sdk 27.0\n     minos 16.5\n      ntools 1\n      tool lld\n";
        assert_eq!(
            parse_build_version(o),
            Some(("iossimulator".into(), "27.0".into(), "16.5".into()))
        );
        assert_eq!(parse_build_version("nothing"), None);
    }
}
