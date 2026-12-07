//! `nomac test FLOW` and `nomac mcp`. Both call the nomac binary itself, so CLI and MCP never differ.
use crate::fail::*;
use crate::look::split_words;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::process::Command;
use std::time::Instant;

fn self_run(args: &[String]) -> (i32, Value, u128) {
    let exe = std::env::current_exe().unwrap_or_else(|_| "nomac".into());
    let t = Instant::now();
    let o = Command::new(exe).args(args).output();
    match o {
        Ok(o) => {
            let v = serde_json::from_slice(&o.stdout).unwrap_or(json!({"ok": false, "error": {"code": "parse", "message": String::from_utf8_lossy(&o.stdout)}}));
            (o.status.code().unwrap_or(-1), v, t.elapsed().as_millis())
        }
        Err(e) => (
            5,
            json!({"ok": false, "error": {"code": "setup", "message": e.to_string()}}),
            0,
        ),
    }
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Flow file: one nomac command per line. `#` starts a comment. Stops at the first failure.
pub fn cmd_test(args: &mut [String]) -> R {
    let junit = args
        .iter()
        .position(|a| a == "--junit")
        .and_then(|i| args.get(i + 1).cloned());
    let file = args
        .iter()
        .find(|a| !a.starts_with("--") && Some(*a) != junit.as_ref())
        .cloned()
        .ok_or_else(|| Fail::usage("test needs a flow file, for example: nomac test login.flow"))?;
    let text = std::fs::read_to_string(&file)
        .map_err(|e| Fail::usage(format!("cannot read {}: {}", file, e)))?;
    let mut steps = vec![];
    let mut failed: Option<usize> = None;
    let mut junit_warning: Option<String> = None;
    for (n, line) in text.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let words = split_words(l);
        if failed.is_some() {
            steps.push(json!({"line": n + 1, "step": l, "status": "skipped", "ms": 0}));
            continue;
        }
        let (code, v, ms) = self_run(&words);
        if code == 0 {
            steps.push(json!({"line": n + 1, "step": l, "status": "pass", "ms": ms}));
        } else {
            failed = Some(steps.len());
            steps.push(json!({"line": n + 1, "step": l, "status": "fail", "ms": ms, "exit": code, "error": v["error"]}));
        }
    }
    if let Some(p) = junit {
        let fails = if failed.is_some() { 1 } else { 0 };
        let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuite name=\"{}\" tests=\"{}\" failures=\"{}\">\n", xml(&file), steps.len(), fails);
        for s in &steps {
            x.push_str(&format!(
                "  <testcase name=\"{}\" time=\"{:.3}\">",
                xml(s["step"].as_str().unwrap_or("")),
                s["ms"].as_f64().unwrap_or(0.0) / 1000.0
            ));
            match s["status"].as_str() {
                Some("fail") => x.push_str(&format!(
                    "<failure message=\"{}\"/>",
                    xml(s["error"]["message"].as_str().unwrap_or("failed"))
                )),
                Some("skipped") => x.push_str("<skipped/>"),
                _ => {}
            }
            x.push_str("</testcase>\n");
        }
        x.push_str("</testsuite>\n");
        // A junit write error must not throw away the flow result: report it as a warning.
        if let Err(e) = std::fs::write(&p, x) {
            junit_warning = Some(format!("could not write {}: {}", p, e));
        }
    }
    let passed = steps.iter().filter(|s| s["status"] == "pass").count();
    let mut d = json!({"flow": file, "passed": passed, "total": steps.len(), "steps": steps});
    if let Some(w) = junit_warning {
        d["warning"] = json!(w);
    }
    match failed {
        None => Ok(d),
        Some(i) => {
            let mut f = Fail::assert(format!(
                "step {} failed: {}",
                i + 1,
                d["steps"][i]["step"].as_str().unwrap_or("")
            ));
            f.hint = Some(d.to_string());
            Err(f)
        }
    }
}

fn tools() -> Value {
    let s = |props: Value, req: Vec<&str>| json!({"type": "object", "properties": props, "required": req});
    json!([
        {"name": "nomac_status", "description": "Machine load, memory, device state and the app in front.", "inputSchema": s(json!({}), vec![])},
        {"name": "nomac_run", "description": "Install (.app path) or use a bundle id, launch, bring to front, wait until the app shows elements.", "inputSchema": s(json!({"target": {"type": "string"}, "bundle": {"type": "string"}, "timeout": {"type": "integer"}}), vec!["target"])},
        {"name": "nomac_look", "description": "Compact screen: elements with ref, role, label, value and tap point; rev and changed.", "inputSchema": s(json!({"all": {"type": "boolean"}, "limit": {"type": "integer"}}), vec![])},
        {"name": "nomac_do", "description": "Act on the screen. Command example: tap \"Sign in\" or fill Email=a@b.c --submit. Verbs: tap, long-press, type, fill, drag, scroll, scroll-to, swipe, set-value, key, press, open, app, home, lock, openurl, terminate.", "inputSchema": s(json!({"command": {"type": "string"}, "verify": {"type": "boolean"}}), vec!["command"])},
        {"name": "nomac_expect", "description": "Assert something is on screen. Fails with an assert error when not.", "inputSchema": s(json!({"target": {"type": "string"}, "timeout": {"type": "integer"}}), vec!["target"])},
        {"name": "nomac_shot", "description": "Save a clean screenshot. Blocked when a denied name is in the accessibility text. path: a .png name inside the working directory or ~/.cache/nomac/shots. Returns the file path.", "inputSchema": s(json!({"path": {"type": "string"}}), vec![])},
        {"name": "nomac_settle", "description": "Wait until machine load is low. Use after a timeout.", "inputSchema": s(json!({"timeout": {"type": "integer"}}), vec![])},
        {"name": "nomac_sdk", "description": "SDK and minimum OS recorded in a built binary or .app.", "inputSchema": s(json!({"path": {"type": "string"}}), vec!["path"])},
        {"name": "nomac_device", "description": "Device services. Action examples: open sample://detail/7, location 37.33,-122.03, privacy grant location com.example.App, appearance dark, locale fr-CA, keychain-reset.", "inputSchema": s(json!({"action": {"type": "string"}}), vec!["action"])}
    ])
}

