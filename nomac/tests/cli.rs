use serde_json::Value;
use std::process::Command;

fn nomac(args: &[&str], envs: &[(&str, &str)]) -> (i32, Value) {
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-x86sim.sh");
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"));
    c.args(args)
        .env("NOMAC_FAKE", fake)
        .env("NOMAC_USER", "-")
        .env("HOME", std::env::temp_dir());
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
    assert_eq!(
        v["data"]["elements"][2]["at"],
        serde_json::json!([195, 562])
    );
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
    assert!(v["data"]["output"]
        .as_str()
        .unwrap()
        .contains("did tap Continue --after none"));
    let (code, v) = nomac(&["do", "swim"], &[]);
    assert_eq!(code, 2);
    assert_eq!(v["error"]["code"], "usage");
}

#[test]
fn do_accepts_one_quoted_line() {
    let (code, v) = nomac(&["do", "fill Email=\"a b\""], &[]);
    assert_eq!(code, 0);
    assert!(v["data"]["output"]
        .as_str()
        .unwrap()
        .contains("did fill Email=a b"));
}

#[test]
fn expect_pass_is_one_line_and_fail_exits_1() {
    let (code, v) = nomac(&["expect", "Continue"], &[]);
    assert_eq!(code, 0);
    assert!(!v["data"]["output"]
        .as_str()
        .unwrap()
        .contains("second line"));
    let (code, v) = nomac(&["expect", "missing"], &[]);
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "assert");
}

#[test]
fn shot_blocks_denied_names_and_writes_file() {
    let out = std::env::temp_dir().join("nomac-test-shot.png");
    let _ = std::fs::remove_file(&out);
    let (code, v) = nomac(
        &["shot", out.to_str().unwrap()],
        &[("NOMAC_DENY", "continue")],
    );
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "redact");
    assert!(!out.exists());
    let (code, _) = nomac(
        &["shot", out.to_str().unwrap()],
        &[("NOMAC_DENY", "nothinghere")],
    );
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
    let (code, v) = nomac(
        &[
            "test",
            &format!("{}/ok.flow", fx),
            "--junit",
            j.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(code, 0);
    assert_eq!(v["data"]["passed"], 3);
    assert!(std::fs::read_to_string(&j)
        .unwrap()
        .contains("tests=\"3\" failures=\"0\""));
    let (code, v) = nomac(
        &[
            "test",
            &format!("{}/bad.flow", fx),
            "--junit",
            j.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(code, 1);
    assert_eq!(v["error"]["code"], "assert");
    let x = std::fs::read_to_string(&j).unwrap();
    assert!(x.contains("failures=\"1\"") && x.contains("<skipped/>"));
}

#[test]
fn a_junit_write_error_keeps_the_flow_result() {
    let fx = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let (code, v) = nomac(
        &[
            "test",
            &format!("{}/ok.flow", fx),
            "--junit",
            "/nonexistent-dir-for-nomac/out.xml",
        ],
        &[],
    );
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["passed"], 3);
    assert!(v["data"]["warning"]
        .as_str()
        .unwrap()
        .contains("could not write"));
}

#[test]
fn mcp_lists_and_calls_tools() {
    use std::io::Write;
    use std::process::Stdio;
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-x86sim.sh");
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"))
        .arg("mcp")
        .env("NOMAC_FAKE", fake)
        .env("NOMAC_USER", "-")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut i = c.stdin.take().unwrap();
    writeln!(
        i,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
    )
    .unwrap();
    writeln!(i, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#).unwrap();
    writeln!(i, r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"nomac_look","arguments":{{}}}}}}"#).unwrap();
    drop(i);
    let o = c.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "nomac");
    assert_eq!(lines[1]["result"]["tools"].as_array().unwrap().len(), 9);
    let t = lines[2]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t.contains("com.example.app"));
    assert_eq!(lines[2]["result"]["isError"], false);
}

