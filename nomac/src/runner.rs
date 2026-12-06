//! Runs x86sim as the sandbox user with a hard timeout. Never hangs.
use crate::fail::*;
use crate::ver::{has_compact, parse_version};
use serde_json::Value;
use std::cell::RefCell;
use std::process::Command;

pub struct Out {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub struct Runner {
    pub user: Option<String>,
    pub dir: String,
    pub home: String,
    pub phone: String,
    /// Test hook: run this program instead of x86sim (NOMAC_FAKE).
    pub fake: Option<String>,
    /// Cached x86Sim version (outer None: not asked yet; inner None: unknown).
    ver: RefCell<Option<Option<String>>>,
}

fn safe(v: &str) -> bool {
    !v.is_empty()
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c))
}

impl Runner {
    pub fn from_env() -> Result<Self, Fail> {
        let me = std::env::var("USER").unwrap_or_default();
        let user = match std::env::var("NOMAC_USER") {
            Ok(u) if u.is_empty() || u == "-" => None,
            Ok(u) => Some(u),
            Err(_) => {
                if me != "iossim" && std::path::Path::new("/home/iossim").exists() {
                    Some("iossim".to_string())
                } else {
                    None
                }
            }
        };
        let home = std::env::var("NOMAC_HOME").unwrap_or_else(|_| match &user {
            Some(u) => format!("/home/{}", u),
            None => std::env::var("HOME").unwrap_or_default(),
        });
        let dir = std::env::var("NOMAC_X86SIM_DIR")
            .unwrap_or_else(|_| format!("{}/dl/squashfs-root", home));
        let phone = std::env::var("NOMAC_PHONE").unwrap_or_else(|_| "work".into());
        for (n, v) in [("home", &home), ("dir", &dir), ("phone", &phone)] {
            if !safe(v) {
                return Err(Fail::usage(format!("unsafe characters in {}: {}", n, v)));
            }
        }
        if let Some(u) = &user {
            if !safe(u) {
                return Err(Fail::usage("unsafe characters in NOMAC_USER"));
            }
        }
        Ok(Runner {
            user,
            dir,
            home,
            phone,
            fake: std::env::var("NOMAC_FAKE").ok(),
            ver: RefCell::new(None),
        })
    }

    fn wrap(&self, secs: u64, script: &str, args: &[&str]) -> Command {
        let mut c;
        if let Some(u) = &self.user {
            c = Command::new("sudo");
            c.args(["-n", "-u", u]);
            c.args([
                "timeout",
                "-k",
                "5",
                &secs.to_string(),
                "bash",
                "-c",
                script,
                "_",
            ]);
        } else {
            c = Command::new("timeout");
            c.args(["-k", "5", &secs.to_string(), "bash", "-c", script, "_"]);
        }
        c.args(args);
        c
    }

    fn finish(&self, mut c: Command) -> Result<Out, Fail> {
        let o = c
            .output()
            .map_err(|e| Fail::setup(format!("cannot start command: {}", e)))?;
        let out = Out {
            code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        };
        if out.stderr.contains("a password is required")
            || out.stderr.contains("not in the sudoers")
        {
            return Err(Fail::setup("sudo needs a password for the sandbox user")
                .hint("allow `sudo -n -u iossim` without a password, or run nomac as that user"));
        }
        if out.code == 124 || out.code == 137 {
            return Err(
                Fail::timeout("command ran past its timeout and was stopped").hint(
                    "the device is slow; run `nomac settle`, then retry with a larger --timeout",
                ),
            );
        }
        Ok(out)
    }

    /// Run `x86sim --phone NAME <args>`.
    pub fn x86sim(&self, args: &[&str], secs: u64) -> Result<Out, Fail> {
        if let Some(f) = &self.fake {
            let mut c = Command::new(f);
            c.args(args);
            return self.finish(c);
        }
        let script = format!(
            "export X86SIM_DARLING_MODE=userns HOME='{h}' EXPO_USE_PRECOMPILED_MODULES=0; cd '{d}' && exec ./AppRun x86sim --phone '{p}' \"$@\"",
            h = self.home, d = self.dir, p = self.phone
        );
        self.finish(self.wrap(secs, &script, args))
    }

    /// Run a shell script as the sandbox user. Positional args are $1...
    pub fn shell(&self, script: &str, args: &[&str], secs: u64) -> Result<Out, Fail> {
        if self.fake.is_some() {
            return Err(Fail::setup("shell is not available with NOMAC_FAKE"));
        }
        self.finish(self.wrap(secs, script, args))
    }

