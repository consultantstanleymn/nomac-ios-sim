//! `nomac device ACTION ...`: device services (deep link, location, permissions, appearance,
//! locale, keychain). Each action maps to one x86Sim command. A non-zero exit is an error,
//! so a flow stops at a failed setup step.
use crate::fail::*;
use crate::runner::Runner;
use serde_json::json;

pub const ACTIONS: &str = "open URL | location LAT,LON | location clear | privacy grant|revoke|reset SERVICE [BUNDLEID] | appearance light|dark | locale LANG [REGION] | keychain-reset";

/// The x86Sim argv for a device action, or a usage error.
pub fn device_argv(args: &[String]) -> Result<Vec<String>, Fail> {
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let usage = || Fail::usage(format!("device needs an action: {}", ACTIONS));
    let v: Vec<&str> = match a.as_slice() {
        ["open", url] => vec!["open", url],
        ["location", "clear"] => vec!["location", "clear"],
        ["location", ll] if ll.contains(',') => vec!["location", "set", ll],
        ["privacy", op, svc] if ["grant", "revoke", "reset"].contains(op) => {
            vec!["privacy", op, svc]
        }
        ["privacy", op, svc, bundle] if ["grant", "revoke", "reset"].contains(op) => {
            vec!["privacy", op, svc, bundle]
        }
        ["appearance", m] if *m == "light" || *m == "dark" => vec!["ui", "appearance", m],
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
    let o = r.x86sim(&refs, 120)?;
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
        d["note"] = json!("apps read the new language at their next start: relaunch the app with `nomac run BUNDLEID`");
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
}
