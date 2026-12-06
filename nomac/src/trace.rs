//! The call log `~/.cache/nomac/trace.jsonl` (mode 600). Text typed with `type`, `fill` and
//! `set-value` is not written: the log keeps its length only.
use crate::look::split_words;
use serde_json::json;

/// Verbs whose arguments are typed text.
const SECRET_VERBS: [&str; 3] = ["type", "fill", "set-value"];

/// The argv with typed text replaced by `[redacted: N chars]`.
pub fn redact(argv: &[String]) -> Vec<String> {
    let lead: Vec<String> = argv
        .iter()
        .take_while(|a| *a == "--text")
        .cloned()
        .collect();
    let rest = &argv[lead.len()..];
    let Some(cmd) = rest.first() else {
        return argv.to_vec();
    };
    if cmd != "do" && cmd != "x86sim" {
        return argv.to_vec();
    }
    let words: Vec<String> = if cmd == "do" && rest.len() == 2 {
        split_words(&rest[1])
    } else {
        rest[1..].to_vec()
    };
    let Some(vi) = words.iter().position(|w| !w.starts_with("--")) else {
        return argv.to_vec();
    };
    let verb = &words[vi];
    if !SECRET_VERBS.contains(&verb.as_str()) {
        return argv.to_vec();
    }
    // Length of the text after the verb, words joined by one space.
    let n = words[vi + 1..].join(" ").chars().count();
    let mut out = lead;
    out.extend([
        cmd.clone(),
        verb.clone(),
        format!("[redacted: {} chars]", n),
    ]);
    out
}

/// Append one line to the call log. The file is created with mode 600.
pub fn write(path: &std::path::Path, argv: &[String], ok: bool, code: &str, ts: u64, ms: u64) {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let line = json!({"ts": ts, "args": redact(argv), "ok": ok, "code": code, "ms": ms});
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
    {
        // An older nomac made the file with the default mode: tighten it.
        let _ = f.set_permissions(std::fs::Permissions::from_mode(0o600));
        let _ = writeln!(f, "{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn hides_typed_text() {
        assert_eq!(
            redact(&s(&["do", "type", "hunter2", "--into", "Password"])),
            s(&["do", "type", "[redacted: 23 chars]"])
        );
        assert_eq!(
            redact(&s(&["--text", "do", "fill Email=\"a b\""])),
            s(&["--text", "do", "fill", "[redacted: 9 chars]"])
        );
        assert_eq!(
            redact(&s(&["x86sim", "set-value", "@e3", "secret"])),
            s(&["x86sim", "set-value", "[redacted: 10 chars]"])
        );
        assert_eq!(
            redact(&s(&["do", "--verify", "tap", "Sign in"])),
            s(&["do", "--verify", "tap", "Sign in"])
        );
        assert_eq!(redact(&s(&["look"])), s(&["look"]));
        assert!(redact(&[]).is_empty());
    }
}
