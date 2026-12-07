use nomac::args::{take_flag, take_val};
use nomac::fail::*;
use nomac::look::*;
use nomac::runner::*;
use nomac::ver::*;
use serde_json::{json, Value};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HELP: &str = concat!("nomac ", env!("CARGO_PKG_VERSION"), ": agent CLI for the x86Sim iOS simulator on Linux

usage: nomac [--text] <command> [args]

  up [--force] [--timeout S]  start the device and wait until it answers (refuses when memory is short)
  down                        stop the device
  status                      load, memory, device state, app in front
  doctor                      check the setup, print the next fix
  settle [--max-load N] [--timeout S]   wait until the machine is quiet
  run TARGET [--bundle ID] [--start] [--timeout S] install (if a .app path), launch, bring to front, wait until ready
  look [--all] [--hints] [--limit N]   compact screen: app elements only, rev (change signature), changed
  do VERB ARGS... [--verify] [--unsafe] [--timeout S]
                              verbs: tap, long-press, type, fill, drag, scroll, scroll-to, swipe,
                              set-value, key, press, open, app, home, lock, openurl, terminate
  expect TARGET [--timeout S] [--contains T] ...   assert on screen (exit 1 when false)
  shot [OUT.png] [--raw] [--allow-private]   clean screenshot; blocked if a denied name is in the
                              accessibility text (not pixels), checked before and after the picture
  build DIR [--entitlements F] [--mlkit link|exclude] [--timeout S]  patch, build for the simulator, check SDK 27
  build --patches             list the patches, their status and why
  test FLOW [--junit OUT.xml] run a flow file (one nomac command per line), stop at the first failure
  mcp                         MCP server on stdio (tools: status, run, look, do, expect, shot, settle, sdk, device)
  device ACTION ARGS...       open URL, location LAT,LON, privacy grant|revoke|reset SERVICE [BUNDLEID],
                              appearance light|dark, locale LANG [REGION], keychain-reset
  metro DIR [--timeout S] | metro --stop   start or stop Metro for an Expo / React Native app,
                              bound to 127.0.0.1:8081 only
  sdk PATH                    SDK and minimum OS recorded in a built binary or .app
  x86sim ARGS...              pass through to x86sim (refuses screenshot and recordVideo: use shot)

Output: one JSON object {ok,data|error,ms}. Exit: 0 ok, 1 assertion, 2 usage, 3 device busy, 4 timeout, 5 setup.
Env: NOMAC_USER (default iossim, '-' for none), NOMAC_X86SIM_DIR, NOMAC_PHONE (default work), NOMAC_DENY (comma list).
");

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn num(args: &mut Vec<String>, name: &str, default: u64) -> Result<u64, Fail> {
    match take_val(args, name) {
        None => Ok(default),
        Some(v) => v
            .parse()
            .map_err(|_| Fail::usage(format!("{} needs a number", name))),
    }
}

fn load1() -> f64 {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok()))
        .unwrap_or(0.0)
}

fn meminfo_mb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with(key)).and_then(|l| {
                l.split_whitespace()
                    .nth(1)
                    .and_then(|v| v.parse::<u64>().ok())
            })
        })
        .map(|kb| kb / 1024)
        .unwrap_or(0)
}

fn cache_file(name: &str) -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let d = std::path::Path::new(&home).join(".cache/nomac");
    let _ = std::fs::create_dir_all(&d);
    d.join(name)
}

fn trim(s: &str, n: usize) -> String {
    let t = s.trim();
    if t.chars().count() <= n {
        t.to_string()
    } else {
        format!("{}...", t.chars().take(n).collect::<String>())
    }
}

fn deny_list() -> Vec<String> {
    let mut v: Vec<String> = std::env::var("NOMAC_DENY")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    let home = std::env::var("HOME").unwrap_or_default();
    if let Ok(t) = std::fs::read_to_string(format!("{}/.config/nomac/deny.txt", home)) {
        v.extend(t.lines().map(|l| l.trim().to_string()));
    }
    v.retain(|s| !s.is_empty() && !s.starts_with('#'));
    v
}