    /// Start or stop the device: `x86sim-aot --device NAME sim start|stop`.
    pub fn sim(&self, action: &str, secs: u64) -> Result<Out, Fail> {
        if let Some(f) = &self.fake {
            let mut c = Command::new(f);
            c.args(["sim", action]);
            return self.finish(c);
        }
        let script = format!(
            "export X86SIM_DARLING_MODE=userns HOME='{h}'; cd '{d}' && exec ./AppRun aot --device '{p}' sim \"$1\"",
            h = self.home, d = self.dir, p = self.phone
        );
        self.finish(self.wrap(secs, &script, &[action]))
    }

    /// Read a file the sandbox user wrote, then delete it.
    pub fn take_file(&self, path: &str) -> Result<Vec<u8>, Fail> {
        if !safe(path) {
            return Err(Fail::usage("unsafe path"));
        }
        let mut c = match &self.user {
            Some(u) => {
                let mut c = Command::new("sudo");
                c.args(["-n", "-u", u, "cat", path]);
                c
            }
            None => {
                let mut c = Command::new("cat");
                c.arg(path);
                c
            }
        };
        let o = c.output().map_err(|e| Fail::setup(e.to_string()))?;
        if !o.status.success() {
            return Err(Fail::new("io", 1, format!("cannot read {}", path)));
        }
        if self.user.is_none() {
            let _ = std::fs::remove_file(path);
        } else {
            let _ = self.shell("rm -f \"$1\"", &[path], 20);
        }
        Ok(o.stdout)
    }

    /// The installed x86Sim version. 0.11.0 has no `version` command, so read the VERSION file
    /// of the install first (next to the app, or behind the `cli` link). Older builds answer `version`.
    pub fn version(&self) -> Option<String> {
        if let Some(v) = self.ver.borrow().as_ref() {
            return v.clone();
        }
        let v = self.read_version();
        *self.ver.borrow_mut() = Some(v.clone());
        v
    }

    fn read_version(&self) -> Option<String> {
        if self.fake.is_some() {
            let o = self.x86sim(&["version"], 20).ok()?;
            return if o.code == 0 {
                parse_version(&o.stdout)
            } else {
                None
            };
        }
        let script = r#"for f in "$1/usr/share/x86sim/VERSION" "$1/VERSION" "$2/.local/share/x86sim/cli/../VERSION"; do [ -r "$f" ] && head -n 1 "$f" && exit 0; done; exit 1"#;
        if let Ok(o) = self.shell(script, &[&self.dir, &self.home], 20) {
            if o.code == 0 {
                if let Some(v) = parse_version(&o.stdout) {
                    return Some(v);
                }
            }
        }
        let o = self.x86sim(&["version"], 30).ok()?;
        if o.code == 0 {
            parse_version(&o.stdout)
        } else {
            None
        }
    }

    pub fn snapshot(&self, secs: u64) -> Result<Value, Fail> {
        // 0.11.0 and newer: ask for the small one-line JSON. An unknown version tries it once, then falls back.
        let want_compact = self.version().map(|v| has_compact(&v)).unwrap_or(true);
        let mut o = if want_compact {
            self.x86sim(&["snapshot", "--json", "--compact"], secs)?
        } else {
            self.x86sim(&["snapshot", "--json"], secs)?
        };
        if want_compact
            && o.code != 0
            && parse_json(&o.stdout).is_none()
            && !format!("{}{}", o.stdout, o.stderr).contains(" is off")
        {
            o = self.x86sim(&["snapshot", "--json"], secs)?;
        }
        let all = format!("{}{}", o.stdout, o.stderr);
        if all.contains(" is off") {
            return Err(Fail::new(
                "device_off",
                EXIT_BUSY,
                format!("device {} is off", self.phone),
            )
            .hint("run `nomac up` (a phone needs 4 to 5 GB of free memory)"));
        }
        parse_json(&o.stdout).ok_or_else(|| {
            Fail::new("device", EXIT_BUSY, "snapshot did not return JSON").hint(
                o.stderr
                    .lines()
                    .next()
                    .unwrap_or("device may be booting or hung; try `nomac settle`"),
            )
        })
    }
}

pub fn parse_json(s: &str) -> Option<Value> {
    let start = s.find('{')?;
    serde_json::from_str(&s[start..]).ok()
}