/// The folder where MCP clients may also save screenshots: `~/.cache/nomac/shots`.
pub fn shots_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    std::path::Path::new(&home).join(".cache/nomac/shots")
}

/// An MCP screenshot path must end in `.png`, have no `..`, and be inside the working
/// directory or `~/.cache/nomac/shots`. Symbolic links that lead out are refused.
pub fn check_shot_path(p: &str) -> Result<(), String> {
    use std::path::{Component, Path};
    let path = Path::new(p);
    if !p.ends_with(".png") || p.starts_with('-') {
        return Err(format!("path must be a .png file name: {}", p));
    }
    if path.components().any(|c| c == Component::ParentDir) {
        return Err(format!("path cannot contain '..': {}", p));
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let full = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let shots = shots_dir();
    if full.starts_with(&shots) {
        let _ = std::fs::create_dir_all(&shots);
    }
    let parent = full
        .parent()
        .and_then(|d| std::fs::canonicalize(d).ok())
        .ok_or_else(|| format!("the folder of {} does not exist", p))?;
    if std::fs::symlink_metadata(&full).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!("path is a symbolic link: {}", p));
    }
    let inside = |root: &Path| std::fs::canonicalize(root).is_ok_and(|r| parent.starts_with(r));
    if inside(&cwd) || inside(&shots) {
        Ok(())
    } else {
        Err(format!(
            "path must be inside the working directory or {}: {}",
            shots.display(),
            p
        ))
    }
}

fn argv(name: &str, a: &Value) -> Result<Vec<String>, String> {
    let missing = || "missing argument".to_string();
    let st = |k: &str| a.get(k).and_then(|v| v.as_str()).map(|s| s.to_string());
    let nu = |k: &str| a.get(k).and_then(|v| v.as_u64()).map(|n| n.to_string());
    let mut v: Vec<String> = vec![];
    match name {
        "nomac_status" => v.push("status".into()),
        "nomac_run" => {
            v.extend(["run".into(), st("target").ok_or_else(missing)?]);
            if let Some(b) = st("bundle") {
                v.extend(["--bundle".into(), b]);
            }
            if let Some(t) = nu("timeout") {
                v.extend(["--timeout".into(), t]);
            }
        }
        "nomac_look" => {
            v.push("look".into());
            if a.get("all").and_then(|x| x.as_bool()) == Some(true) {
                v.push("--all".into());
            }
            if let Some(l) = nu("limit") {
                v.extend(["--limit".into(), l]);
            }
        }
        "nomac_do" => {
            v.extend(["do".into(), st("command").ok_or_else(missing)?]);
            if a.get("verify").and_then(|x| x.as_bool()) == Some(true) {
                v.push("--verify".into());
            }
        }
        "nomac_expect" => {
            v.extend(["expect".into(), st("target").ok_or_else(missing)?]);
            if let Some(t) = nu("timeout") {
                v.extend(["--timeout".into(), t]);
            }
        }
        "nomac_shot" => {
            v.push("shot".into());
            if let Some(p) = st("path") {
                check_shot_path(&p)?;
                v.push(p);
            }
        }
        "nomac_settle" => {
            v.push("settle".into());
            if let Some(t) = nu("timeout") {
                v.extend(["--timeout".into(), t]);
            }
        }
        "nomac_sdk" => v.extend(["sdk".into(), st("path").ok_or_else(missing)?]),
        "nomac_device" => {
            v.push("device".into());
            v.extend(split_words(&st("action").ok_or_else(missing)?));
        }
        _ => return Err("unknown tool".into()),
    }
    Ok(v)
}

/// Minimal MCP server over stdio (JSON lines).
pub fn cmd_mcp() -> ! {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(req) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req["method"].as_str().unwrap_or("");
        let result: Option<Value> = match method {
            "initialize" => Some(
                json!({"protocolVersion": req["params"]["protocolVersion"].as_str().unwrap_or("2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "nomac", "version": env!("CARGO_PKG_VERSION")}}),
            ),
            "tools/list" => Some(json!({"tools": tools()})),
            "tools/call" => {
                let name = req["params"]["name"].as_str().unwrap_or("");
                let a = req["params"]["arguments"].clone();
                match argv(name, &a) {
                    Ok(av) => {
                        let (code, v, _) = self_run(&av);
                        Some(
                            json!({"content": [{"type": "text", "text": v.to_string()}], "isError": code != 0}),
                        )
                    }
                    Err(why) => Some(
                        json!({"content": [{"type": "text", "text": json!({"ok": false, "error": {"code": "usage", "message": why}}).to_string()}], "isError": true}),
                    ),
                }
            }
            "ping" => Some(json!({})),
            _ => None,
        };
        if let (Some(id), Some(r)) = (id, result) {
            let _ = writeln!(out, "{}", json!({"jsonrpc": "2.0", "id": id, "result": r}));
            let _ = out.flush();
        } else if req.get("id").is_some() {
            let _ = writeln!(
                out,
                "{}",
                json!({"jsonrpc": "2.0", "id": req["id"], "error": {"code": -32601, "message": "method not found"}})
            );
            let _ = out.flush();
        }
    }
    std::process::exit(0)
}