fn cmd_settle(args: &mut Vec<String>) -> R {
    let max: f64 = take_val(args, "--max-load")
        .and_then(|v| v.parse().ok())
        .unwrap_or(6.0);
    let secs = num(args, "--timeout", 300)?;
    let t0 = Instant::now();
    loop {
        let l = load1();
        if l <= max {
            return Ok(json!({"load": l, "waited_s": t0.elapsed().as_secs()}));
        }
        if t0.elapsed() >= Duration::from_secs(secs) {
            return Err(
                Fail::timeout(format!("load stayed at {:.1}, above {}", l, max)).hint(
                    "an AOT rebuild or a build may be running; check `top` or raise --max-load",
                ),
            );
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

fn cmd_look(r: &Runner, args: &mut Vec<String>) -> Result<(Value, Option<String>), Fail> {
    let all = take_flag(args, "--all");
    let hints = take_flag(args, "--hints");
    let limit = num(args, "--limit", 60)? as usize;
    let secs = num(args, "--timeout", 90)?;
    let snap = r.snapshot(secs)?;
    let mut c = compact_h(&snap, all, limit, hints);
    let f = cache_file(&format!("rev-{}", r.phone));
    let prev = std::fs::read_to_string(&f).unwrap_or_default();
    let rev = c["rev"].as_str().unwrap_or("").to_string();
    c["changed"] = json!(prev.trim() != rev);
    let _ = std::fs::write(&f, &rev);
    let text = to_text(&c);
    Ok((c, Some(text)))
}

fn cmd_up(r: &Runner, args: &mut Vec<String>) -> R {
    let force = take_flag(args, "--force");
    let secs = num(args, "--timeout", 600)?;
    match r.snapshot(60) {
        Ok(_) => return Ok(json!({"already": true, "phone": r.phone})),
        Err(e) if e.code != "device_off" && e.code != "device" => return Err(e),
        Err(_) => {}
    }
    let mem = meminfo_mb("MemAvailable:");
    if mem < 4500 && !force {
        return Err(Fail::new(
            "memory",
            EXIT_BUSY,
            format!("only {} MB available; a phone needs 4 to 5 GB", mem),
        )
        .hint("close other work first, or pass --force"));
    }
    let t0 = Instant::now();
    let o = r.sim("start", secs)?;
    if o.code != 0 {
        return Err(
            Fail::new("start", 1, trim(&format!("{}{}", o.stdout, o.stderr), 300))
                .hint("run `nomac doctor`"),
        );
    }
    loop {
        if r.snapshot(60).is_ok() {
            return Ok(
                json!({"started": true, "phone": r.phone, "waited_s": t0.elapsed().as_secs()}),
            );
        }
        if t0.elapsed() >= Duration::from_secs(secs) {
            return Err(Fail::timeout(format!(
                "{} did not answer within {}s of starting",
                r.phone, secs
            ))
            .hint("a first boot is CPU heavy; run `nomac settle`"));
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

fn cmd_down(r: &Runner) -> R {
    let o = r.sim("stop", 120)?;
    if o.code != 0 {
        return Err(Fail::new(
            "stop",
            1,
            trim(&format!("{}{}", o.stdout, o.stderr), 300),
        ));
    }
    Ok(json!({"stopped": true, "phone": r.phone}))
}

fn cmd_status(r: &Runner) -> R {
    let mut d =
        json!({"load": load1(), "mem_available_mb": meminfo_mb("MemAvailable:"), "phone": r.phone});
    match r.snapshot(60) {
        Ok(s) => {
            let c = compact(&s, false, 0);
            d["device"] = json!("responding");
            d["front"] = c["app"].clone();
            d["elements"] = c["count"].clone();
            d["busy"] = c["busy"].clone();
        }
        Err(e) => {
            d["device"] = json!(if e.code == "device_off" {
                "off"
            } else {
                "unresponsive"
            });
            d["detail"] = json!(e.msg);
            if let Some(h) = e.hint {
                d["hint"] = json!(h);
            }
        }
    }
    Ok(d)
}

fn cmd_doctor(r: &Runner) -> R {
    let mut checks: Vec<Value> = vec![];
    let mut warn: Option<String> = None;
    let mut info = json!({});
    let mut add = |name: &str, ok: bool, detail: String| {
        checks.push(json!({"name": name, "ok": ok, "detail": detail}))
    };
    add(
        "runner",
        true,
        format!("user={:?} dir={} phone={}", r.user, r.dir, r.phone),
    );
    let dev = r.x86sim(&["device", "list"], 60)?;
    add(
        "x86sim",
        dev.code == 0,
        trim(&format!("{}{}", dev.stdout, dev.stderr), 300),
    );
    let l = load1();
    add(
        "load",
        l < 8.0,
        format!("{:.1} (heavy steps need under 6; run `nomac settle`)", l),
    );
    let m = meminfo_mb("MemAvailable:");
    add(
        "memory",
        m >= 5000,
        format!("{} MB available (a phone uses 4 to 5 GB)", m),
    );
    let ver = r.version();
    match &ver {
        Some(v) if v == TESTED_X86SIM => add(
            "x86sim_version",
            true,
            format!("{} (the version nomac was tested with)", v),
        ),
        Some(v) => {
            add(
                "x86sim_version",
                true,
                format!(
                    "{} (WARNING: nomac was tested with {}; it may still work)",
                    v, TESTED_X86SIM
                ),
            );
            warn = Some(format!(
                "x86Sim {} differs from the tested {}",
                v, TESTED_X86SIM
            ));
        }
        None => {
            add(
                "x86sim_version",
                true,
                format!(
                    "unknown (WARNING: no VERSION file found; nomac was tested with {})",
                    TESTED_X86SIM
                ),
            );
            warn = Some("x86Sim version unknown".to_string());
        }
    }
    if ver.as_deref().map(has_compact).unwrap_or(true) {
        // `check --json` exits 1 when something fails, so read the JSON and not the exit code.
        if let Ok(c) = r.x86sim(&["check", "--json"], 180) {
            if let Some(j) = parse_json(&c.stdout) {
                let lines = check_lines(&j);
                for l in lines.iter().filter(|l| l.level == "fail") {
                    add(
                        &l.name,
                        false,
                        format!("{} {}", l.detail, l.fix).trim().to_string(),
                    );
                }
                if let Some(fix) = sdk_fix(&lines) {
                    add(
                        "sdk",
                        false,
                        format!("Apple's simulator parts are missing. Fix: {}", fix),
                    );
                }
                info = facts(&lines);
            }
        }
    }
    if ver.as_deref().is_some_and(|v| has_0_12_fixes(Some(v))) {
        if let Ok(st) = r.x86sim(&["dev", "status"], 120) {
            if let Some(fix) = dev_builds_fix(&format!("{}{}", st.stdout, st.stderr)) {
                add(
                    "dev_builds",
                    false,
                    format!("simulator builds are not ready. Fix: {}", fix),
                );
            }
        }
    }
    if let Some(f) = info.get("aot_fix").and_then(|v| v.as_str()) {
        // Not a failure: phones boot without the image, only slowly.
        add(
            "aot",
            true,
            format!("no AOT image, so boots are slow. {}", f),
        );
    }
    match r.snapshot(60) {
        Ok(s) => add(
            "device",
            true,
            format!("responding, front {}", compact(&s, false, 0)["app"]),
        ),
        Err(e) => add(
            "device",
            false,
            format!("{} ({})", e.msg, e.hint.unwrap_or_default()),
        ),
    }
    let bad: Vec<&Value> = checks.iter().filter(|c| c["ok"] == json!(false)).collect();
    let next = if bad.is_empty() {
        "all good".to_string()
    } else {
        format!("fix first: {}", bad[0]["name"].as_str().unwrap_or(""))
    };
    let mut d = json!({"checks": checks, "next": next, "x86sim": {"version": ver, "tested": TESTED_X86SIM}});
    if let Some(w) = warn {
        d["warning"] = json!(w);
    }
    for k in ["runtime", "sdk"] {
        if let Some(v) = info.get(k) {
            d["x86sim"][k] = v.clone();
        }
    }
    Ok(d)
}

fn cmd_do(r: &Runner, args: &mut Vec<String>) -> R {
    let verify = take_flag(args, "--verify");
    let safe = !take_flag(args, "--unsafe");
    let secs = num(args, "--timeout", 120)?;
    let mut words: Vec<String> = if args.len() == 1 {
        split_words(&args[0])
    } else {
        args.clone()
    };
    if words.is_empty() {
        return Err(Fail::usage(
            "do needs a verb, for example: nomac do tap \"Sign in\"",
        ));
    }
    let verb = words[0].clone();
    const OK: [&str; 17] = [
        "tap",
        "long-press",
        "type",
        "fill",
        "drag",
        "scroll",
        "scroll-to",
        "swipe",
        "set-value",
        "key",
        "press",
        "open",
        "app",
        "home",
        "lock",
        "openurl",
        "terminate",
    ];
    if !OK.contains(&verb.as_str()) {
        return Err(Fail::usage(format!("unknown verb '{}'", verb))
            .hint(format!("allowed: {}", OK.join(", "))));
    }
    if (verb == "tap" || verb == "long-press") && !words.iter().any(|w| w == "--after") {
        words.push("--after".into());
        words.push("none".into());
    }
    // Safe mode: if the call times out, do not repeat it blind. A tap that timed out may have landed.
    // Compare the screen signature: changed means it landed. Only a verb that is safe to repeat is
    // tried once more, and only when both signatures are known and equal.
    let before = if verify || safe {
        rev_now(r).ok()
    } else {
        None
    };
    let refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();
    let mut attempts = 1;
    let mut recovered = false;
    let o = loop {
        match r.x86sim(&refs, secs) {
            Ok(o) if o.code == 0 => break o,
            Ok(o) => {
                return Err(Fail::new(
                    "action",
                    1,
                    trim(&format!("{}{}", o.stdout, o.stderr), 400),
                )
                .hint("check the target with `nomac look`"));
            }
            Err(e) if e.code == "timeout" && safe && attempts < 2 => {
                std::thread::sleep(Duration::from_secs(3));
                let after = rev_now(r).ok();
                match retry_choice(&verb, before.as_deref(), after.as_deref()) {
                    Retry::Landed => {
                        recovered = true;
                        break nomac::runner::Out {
                            code: 0,
                            stdout: "timed out, but the screen changed: the action landed".into(),
                            stderr: String::new(),
                        };
                    }
                    Retry::Again => attempts += 1,
                    Retry::Stop(why) => {
                        return Err(e.hint(format!(
                            "not repeated: {}; run `nomac look` before you act again",
                            why
                        )))
                    }
                }
            }
            Err(e) => return Err(e),
        }
    };
    let mut d = json!({"verb": verb, "output": trim(&o.stdout, 400), "attempts": attempts});
    if recovered {
        d["recovered"] = json!(true);
    }
    if verify {
        let a = rev_now(r)?;
        d["changed"] = json!(Some(&a) != before.as_ref());
        d["rev"] = json!(a);
    }
    Ok(d)
}

/// Verbs that do no harm when they run twice. `type`, `fill`, `set-value`, `key`, `press`,
/// `open` and `openurl` can act twice (text typed twice, a form sent twice), so they are not here.
const REPEATABLE: [&str; 10] = [
    "tap",
    "long-press",
    "scroll",
    "scroll-to",
    "swipe",
    "drag",
    "home",
    "app",
    "lock",
    "terminate",
];

#[derive(Debug, PartialEq)]
enum Retry {
    Landed,
    Again,
    Stop(&'static str),
}

/// What to do after a timed-out action, from the screen signature before and after it.
fn retry_choice(verb: &str, before: Option<&str>, after: Option<&str>) -> Retry {
    match (before, after) {
        (Some(b), Some(a)) if b != a => Retry::Landed,
        (Some(_), Some(_)) if REPEATABLE.contains(&verb) => Retry::Again,
        (Some(_), Some(_)) => Retry::Stop("this verb can act twice"),
        _ => Retry::Stop("the screen could not be read, so nomac cannot tell if the action landed"),
    }
}

fn rev_now(r: &Runner) -> Result<String, Fail> {
    let s = r.snapshot(90)?;
    Ok(compact(&s, false, 0)["rev"]
        .as_str()
        .unwrap_or("")
        .to_string())
}

fn cmd_expect(r: &Runner, args: &mut [String]) -> R {
    if args.is_empty() {
        return Err(Fail::usage(
            "expect needs a target, for example: nomac expect \"text:Welcome\"",
        ));
    }
    let t = args
        .iter()
        .position(|a| a == "--timeout")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(10)
        .saturating_add(60);
    let mut full = vec!["expect".to_string()];
    full.extend(args.iter().cloned());
    let refs: Vec<&str> = full.iter().map(|s| s.as_str()).collect();
    let o = r.x86sim(&refs, t)?;
    let text = trim(&format!("{}{}", o.stdout, o.stderr), 500);
    match o.code {
        0 => {
            Ok(json!({"passed": true, "output": trim(o.stdout.lines().next().unwrap_or(""), 200)}))
        }
        1 => Err(Fail::assert(text).hint("run `nomac look` to see what is on screen")),
        _ => Err(Fail::new("device", EXIT_BUSY, text)),
    }
}

/// The accessibility text of the screen (labels, values and ids). This is not the pixels.
fn screen_text(r: &Runner) -> Result<String, Fail> {
    let s = r.snapshot(90)?;
    let mut text = String::new();
    for e in s["elements"].as_array().unwrap_or(&vec![]) {
        for k in ["label", "value", "id"] {
            if let Some(v) = e[k].as_str() {
                text.push_str(v);
                text.push('\n');
            }
        }
    }
    Ok(text)
}

/// Fail when a denied name is in the accessibility text of the screen.
fn deny_check(r: &Runner, deny: &[String]) -> Result<(), Fail> {
    let hits = deny_hits(&screen_text(r)?, deny);
    if hits.is_empty() {
        return Ok(());
    }
    Err(Fail::new(
        "redact",
        1,
        format!("screen shows denied names: {}", hits.join(", ")),
    )
    .hint("change the screen, or pass --allow-private for a private copy (the check reads accessibility text only, not pixels)"))
}

fn cmd_shot(r: &Runner, args: &mut Vec<String>) -> R {
    let raw = take_flag(args, "--raw");
    let allow = take_flag(args, "--allow-private");
    let out = args
        .first()
        .cloned()
        .unwrap_or_else(|| format!("./nomac-{}.png", now_ms() / 1000));
    if out.starts_with('-') {
        return Err(Fail::usage(format!("unknown option '{}'", out)));
    }
    let deny = deny_list();
    let check = !deny.is_empty() && !allow;
    if check {
        deny_check(r, &deny)?;
    }
    if !raw {
        let _ = r.x86sim(
            &[
                "status_bar",
                "override",
                "--time",
                "9:41",
                "--wifiBars",
                "3",
                "--cellularBars",
                "4",
                "--operatorName",
                "",
                "--batteryState",
                "charged",
                "--batteryLevel",
                "100",
            ],
            60,
        );
    }
    let dir = r.temp_dir()?;
    let res = shot_into(r, &dir);
    r.remove_temp_dir(&dir);
    let bytes = res?;
    // The screen can change while the picture is taken: check again before the file is saved.
    if check {
        deny_check(r, &deny)?;
    }
    std::fs::write(&out, &bytes)
        .map_err(|e| Fail::new("io", 1, format!("cannot write {}: {}", out, e)))?;
    Ok(json!({"path": out, "bytes": bytes.len()}))
}

fn shot_into(r: &Runner, dir: &str) -> Result<Vec<u8>, Fail> {
    let tmp = format!("{}/shot.png", dir);
    let o = r.x86sim(&["screenshot", &tmp], 120)?;
    if o.code != 0 {
        return Err(Fail::new("device", EXIT_BUSY, trim(&o.stderr, 300))
            .hint("run `nomac settle`, then retry"));
    }
    let bytes = r.take_file(&tmp)?;
    if bytes.len() < 100 {
        return Err(Fail::new("device", EXIT_BUSY, "screenshot is empty"));
    }
    Ok(bytes)
}

fn user_apps(r: &Runner) -> Result<Vec<String>, Fail> {
    let new = r.version().map(|v| has_compact(&v)).unwrap_or(false);
    let o = if new {
        r.x86sim(&["listapps", "--json"], 90)?
    } else {
        r.x86sim(&["listapps"], 90)?
    };
    Ok(parse_user_apps(&o.stdout))
}

fn cmd_run(r: &Runner, args: &mut Vec<String>) -> R {
    let bundle_flag = take_val(args, "--bundle");
    let secs = num(args, "--timeout", 300)?;
    let start = take_flag(args, "--start");
    let target = args
        .first()
        .cloned()
        .ok_or_else(|| Fail::usage("run needs an .app path or a bundle id"))?;
    if start {
        cmd_up(r, &mut vec![])?;
    }
    let t0 = Instant::now();
    if target.starts_with('-') {
        return Err(Fail::usage(format!("unknown option '{}'", target)));
    }
    let is_path = target.ends_with(".app") || std::path::Path::new(&target).exists();
    let mut installed = false;
    #[allow(clippy::needless_late_init)]
    let bundle;
    if is_path {
        let before = user_apps(r)?;
        let mut path = target.clone();
        // NOMAC_TEST_INBOX: test hook, copy through the inbox even without a sandbox user.
        let hook = std::env::var_os("NOMAC_TEST_INBOX").is_some();
        if (r.user.is_some() || hook) && !std::path::Path::new(&path).starts_with(&r.home) {
            path = r.copy_to_inbox(&path)?;
        } else if r.user.is_none() {
            check_app_dir(&path)?;
        }
        let o = r.x86sim(&["install", &path], secs)?;
        if o.code != 0 {
            return Err(Fail::new(
                "install",
                1,
                trim(&format!("{}{}", o.stdout, o.stderr), 400),
            ));
        }
        installed = true;
        let after = user_apps(r)?;
        let new: Vec<&String> = after.iter().filter(|a| !before.contains(a)).collect();
        bundle = match (&bundle_flag, new.len()) {
            (Some(b), _) => b.clone(),
            (None, 1) => new[0].clone(),
            _ => {
                return Err(Fail::usage(
                    "cannot tell the bundle id (reinstall or several new apps)",
                )
                .hint("pass --bundle ID"))
            }
        };
    } else {
        bundle = bundle_flag.unwrap_or(target);
    }
    let _ = r.x86sim(&["terminate", &bundle], 60);
    let l = r.x86sim(&["launch", &bundle], 90);
    if let Err(e) = &l {
        if e.code != "timeout" {
            return Err(Fail::new("launch", 1, e.msg.clone()));
        }
    }
    let mut fronted = false;
    let mut last_try = t0;
    loop {
        if let Ok(s) = r.snapshot(60) {
            let c = compact(&s, false, 0);
            if c["app"].as_str() == Some(bundle.as_str()) && c["count"].as_u64().unwrap_or(0) > 0 {
                return Ok(
                    json!({"bundle": bundle, "installed": installed, "ready": true, "elements": c["count"], "waited_s": t0.elapsed().as_secs()}),
                );
            }
            if !fronted && t0.elapsed() > Duration::from_secs(10) {
                let _ = r.x86sim(&["app", &bundle], 60);
                fronted = true;
                last_try = Instant::now();
            } else if fronted && last_try.elapsed() > Duration::from_secs(30) {
                // SpringBoard can restart after a language change and take the app with it. Then the one
                // request above is lost, and nothing starts the app again (measured: 1 hang in 30 relaunches).
                if let Ok(st) = r.x86sim(&["app-state", &bundle], 30) {
                    if needs_relaunch(&format!("{}{}", st.stdout, st.stderr)) {
                        let _ = r.x86sim(&["launch", &bundle], 90);
                        let _ = r.x86sim(&["app", &bundle], 60);
                    }
                }
                last_try = Instant::now();
            }
        }
        if t0.elapsed() >= Duration::from_secs(secs) {
            return Err(Fail::timeout(format!(
                "{} did not show elements within {}s",
                bundle, secs
            ))
            .hint(
                "run `nomac settle`, then `nomac look`; check `x86sim logs BUNDLEID` for a crash",
            ));
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// True when `x86sim app-state` says the app is installed and not running.
fn needs_relaunch(app_state: &str) -> bool {
    app_state.contains("not running")
}

fn cmd_sdk(r: &Runner, args: &mut [String]) -> R {
    let p = args
        .first()
        .cloned()
        .ok_or_else(|| Fail::usage("sdk needs a path to a binary or .app"))?;
    let script = r#"p="$1"; [ -d "$p" ] && p="$p/$(basename "$p" .app)"
O=$(ls "$HOME"/.local/share/x86sim-dev/toolchains/*/usr/bin/llvm-objdump 2>/dev/null | head -1)
[ -x "$O" ] || { echo "no llvm-objdump" >&2; exit 9; }
"$O" --macho --private-headers "$p""#;
    let o = r.shell(script, &[&p], 60)?;
    if o.code != 0 {
        return Err(Fail::setup(trim(&o.stderr, 300)).hint(
            "the path must be readable by the sandbox user, for example under /home/iossim",
        ));
    }
    match parse_build_version(&o.stdout) {
        Some((plat, sdk, minos)) => Ok(json!({"platform": plat, "sdk": sdk, "minos": minos})),
        None => Err(Fail::new("parse", 1, "no LC_BUILD_VERSION found")),
    }
}

fn trace(argv: &[String], ok: bool, code: &str, ms: u64) {
    nomac::trace::write(
        &cache_file("trace.jsonl"),
        argv,
        ok,
        code,
        now_ms() as u64,
        ms,
    );
}

fn emit(res: Result<(Value, Option<String>), Fail>, text: bool, t0: Instant) -> i32 {
    let ms = t0.elapsed().as_millis() as u64;
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match &res {
        Ok(_) => trace(&argv, true, "ok", ms),
        Err(e) => trace(&argv, false, e.code, ms),
    }
    // Write errors (a closed pipe, for example `nomac help | head -1`) are ignored: no panic.
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    match res {
        Ok((d, t)) => {
            let _ = if text {
                match t {
                    Some(t) => write!(out, "{}", t),
                    None => writeln!(
                        out,
                        "{}",
                        serde_json::to_string_pretty(&d).unwrap_or_default()
                    ),
                }
            } else {
                writeln!(out, "{}", json!({"ok": true, "data": d, "ms": ms}))
            };
            0
        }
        Err(e) => {
            if text {
                let _ = writeln!(
                    std::io::stderr(),
                    "error [{}]: {}{}",
                    e.code,
                    e.msg,
                    e.hint
                        .as_ref()
                        .map(|h| format!("\nhint: {}", h))
                        .unwrap_or_default()
                );
            } else {
                let _ = writeln!(
                    out,
                    "{}",
                    json!({"ok": false, "error": e.to_json(), "ms": ms})
                );
            }
            e.exit
        }
    }
}

fn run() -> Result<(Value, Option<String>), Fail> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    take_flag(&mut args, "--text");
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" || args[0] == "help" {
        return Ok((json!({"help": HELP}), Some(HELP.to_string())));
    }
    let cmd = args.remove(0);
    if cmd == "--version" || cmd == "version" {
        return Ok((
            json!({"version": env!("CARGO_PKG_VERSION")}),
            Some(format!("nomac {}\n", env!("CARGO_PKG_VERSION"))),
        ));
    }
    if cmd == "build" {
        let r = Runner::from_env()?;
        return nomac::build::cmd_build(&r, &mut args).map(|d| (d, None));
    }
    if cmd == "mcp" {
        nomac::extra::cmd_mcp();
    }
    if cmd == "test" {
        return nomac::extra::cmd_test(&mut args).map(|d| (d, None));
    }
    if cmd == "settle" {
        return cmd_settle(&mut args).map(|d| (d, None));
    }
    let r = Runner::from_env()?;
    match cmd.as_str() {
        "status" => cmd_status(&r).map(|d| (d, None)),
        "up" => cmd_up(&r, &mut args).map(|d| (d, None)),
        "down" => cmd_down(&r).map(|d| (d, None)),
        "doctor" => cmd_doctor(&r).map(|d| (d, None)),
        "look" => cmd_look(&r, &mut args),
        "do" => cmd_do(&r, &mut args).map(|d| (d, None)),
        "expect" => cmd_expect(&r, &mut args).map(|d| (d, None)),
        "shot" => cmd_shot(&r, &mut args).map(|d| (d, None)),
        "run" => cmd_run(&r, &mut args).map(|d| (d, None)),
        "sdk" => cmd_sdk(&r, &mut args).map(|d| (d, None)),
        "device" => nomac::device::cmd_device(&r, &mut args).map(|d| (d, None)),
        "metro" => nomac::metro::cmd_metro(&r, &mut args).map(|d| (d, None)),
        "x86sim" => {
            if args
                .first()
                .map(|a| a == "screenshot" || a == "recordVideo")
                == Some(true)
            {
                return Err(Fail::usage(
                    "the x86sim passthrough does not take screenshots: it would skip the NOMAC_DENY check",
                )
                .hint("use `nomac shot OUT.png`"));
            }
            if args.len() >= 2
                && args[0] == "dev"
                && args[1] == "metro"
                && !args.iter().any(|a| a == "--stop")
            {
                return Err(
                    Fail::usage("x86sim dev metro listens on all interfaces (*:8081)")
                        .hint("use `nomac metro DIR`: it binds Metro to 127.0.0.1"),
                );
            }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            let o = r.x86sim(&refs, 300)?;
            Ok((
                json!({"code": o.code, "stdout": o.stdout, "stderr": o.stderr}),
                Some(o.stdout),
            ))
        }
        other => Err(Fail::usage(format!("unknown command '{}'", other)).hint("try `nomac help`")),
    }
}

fn main() {
    let t0 = Instant::now();
    let text = std::env::args().any(|a| a == "--text");
    let code = emit(run(), text, t0);
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    #[test]
    fn relaunch_only_when_the_app_is_not_running() {
        assert!(needs_relaunch(
            "installed, not running\nlast exit: SIGKILL at 2026-12-06 21:57:38"
        ));
        assert!(!needs_relaunch("installed, running (pid 31604)"));
        assert!(!needs_relaunch(""));
    }

    use super::*;

    #[test]
    fn retry_only_when_safe() {
        assert_eq!(retry_choice("tap", Some("a"), Some("b")), Retry::Landed);
        assert_eq!(retry_choice("tap", Some("a"), Some("a")), Retry::Again);
        assert_eq!(retry_choice("swipe", Some("a"), Some("a")), Retry::Again);
        assert!(matches!(
            retry_choice("type", Some("a"), Some("a")),
            Retry::Stop(_)
        ));
        assert!(matches!(
            retry_choice("openurl", Some("a"), Some("a")),
            Retry::Stop(_)
        ));
        assert!(matches!(
            retry_choice("tap", None, Some("a")),
            Retry::Stop(_)
        ));
        assert!(matches!(
            retry_choice("tap", Some("a"), None),
            Retry::Stop(_)
        ));
        assert!(matches!(retry_choice("tap", None, None), Retry::Stop(_)));
    }
}