fn state(name: &str) -> String {
    let p = std::env::temp_dir().join(name);
    for ext in ["", ".tried", ".changed", ".count"] {
        let _ = std::fs::remove_file(format!("{}{}", p.display(), ext));
    }
    p.display().to_string()
}

#[test]
fn do_retries_a_timeout_when_the_screen_did_not_change() {
    let st = state("nomac-fake-retry");
    let (code, v) = nomac(
        &["do", "tap", "Continue", "--timeout", "1"],
        &[("FAKE_STATE", &st)],
    );
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["attempts"], 2);
    assert!(v["data"].get("recovered").is_none());
}

#[test]
fn do_does_not_repeat_a_tap_that_landed() {
    let st = state("nomac-fake-landed");
    let (code, v) = nomac(
        &["do", "tap", "Continue", "--timeout", "1"],
        &[("FAKE_STATE", &st), ("FAKE_MODE", "landed")],
    );
    assert_eq!(code, 0);
    assert_eq!(v["data"]["attempts"], 1);
    assert_eq!(v["data"]["recovered"], true);
}

#[test]
fn do_unsafe_fails_on_timeout() {
    let st = state("nomac-fake-unsafe");
    let (code, v) = nomac(
        &["do", "tap", "Continue", "--unsafe", "--timeout", "1"],
        &[("FAKE_STATE", &st)],
    );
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

fn new_env<'a>() -> Vec<(&'a str, &'a str)> {
    vec![("FAKE_NEW", "1"), ("FAKE_VERSION", "0.11.0")]
}

#[test]
fn look_reads_the_0_11_compact_snapshot() {
    let (code, v) = nomac(&["look"], &new_env());
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["app"], "com.apple.mobilecal");
    assert_eq!(v["data"]["count"], 5);
    assert_eq!(v["data"]["rev"], "662f0b2fa0351a1d");
    assert_eq!(v["data"]["elements"][4]["label"], "Continue");
}

#[test]
fn look_asks_0_11_for_compact_and_old_for_plain() {
    // The fake serves the full snapshot when --compact is missing; both must read the same.
    let (_, new) = nomac(&["look"], &new_env());
    let (_, old) = nomac(&["look"], &[("FAKE_NEW", "1"), ("FAKE_VERSION", "0.8.1")]);
    assert_eq!(new["data"]["elements"], old["data"]["elements"]);
    // Old install answers `version` only through the fake; the old fixture has its own shape.
    let (code, v) = nomac(&["look"], &[("FAKE_VERSION", "0.8.1")]);
    assert_eq!(code, 0);
    assert_eq!(v["data"]["app"], "com.example.app");
}

#[test]
fn unknown_version_falls_back_when_compact_is_refused() {
    let (code, v) = nomac(&["look"], &[("FAKE_STRICT", "1")]);
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["app"], "com.example.app");
}

#[test]
fn doctor_reports_the_version_and_runtime() {
    let (_, v) = nomac(
        &["doctor"],
        &[("FAKE_NEW", "1"), ("FAKE_VERSION", "0.12.0")],
    );
    assert_eq!(v["data"]["x86sim"]["version"], "0.12.0");
    assert_eq!(v["data"]["x86sim"]["tested"], "0.12.0");
    assert!(v["data"]["x86sim"]["runtime"]
        .as_str()
        .unwrap()
        .contains("24B8117"));
    assert!(v["data"]["x86sim"]["sdk"]
        .as_str()
        .unwrap()
        .contains("CoreSimulator"));
    assert!(v["data"].get("warning").is_none());
}

#[test]
fn doctor_warns_on_another_version() {
    let (_, v) = nomac(
        &["doctor"],
        &[("FAKE_NEW", "1"), ("FAKE_VERSION", "0.11.0")],
    );
    assert!(v["data"]["warning"].as_str().unwrap().contains("0.11.0"));
    let (_, v) = nomac(&["doctor"], &[]);
    assert!(v["data"]["warning"].as_str().unwrap().contains("unknown"));
}

