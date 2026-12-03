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
