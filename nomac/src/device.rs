//! `nomac device ACTION ...`: device services (deep link, location, permissions, appearance,
//! locale, keychain). Each action maps to one x86Sim command. A non-zero exit is an error,
//! so a flow stops at a failed setup step.
use crate::fail::*;
use crate::runner::Runner;
use serde_json::json;

pub const ACTIONS: &str = "open URL | location LAT,LON | location clear | privacy grant|revoke|reset SERVICE [BUNDLEID] | appearance light|dark | locale LANG [REGION] | keychain-reset";

fn chars_ok(v: &str, extra: &str) -> bool {
    !v.is_empty()
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// `LAT,LON` with latitude -90 to 90 and longitude -180 to 180.
fn lat_lon_ok(v: &str) -> bool {
    let mut it = v.split(',');
    let (Some(a), Some(b), None) = (it.next(), it.next(), it.next()) else {
        return false;
    };
    let num = |x: &str| {
        x.trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && !x.contains(['e', 'E', 'i', 'n', 'N']))
    };
    matches!((num(a), num(b)), (Some(la), Some(lo)) if (-90.0..=90.0).contains(&la) && (-180.0..=180.0).contains(&lo))
}

/// A URL with a scheme (`name:`), no spaces and no control characters.
fn url_ok(v: &str) -> bool {
    let Some((scheme, rest)) = v.split_once(':') else {
        return false;
    };
    scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && chars_ok(scheme, "+.-")
        && !rest.is_empty()
        && !v.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The x86Sim argv for a device action, or a usage error.
/// x86Sim reads `--` as a plain value, so nomac cannot put `--` before user values. Instead,
/// every value is checked: no leading `-` (a negative latitude is the only exception), and each kind has its own character set.
pub fn device_argv(args: &[String]) -> Result<Vec<String>, Fail> {
    // A negative latitude (`-33.86,151.2`) is the one value that may start with '-': it is all digits.
    let neg_lat = |i: usize, a: &String| i == 1 && args[0] == "location" && lat_lon_ok(a);
    if let Some((_, bad)) = args
        .iter()
        .enumerate()
        .find(|(i, a)| a.starts_with('-') && !neg_lat(*i, a))
    {
        return Err(Fail::usage(format!(
            "device values cannot start with '-': {}",
            bad
        )));
    }
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let usage = || Fail::usage(format!("device needs an action: {}", ACTIONS));
    let bad = |what: &str, v: &str| Fail::usage(format!("bad {}: {}", what, v));
    let svc_ok = |v: &str| chars_ok(v, "-");
    let bundle_ok = |v: &str| chars_ok(v, ".-");
    let locale_ok = |v: &str| chars_ok(v, "_-");
    let v: Vec<&str> = match a.as_slice() {
        ["open", url] if url_ok(url) => vec!["open", url],
        ["open", url] => return Err(bad("URL (it needs a scheme, for example app://path)", url)),
        ["location", "clear"] => vec!["location", "clear"],
        ["location", ll] if lat_lon_ok(ll) => vec!["location", "set", ll],
        ["location", ll] if ll.contains(',') => {
            return Err(bad("location (LAT,LON, -90..90 and -180..180)", ll))
        }
        ["privacy", op, svc] if ["grant", "revoke", "reset"].contains(op) => {
            if !svc_ok(svc) {
                return Err(bad("service", svc));
            }
            vec!["privacy", op, svc]
        }
        ["privacy", op, svc, bundle] if ["grant", "revoke", "reset"].contains(op) => {
            if !svc_ok(svc) {
                return Err(bad("service", svc));
            }
            if !bundle_ok(bundle) {
                return Err(bad("bundle id (letters, digits, . and -)", bundle));
            }
            vec!["privacy", op, svc, bundle]
        }
        ["appearance", m] if *m == "light" || *m == "dark" => vec!["ui", "appearance", m],
        ["locale", l, ..] if !locale_ok(l) => return Err(bad("language ([A-Za-z0-9_-])", l)),
        ["locale", _, r] if !locale_ok(r) => return Err(bad("region ([A-Za-z0-9_-])", r)),
        ["locale", lang] => {
            let region = lang.replace('-', "_");
            return Ok(["locale", "--language", lang, "--locale", &region]
                .iter()
                .map(|s| s.to_string())
                .collect());
        }
        ["locale", lang, region] => vec!["locale", "--language", lang, "--locale", region],
        ["keychain-reset"] => vec!["keychain", "reset"],
        _ => return Err(usage()),
    };
    Ok(v.iter().map(|s| s.to_string()).collect())
}

pub fn cmd_device(r: &Runner, args: &mut [String]) -> R {
    let argv = device_argv(args)?;
    let refs: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();
    // x86Sim 0.12.0 waits up to 120 s for the SpringBoard restart after a locale change; give it more.
    let secs = if argv[0] == "locale" { 300 } else { 120 };
    let o = r.x86sim(&refs, secs)?;
    let out = format!("{}{}", o.stdout, o.stderr);
    let short: String = out.trim().chars().take(300).collect();
    if o.code != 0 {
        return Err(Fail::new("device_action", 1, short)
            .hint("run `nomac doctor`; check the action with `nomac help`"));
    }
    let mut d = json!({"action": args.first(), "x86sim": argv, "output": short});
    if argv[0] == "open" {
        // iOS asks "Open in <app>?" for a custom scheme. Confirm it, as a user would.
        if let Some(r_open) = confirm_ref(&o.stdout) {
            let t = r.x86sim(&["tap", &r_open, "--after", "none"], 60)?;
            d["confirmed"] = json!(t.code == 0);
        }
    }
    if argv[0] == "locale" {
        d["note"] = if crate::ver::has_0_12_fixes(r.version().as_deref()) {
            json!("x86Sim 0.12.0 waits for the SpringBoard restart (about 40 s). The running app is killed with it: relaunch with `nomac run BUNDLEID`, which takes about 20 s")
        } else {
            json!("a language change restarts SpringBoard 7 to 17 s later and the running app is killed with it. Relaunch with `nomac run BUNDLEID` (it starts the app again if the restart took it); that takes about 50 s")
        };
    }
    Ok(d)
}

/// The ref of the "Open" button in a system alert ("Open in <app>?"), from `open URL` output.
pub fn confirm_ref(out: &str) -> Option<String> {
    let mut in_system = false;
    let mut asks = false;
    for l in out.lines() {
        let t = l.trim();
        if t.starts_with("system (") {
            in_system = true;
            continue;
        }
        if t.starts_with("app ") {
            in_system = false;
        }
        if in_system && t.contains("Open in ") {
            asks = true;
        }
        if in_system && asks && t.ends_with(')') && t.contains(" button \"Open\"") {
            return t
                .split_whitespace()
                .next()
                .filter(|w| w.starts_with("@e"))
                .map(|w| w.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn maps_actions() {
        assert_eq!(
            device_argv(&s(&["open", "sample://detail/7"])).unwrap(),
            s(&["open", "sample://detail/7"])
        );
        assert_eq!(
            device_argv(&s(&["location", "37.33,-122.03"])).unwrap(),
            s(&["location", "set", "37.33,-122.03"])
        );
        assert_eq!(
            device_argv(&s(&["privacy", "grant", "location", "com.example.App"])).unwrap(),
            s(&["privacy", "grant", "location", "com.example.App"])
        );
        assert_eq!(
            device_argv(&s(&["appearance", "dark"])).unwrap(),
            s(&["ui", "appearance", "dark"])
        );
        assert_eq!(
            device_argv(&s(&["locale", "fr-CA"])).unwrap(),
            s(&["locale", "--language", "fr-CA", "--locale", "fr_CA"])
        );
        assert_eq!(
            device_argv(&s(&["keychain-reset"])).unwrap(),
            s(&["keychain", "reset"])
        );
    }

    #[test]
    fn finds_the_open_prompt() {
        let out = "opened sample://detail/9\ndevice work · front com.example.App · system overlay on top\nsystem (SBAlertItemWindow) on top:\n@e75 text \"Open in “App”?\" (197,407)\n@e76 button \"Open\" (271,462)\n@e77 button \"Cancel\" (123,462)\napp com.example.App:\n@e7 button \"Open\" (1,2)\n";
        assert_eq!(confirm_ref(out).as_deref(), Some("@e76"));
        assert_eq!(
            confirm_ref("app com.example.App:\n@e7 button \"Open\" (1,2)\n"),
            None
        );
    }

    #[test]
    fn rejects_unknown() {
        assert!(device_argv(&s(&[])).is_err());
        assert!(device_argv(&s(&["appearance", "blue"])).is_err());
        assert!(device_argv(&s(&["privacy", "steal", "location"])).is_err());
        assert!(device_argv(&s(&["location", "nowhere"])).is_err());
    }

    #[test]
    fn rejects_option_like_and_bad_values() {
        for bad in [
            vec!["open", "--phone=x"],
            vec!["open", "no-scheme"],
            vec!["open", "a b:c"],
            vec!["open", "app://x y"],
            vec!["locale", "--help"],
            vec!["locale", "fr;rm"],
            vec!["locale", "fr", "CA$"],
            vec!["location", "91,0"],
            vec!["location", "0,181"],
            vec!["location", "NaN,1"],
            vec!["location", "1e3,1"],
            vec!["location", "1,2,3"],
            vec!["location", "-1,2x"],
            vec!["privacy", "grant", "-x"],
            vec!["privacy", "grant", "location", "com.ex/../App"],
            vec!["privacy", "grant", "loc ation"],
        ] {
            assert!(device_argv(&s(&bad)).is_err(), "{:?}", bad);
        }
        assert!(device_argv(&s(&["location", "37.33,-122.03"])).is_ok());
        assert!(device_argv(&s(&["location", " 0.5,180"])).is_ok());
        assert_eq!(
            device_argv(&s(&["location", "-33.86,151.2"])).unwrap(),
            s(&["location", "set", "-33.86,151.2"])
        );
        assert!(device_argv(&s(&["locale", "fr", "fr_CA"])).is_ok());
        assert!(device_argv(&s(&[
            "open",
            "exp+expo-sample://x/?url=http%3A%2F%2Flocalhost"
        ]))
        .is_ok());
    }
}