#[test]
fn doctor_flags_builds_that_are_not_ready_on_0_12() {
    let (_, v) = nomac(
        &["doctor"],
        &[
            ("FAKE_NEW", "1"),
            ("FAKE_VERSION", "0.12.0"),
            ("FAKE_DEV_NOT_READY", "1"),
        ],
    );
    let c = v["data"]["checks"].as_array().unwrap();
    let b = c.iter().find(|c| c["name"] == "dev_builds").unwrap();
    assert_eq!(b["ok"], false);
    assert!(b["detail"]
        .as_str()
        .unwrap()
        .contains("dev setup toolchain"));
    // Ready builds and older versions add no such check.
    let (_, v) = nomac(
        &["doctor"],
        &[("FAKE_NEW", "1"), ("FAKE_VERSION", "0.12.0")],
    );
    assert!(!v["data"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["name"] == "dev_builds"));
    let (_, v) = nomac(
        &["doctor"],
        &[
            ("FAKE_NEW", "1"),
            ("FAKE_VERSION", "0.11.0"),
            ("FAKE_DEV_NOT_READY", "1"),
        ],
    );
    assert!(!v["data"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["name"] == "dev_builds"));
}

#[test]
fn doctor_prints_the_aot_command_without_failing() {
    let (_, v) = nomac(
        &["doctor"],
        &[("FAKE_NEW", "1"), ("FAKE_VERSION", "0.12.0")],
    );
    let c = v["data"]["checks"].as_array().unwrap();
    let a = c.iter().find(|c| c["name"] == "aot").unwrap();
    assert_eq!(a["ok"], true);
    assert!(a["detail"].as_str().unwrap().contains("aot --jc"));
}

#[test]
fn doctor_prints_the_sdk_fix() {
    let (_, v) = nomac(
        &["doctor"],
        &[
            ("FAKE_NEW", "1"),
            ("FAKE_VERSION", "0.11.0"),
            ("FAKE_CHECK_FAIL", "1"),
        ],
    );
    let checks = v["data"]["checks"].as_array().unwrap();
    let sdk = checks.iter().find(|c| c["name"] == "sdk").unwrap();
    assert_eq!(sdk["ok"], false);
    assert!(sdk["detail"]
        .as_str()
        .unwrap()
        .contains("dev setup sdk --xip"));
    assert!(v["data"]["next"].as_str().unwrap().starts_with("fix first"));
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("nomac-t-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn run_copies_the_app_into_the_inbox_without_a_shell_string() {
    let d = scratch("inbox");
    let home = d.join("sandbox");
    std::fs::create_dir_all(&home).unwrap();
    let src = d.join("src");
    let app = src.join("My.app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("Info.plist"), "plist").unwrap();
    let log = d.join("install.log");
    let (code, v) = nomac(
        &["run", app.to_str().unwrap(), "--bundle", "com.example.app"],
        &[
            ("NOMAC_TEST_INBOX", "1"),
            ("NOMAC_HOME", home.to_str().unwrap()),
            ("FAKE_INSTALL_LOG", log.to_str().unwrap()),
        ],
    );
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["installed"], true);
    let dest = home.join("nomac-inbox/My.app");
    assert_eq!(
        std::fs::read_to_string(dest.join("Info.plist")).unwrap(),
        "plist"
    );
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().trim(),
        dest.to_str().unwrap()
    );
}

#[test]
fn run_refuses_unsafe_or_wrong_app_paths() {
    let d = scratch("badapp");
    let home = d.join("sandbox");
    std::fs::create_dir_all(&home).unwrap();
    let evil = d.join("x';touch pwned;'.app");
    std::fs::create_dir_all(&evil).unwrap();
    let file = d.join("file.app");
    std::fs::write(&file, "not a folder").unwrap();
    let envs = [
        ("NOMAC_TEST_INBOX", "1"),
        ("NOMAC_HOME", home.to_str().unwrap()),
    ];
    for p in [
        evil.to_str().unwrap(),
        file.to_str().unwrap(),
        "/nonexistent/None.app",
        "--help",
    ] {
        let (code, v) = nomac(&["run", p, "--bundle", "com.example.app"], &envs);
        assert_eq!(code, 2, "{} -> {}", p, v);
        assert_eq!(v["error"]["code"], "usage");
    }
    assert!(!home.join("nomac-inbox").exists());
    assert!(!std::path::Path::new("pwned").exists());
}

