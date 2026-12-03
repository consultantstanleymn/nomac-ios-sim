use serde_json::Value;
use std::process::Command;

fn nomac(args: &[&str], envs: &[(&str, &str)]) -> (i32, Value) {
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-x86sim.sh");
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"));
    c.args(args).env("NOMAC_FAKE", fake).env("NOMAC_USER", "-").env("HOME", std::env::temp_dir());
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    let v: Value = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
    (o.status.code().unwrap_or(-1), v)
}

#[test]
fn look_is_compact() {
    let (code, v) = nomac(&["look"], &[]);
    assert_eq!(code, 0);
    assert_eq!(v["ok"], true);
    assert_eq!(v["data"]["app"], "com.example.app");
    assert_eq!(v["data"]["count"], 3);
    assert_eq!(v["data"]["elements"][2]["at"], serde_json::json!([195, 562]));
}

#[test]
fn look_second_call_is_unchanged() {
    let dir = std::env::temp_dir().join("nomac-test-home");
    std::fs::create_dir_all(&dir).unwrap();
    let h = dir.to_str().unwrap().to_string();
    let _ = nomac(&["look"], &[("HOME", &h)]);
    let (_, v) = nomac(&["look"], &[("HOME", &h)]);
    assert_eq!(v["data"]["changed"], false);
}

#[test]
fn do_tap_ok_and_bad_verb() {
    let (code, v) = nomac(&["do", "tap", "Continue"], &[]);
    assert_eq!(code, 0);
    assert!(v["data"]["output"].as_str().unwrap().contains("did tap Continue --after none"));
    let (code, v) = nomac(&["do", "swim"], &[]);
    assert_eq!(code, 2);
    assert_eq!(v["error"]["code"], "usage");
}

#[test]
fn do_accepts_one_quoted_line() {
    let (code, v) = nomac(&["do", "fill Email=\"a b\""], &[]);
    assert_eq!(code, 0);
    assert!(v["data"]["output"].as_str().unwrap().contains("did fill Email=a b"));
}

#[test]
fn expect_pass_is_one_line_and_fail_exits_1() {
    let (code, v) = nomac(&["expect", "Continue"], &[]);
    assert_eq!(code, 0);
    assert!(!v["data"]["output"].as_str().unwrap().contains("second line"));
    let (code, v) = nomac(&["expect", "missing"], &[]);
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "assert");
}

#[test]
fn shot_blocks_denied_names_and_writes_file() {
    let out = std::env::temp_dir().join("nomac-test-shot.png");
    let _ = std::fs::remove_file(&out);
    let (code, v) = nomac(&["shot", out.to_str().unwrap()], &[("NOMAC_DENY", "continue")]);
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "redact");
    assert!(!out.exists());
    let (code, _) = nomac(&["shot", out.to_str().unwrap()], &[("NOMAC_DENY", "nothinghere")]);
    assert_eq!(code, 0);
    assert!(out.exists());
}

#[test]
fn unknown_command_exits_2() {
    let (code, v) = nomac(&["frobnicate"], &[]);
    assert_eq!(code, 2);
    assert_eq!(v["ok"], false);
}

#[test]
fn flow_runs_and_writes_junit() {
    let fx = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let j = std::env::temp_dir().join("nomac-test.xml");
    let (code, v) = nomac(&["test", &format!("{}/ok.flow", fx), "--junit", j.to_str().unwrap()], &[]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["passed"], 3);
    assert!(std::fs::read_to_string(&j).unwrap().contains("tests=\"3\" failures=\"0\""));
    let (code, v) = nomac(&["test", &format!("{}/bad.flow", fx), "--junit", j.to_str().unwrap()], &[]);
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "assert");
    let x = std::fs::read_to_string(&j).unwrap();
    assert!(x.contains("failures=\"1\"") && x.contains("<skipped/>"));
}

#[test]
fn mcp_lists_and_calls_tools() {
    use std::io::Write;
    use std::process::Stdio;
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-x86sim.sh");
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"))
        .arg("mcp").env("NOMAC_FAKE", fake).env("NOMAC_USER", "-").env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut i = c.stdin.take().unwrap();
    writeln!(i, r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#).unwrap();
    writeln!(i, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#).unwrap();
    writeln!(i, r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"nomac_look","arguments":{{}}}}}}"#).unwrap();
    drop(i);
    let o = c.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8_lossy(&o.stdout).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "nomac");
    assert_eq!(lines[1]["result"]["tools"].as_array().unwrap().len(), 8);
    let t = lines[2]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t.contains("com.example.app"));
    assert_eq!(lines[2]["result"]["isError"], false);
}

fn state(name: &str) -> String {
    let p = std::env::temp_dir().join(name);
    for ext in ["", ".tried", ".changed"] {
        let _ = std::fs::remove_file(format!("{}{}", p.display(), ext));
    }
    p.display().to_string()
}

#[test]
fn do_retries_a_timeout_when_the_screen_did_not_change() {
    let st = state("nomac-fake-retry");
    let (code, v) = nomac(&["do", "tap", "Continue"], &[("FAKE_STATE", &st)]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["attempts"], 2);
    assert!(v["data"].get("recovered").is_none());
}

#[test]
fn do_does_not_repeat_a_tap_that_landed() {
    let st = state("nomac-fake-landed");
    let (code, v) = nomac(&["do", "tap", "Continue"], &[("FAKE_STATE", &st), ("FAKE_MODE", "landed")]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["attempts"], 1);
    assert_eq!(v["data"]["recovered"], true);
}

#[test]
fn do_unsafe_fails_on_timeout() {
    let st = state("nomac-fake-unsafe");
    let (code, v) = nomac(&["do", "tap", "Continue", "--unsafe"], &[("FAKE_STATE", &st)]);
    assert_eq!(code, 4);
    assert_eq!(v["error"]["code"], "timeout");
}

#[test]
fn off_device_is_reported_with_a_hint() {
    let st = state("nomac-fake-off");
    let (code, v) = nomac(&["look"], &[("FAKE_OFF", &st)]);
    assert_eq!(code, 3);
    assert_eq!(v["error"]["code"], "device_off");
    assert!(v["error"]["hint"].as_str().unwrap().contains("nomac up"));
    let (_, s) = nomac(&["status"], &[("FAKE_OFF", &st)]);
    assert_eq!(s["data"]["device"], "off");
}

#[test]
fn up_starts_an_off_device_and_is_idempotent() {
    let st = state("nomac-fake-up");
    let _ = std::fs::remove_file(format!("{}.on", st));
    let (code, v) = nomac(&["up", "--force", "--timeout", "30"], &[("FAKE_OFF", &st)]);
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["started"], true);
    let (code, v) = nomac(&["up"], &[("FAKE_OFF", &st)]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["already"], true);
    let (code, _) = nomac(&["down"], &[]);
    assert_eq!(code, 0);
}