fn tries(st: &str) -> usize {
    std::fs::read_to_string(format!("{}.count", st))
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

#[test]
fn do_does_not_retry_when_the_screen_cannot_be_read() {
    let st = state("nomac-fake-nosnap");
    let (code, v) = nomac(
        &["do", "tap", "Continue", "--timeout", "1"],
        &[("FAKE_STATE", &st), ("FAKE_NOSNAP", "1")],
    );
    assert_eq!(code, 4, "{}", v);
    assert_eq!(v["error"]["code"], "timeout");
    assert!(v["error"]["hint"]
        .as_str()
        .unwrap()
        .contains("not repeated"));
    assert_eq!(tries(&st), 1);
}

#[test]
fn do_does_not_retry_a_verb_that_can_act_twice() {
    let st = state("nomac-fake-type");
    let (code, v) = nomac(
        &["do", "type", "hello", "--timeout", "1"],
        &[("FAKE_STATE", &st)],
    );
    assert_eq!(code, 4, "{}", v);
    assert!(v["error"]["hint"].as_str().unwrap().contains("act twice"));
    assert_eq!(tries(&st), 1);
}

#[test]
fn exit_124_from_x86sim_itself_is_not_a_nomac_timeout() {
    let (code, v) = nomac(&["do", "tap", "Continue"], &[("FAKE_EXIT124", "1")]);
    assert_eq!(code, 1, "{}", v);
    assert_eq!(v["error"]["code"], "action");
}

#[test]
fn shot_checks_the_screen_again_after_the_picture() {
    let st = state("nomac-fake-shot-late");
    let out = std::env::temp_dir().join("nomac-test-shot-late.png");
    let _ = std::fs::remove_file(&out);
    // The first look shows "Sign in"; the screen then changes to "Signed in" (denied).
    let (code, v) = nomac(
        &["shot", out.to_str().unwrap()],
        &[
            ("NOMAC_DENY", "signed in"),
            ("FAKE_STATE", &st),
            ("FAKE_SHOT_CHANGES", "1"),
        ],
    );
    assert_eq!(code, 1, "{}", v);
    assert_eq!(v["error"]["code"], "redact");
    assert!(!out.exists());
}

#[test]
fn shot_uses_a_private_temp_folder_and_removes_it() {
    let d = scratch("shotdir");
    let log = d.join("dir.log");
    let out = d.join("out.png");
    let (code, v) = nomac(
        &["shot", out.to_str().unwrap()],
        &[
            ("HOME", d.to_str().unwrap()),
            ("FAKE_SHOT_DIR_LOG", log.to_str().unwrap()),
        ],
    );
    assert_eq!(code, 0, "{}", v);
    let l = std::fs::read_to_string(&log).unwrap();
    let mut it = l.lines();
    let dir = it.next().unwrap();
    assert!(dir.starts_with(&format!("{}/.cache/nomac/shot.", d.display())));
    assert_eq!(it.next().unwrap(), "700");
    assert!(!std::path::Path::new(dir).exists());
    assert!(out.exists());
}

#[test]
fn x86sim_passthrough_refuses_screenshots() {
    let (code, v) = nomac(&["x86sim", "screenshot", "/tmp/x.png"], &[]);
    assert_eq!(code, 2, "{}", v);
    assert!(v["error"]["hint"].as_str().unwrap().contains("nomac shot"));
}

#[test]
fn device_open_confirms_the_open_prompt() {
    let (code, v) = nomac(&["device", "open", "sample://detail/7"], &[]);
    assert_eq!(code, 0, "{}", v);
    assert_eq!(v["data"]["confirmed"], true);
    assert_eq!(
        v["data"]["x86sim"],
        serde_json::json!(["open", "sample://detail/7"])
    );
}

#[test]
fn device_failure_exits_1_and_bad_values_exit_2() {
    let (code, v) = nomac(
        &["device", "privacy", "grant", "nothing"],
        &[("FAKE_DEVICE_FAIL", "1")],
    );
    assert_eq!(code, 1, "{}", v);
    assert_eq!(v["error"]["code"], "device_action");
    let (code, v) = nomac(&["device", "open", "--phone=x"], &[]);
    assert_eq!(code, 2, "{}", v);
    let (code, _) = nomac(&["device", "locale", "--help"], &[]);
    assert_eq!(code, 2);
}

fn mcp(calls: &[&str], envs: &[(&str, &str)]) -> Vec<Value> {
    use std::io::Write;
    use std::process::Stdio;
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-x86sim.sh");
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"));
    c.arg("mcp")
        .env("NOMAC_FAKE", fake)
        .env("NOMAC_USER", "-")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    for (k, v) in envs {
        c.env(k, v);
    }
    let mut c = c.spawn().unwrap();
    let mut i = c.stdin.take().unwrap();
    for (n, call) in calls.iter().enumerate() {
        writeln!(
            i,
            r#"{{"jsonrpc":"2.0","id":{},"method":"tools/call","params":{}}}"#,
            n + 1,
            call
        )
        .unwrap();
    }
    drop(i);
    let o = c.wait_with_output().unwrap();
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn mcp_device_rejects_a_bad_action() {
    let r = mcp(
        &[
            r#"{"name":"nomac_device","arguments":{"action":"appearance blue"}}"#,
            r#"{"name":"nomac_device","arguments":{"action":"open --help"}}"#,
            r#"{"name":"nomac_device","arguments":{"action":"appearance dark"}}"#,
        ],
        &[],
    );
    for x in &r[..2] {
        assert_eq!(x["result"]["isError"], true, "{}", x);
        let t = x["result"]["content"][0]["text"].as_str().unwrap();
        assert!(t.contains("\"usage\""), "{}", t);
    }
    assert_eq!(r[2]["result"]["isError"], false, "{}", r[2]);
}

#[test]
fn mcp_shot_path_must_be_a_png_inside_the_work_dir() {
    let r = mcp(
        &[
            r#"{"name":"nomac_shot","arguments":{"path":"/etc/cron.d/x.png"}}"#,
            r#"{"name":"nomac_shot","arguments":{"path":"../x.png"}}"#,
            r#"{"name":"nomac_shot","arguments":{"path":"x.txt"}}"#,
            r#"{"name":"nomac_shot","arguments":{"path":"-x.png"}}"#,
        ],
        &[],
    );
    for x in &r {
        assert_eq!(x["result"]["isError"], true, "{}", x);
        let t = x["result"]["content"][0]["text"].as_str().unwrap();
        assert!(t.contains("\"usage\""), "{}", t);
    }
    let d = scratch("mcpshot");
    let p = d.join(".cache/nomac/shots/ok.png");
    let call = format!(
        r#"{{"name":"nomac_shot","arguments":{{"path":"{}"}}}}"#,
        p.display()
    );
    let r = mcp(&[&call], &[("HOME", d.to_str().unwrap())]);
    assert_eq!(r[0]["result"]["isError"], false, "{}", r[0]);
    assert!(p.exists());
}

#[test]
fn trace_hides_typed_text_and_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let d = scratch("trace");
    let h = d.to_str().unwrap();
    let (code, _) = nomac(&["do", "fill", "Password=hunter2"], &[("HOME", h)]);
    assert_eq!(code, 0);
    let f = d.join(".cache/nomac/trace.jsonl");
    let t = std::fs::read_to_string(&f).unwrap();
    assert!(!t.contains("hunter2"), "{}", t);
    assert!(t.contains("[redacted: 16 chars]"), "{}", t);
    let mode = std::fs::metadata(&f).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

fn doctor_version(home: &std::path::Path, envs: &[(&str, &str)]) -> Value {
    let mut e = vec![("HOME", home.to_str().unwrap()), ("FAKE_NEW", "1")];
    e.extend_from_slice(envs);
    let (_, v) = nomac(&["doctor"], &e);
    v["data"]["x86sim"]["version"].clone()
}

#[test]
fn version_comes_from_the_version_file() {
    // No FAKE_VERSION: the fake has no `version` command, as on 0.11.0.
    let d = scratch("verfile");
    assert_eq!(doctor_version(&d, &[]), Value::Null);
    // 1. In the extracted install.
    let inst = d.join("inst");
    std::fs::create_dir_all(inst.join("usr/share/x86sim")).unwrap();
    std::fs::write(inst.join("usr/share/x86sim/VERSION"), "0.11.0\n").unwrap();
    assert_eq!(
        doctor_version(&d, &[("NOMAC_X86SIM_DIR", inst.to_str().unwrap())]),
        "0.11.0"
    );
    // 2. The cli link points to a folder.
    let share = d.join(".local/share/x86sim");
    std::fs::create_dir_all(share.join("app/0.12.0/cli")).unwrap();
    std::fs::write(share.join("app/0.12.0/VERSION"), "0.12.0\n").unwrap();
    std::os::unix::fs::symlink(share.join("app/0.12.0/cli"), share.join("cli")).unwrap();
    assert_eq!(doctor_version(&d, &[]), "0.12.0");
    // 3. The cli link points to a file.
    std::fs::remove_file(share.join("cli")).unwrap();
    std::fs::create_dir_all(share.join("app/0.13.0/bin")).unwrap();
    std::fs::write(share.join("app/0.13.0/bin/x86sim"), "#!/bin/sh\n").unwrap();
    std::fs::write(share.join("app/0.13.0/VERSION"), "0.13.0\n").unwrap();
    std::os::unix::fs::symlink(share.join("app/0.13.0/bin/x86sim"), share.join("cli")).unwrap();
    assert_eq!(doctor_version(&d, &[]), "0.13.0");
}

#[test]
fn build_patches_lists_the_registry() {
    let (code, v) = nomac(&["build", "--patches"], &[]);
    assert_eq!(code, 0, "{}", v);
    let p = v["data"]["patches"].as_array().unwrap();
    assert!(p
        .iter()
        .any(|x| x["id"] == "ld-host" && x["status"] == "live-before-0.12.0"));
    assert!(p.iter().any(|x| x["status"] == "obsolete"));
    assert_eq!(v["data"]["tested_on"], "0.12.0");
}

#[test]
fn a_closed_pipe_does_not_panic() {
    use std::process::Stdio;
    let mut c = Command::new(env!("CARGO_BIN_EXE_nomac"))
        .arg("help")
        .env("NOMAC_USER", "-")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(c.stdout.take());
    let o = c.wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(!err.contains("panicked"), "{}", err);
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn help_lists_every_do_verb() {
    let (_, v) = nomac(&["help"], &[]);
    let h = v["data"]["help"].as_str().unwrap();
    for w in [
        "set-value",
        "scroll-to",
        "lock",
        "openurl",
        "terminate",
        "--timeout",
        "--patches",
    ] {
        assert!(h.contains(w), "{}", w);
    }
}

#[test]
fn metro_needs_a_folder_and_the_passthrough_refuses_an_open_metro() {
    let (code, v) = nomac(&["metro"], &[]);
    assert_eq!(code, 2, "{}", v);
    let (code, v) = nomac(&["x86sim", "dev", "metro", "/x"], &[]);
    assert_eq!(code, 2, "{}", v);
    assert!(v["error"]["hint"].as_str().unwrap().contains("nomac metro"));
}
