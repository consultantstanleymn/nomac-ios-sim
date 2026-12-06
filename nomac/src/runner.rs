//! Runs x86sim as the sandbox user with a hard timeout. Never hangs.
use crate::fail::*;
use crate::ver::{has_compact, parse_version};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

/// True when `v` has only letters, digits and `/._-`. Such a value is safe in a shell word.
pub fn safe(v: &str) -> bool {
    !v.is_empty()
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c))
}

/// Unpack a tar stream from stdin into the inbox. Fixed text: the inbox and the app name come
/// in as $1 and $2, never inside the script. Runs as the sandbox user, not as root.
const INBOX_SCRIPT: &str = r#"set -e
inbox="$1"; name="$2"
case "$name" in ""|.*|-*|*/*) echo "bad app name: $name" >&2; exit 2 ;; esac
mkdir -p -- "$inbox"
rm -rf -- "${inbox:?}/$name"
tar -x -f - -C "$inbox" --no-same-owner
[ -d "$inbox/$name" ]"#;

/// The places of the x86Sim VERSION file: in the extracted install, then next to the target of
/// the `~/.local/share/x86sim/cli` link. That link can point to a folder or to a file.
pub fn version_files(dir: &str, home: &str) -> Vec<PathBuf> {
    let mut v = vec![
        Path::new(dir).join("usr/share/x86sim/VERSION"),
        Path::new(dir).join("VERSION"),
    ];
    if let Ok(c) = std::fs::canonicalize(Path::new(home).join(".local/share/x86sim/cli")) {
        let base = if c.is_file() {
            c.parent().map(|p| p.to_path_buf())
        } else {
            Some(c)
        };
        if let Some(b) = base {
            if let Some(up) = b.parent() {
                v.push(up.join("VERSION"));
            }
            v.push(b.join("VERSION"));
        }
    }
    v
}

/// `version_files` for the sandbox user, as a fixed script ($1 install folder, $2 home).
const VERSION_SCRIPT: &str = r#"c=$(readlink -f -- "$2/.local/share/x86sim/cli" 2>/dev/null)
[ -n "$c" ] && [ -f "$c" ] && c=$(dirname -- "$c")
up=""; [ -n "$c" ] && up="$(dirname -- "$c")/VERSION" && c="$c/VERSION"
for f in "$1/usr/share/x86sim/VERSION" "$1/VERSION" "$up" "$c"; do [ -n "$f" ] && [ -f "$f" ] && [ -r "$f" ] && head -n 1 "$f" && exit 0; done; exit 1"#;

/// Check that `src` is an `.app` directory that the user who runs nomac can read.
/// Returns its canonical path and its file name.
pub fn check_app_dir(src: &str) -> Result<(PathBuf, String), Fail> {
    if src.starts_with('-') {
        return Err(Fail::usage(format!(
            "an app path cannot start with '-': {}",
            src
        )));
    }
    let p = std::fs::canonicalize(src)
        .map_err(|e| Fail::usage(format!("cannot read {}: {}", src, e)))?;
    if !p.is_dir() {
        return Err(Fail::usage(format!(
            "{} is not a directory: an app is a folder whose name ends in .app",
            src
        )));
    }
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    if !name.ends_with(".app") || name.starts_with('.') || name.starts_with('-') || !safe(&name) {
        return Err(Fail::usage(format!(
            "unsafe or wrong app name '{}': use letters, digits and ._- and end the name in .app",
            name
        )));
    }
    std::fs::read_dir(&p).map_err(|e| Fail::usage(format!("cannot read {}: {}", src, e)))?;
    Ok((p, name))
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

    /// Run the command. `secs` is the limit given to `timeout`: exit 124 or 137 is a nomac
    /// timeout only when that much time went by. A program that exits 124 by itself is not one.
    fn finish(&self, mut c: Command, secs: u64) -> Result<Out, Fail> {
        let t0 = std::time::Instant::now();
        let o = c
            .output()
            .map_err(|e| Fail::setup(format!("cannot start command: {}", e)))?;
        let fired = t0.elapsed() >= std::time::Duration::from_secs(secs);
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
        if (out.code == 124 || out.code == 137) && fired {
            return Err(
                Fail::timeout("command ran past its timeout and was stopped").hint(
                    "the device is slow; run `nomac settle`, then retry with a larger --timeout",
                ),
            );
        }
        Ok(out)
    }

    /// The test stand-in, under the same `timeout` as the real program.
    fn fake_cmd(f: &str, secs: u64) -> Command {
        let mut c = Command::new("timeout");
        c.args(["-k", "5", &secs.to_string(), f]);
        c
    }

    /// Run `x86sim --phone NAME <args>`.
    pub fn x86sim(&self, args: &[&str], secs: u64) -> Result<Out, Fail> {
        if let Some(f) = &self.fake {
            let mut c = Self::fake_cmd(f, secs);
            c.args(args);
            return self.finish(c, secs);
        }
        let script = format!(
            "export X86SIM_DARLING_MODE=userns HOME='{h}'; cd '{d}' && exec ./AppRun x86sim --phone '{p}' \"$@\"",
            h = self.home, d = self.dir, p = self.phone
        );
        self.finish(self.wrap(secs, &script, args), secs)
    }

    /// Run a shell script as the sandbox user. Positional args are $1...
    pub fn shell(&self, script: &str, args: &[&str], secs: u64) -> Result<Out, Fail> {
        if self.fake.is_some() {
            return Err(Fail::setup("shell is not available with NOMAC_FAKE"));
        }
        self.finish(self.wrap(secs, script, args), secs)
    }

    /// Start or stop the device: `x86sim-aot --device NAME sim start|stop`.
    pub fn sim(&self, action: &str, secs: u64) -> Result<Out, Fail> {
        if let Some(f) = &self.fake {
            let mut c = Self::fake_cmd(f, secs);
            c.args(["sim", action]);
            return self.finish(c, secs);
        }
        let script = format!(
            "export X86SIM_DARLING_MODE=userns HOME='{h}'; cd '{d}' && exec ./AppRun aot --device '{p}' sim \"$1\"",
            h = self.home, d = self.dir, p = self.phone
        );
        self.finish(self.wrap(secs, &script, &[action]), secs)
    }

    /// Copy an `.app` folder into `HOME/nomac-inbox` of the sandbox user and return the new path.
    /// The user who runs nomac reads the source with `tar -c`. The sandbox user writes the copy
    /// with `tar -x` (`sudo -n -u USER`). No step runs as root, and no path is put into a shell string.
    pub fn copy_to_inbox(&self, src: &str) -> Result<String, Fail> {
        let (p, name) = check_app_dir(src)?;
        let parent = p.parent().unwrap_or(Path::new("/"));
        let inbox = format!("{}/nomac-inbox", self.home);
        let mut tar = Command::new("tar")
            .arg("-c")
            .arg("-f")
            .arg("-")
            .arg("-C")
            .arg(parent)
            .arg("--")
            .arg(&name)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Fail::setup(format!("cannot start tar: {}", e)))?;
        let mut c = self.wrap(600, INBOX_SCRIPT, &[&inbox, &name]);
        if let Some(out) = tar.stdout.take() {
            c.stdin(Stdio::from(out));
        }
        let res = self.finish(c, 600);
        let tar_ok = tar.wait().map(|s| s.success()).unwrap_or(false);
        let o = res?;
        if o.code != 0 || !tar_ok {
            return Err(Fail::setup(format!(
                "could not copy the app to the sandbox inbox: {}",
                o.stderr.trim()
            ))
            .hint("the sandbox user must be able to run `sudo -n -u USER` without a password"));
        }
        Ok(format!("{}/{}", inbox, name))
    }

    /// A new private folder (mode 700) for one screenshot, owned by the user that runs x86sim:
    /// `HOME/.cache/nomac/shot.XXXXXX` (made with `mktemp -d` for the sandbox user).
    /// Remove it with `remove_temp_dir`.
    pub fn temp_dir(&self) -> Result<String, Fail> {
        let base = format!("{}/.cache/nomac", self.home);
        let d = match &self.user {
            None => {
                use std::os::unix::fs::DirBuilderExt;
                std::fs::create_dir_all(&base).map_err(|e| Fail::setup(e.to_string()))?;
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.subsec_nanos())
                    .unwrap_or(0);
                let mut made = None;
                for n in 0..20u32 {
                    let d = format!("{}/shot.{}{}{}", base, std::process::id(), nanos, n);
                    // create (not create_all) fails when the name exists: no one can plant it first.
                    if std::fs::DirBuilder::new().mode(0o700).create(&d).is_ok() {
                        made = Some(d);
                        break;
                    }
                }
                made.ok_or_else(|| Fail::setup(format!("cannot make a folder in {}", base)))?
            }
            Some(_) => {
                let o = self.finish(
                    self.wrap(
                        20,
                        r#"mkdir -p -- "$1" && mktemp -d -- "$1/shot.XXXXXX""#,
                        &[&base],
                    ),
                    20,
                )?;
                if o.code != 0 {
                    return Err(Fail::setup(format!(
                        "cannot make a folder in {}: {}",
                        base,
                        o.stderr.trim()
                    )));
                }
                o.stdout.trim().to_string()
            }
        };
        if !safe(&d) || !d.starts_with(&format!("{}/shot.", base)) {
            return Err(Fail::setup(format!("unexpected temp folder: {}", d)));
        }
        Ok(d)
    }

    /// Remove a folder that `temp_dir` made.
    pub fn remove_temp_dir(&self, d: &str) {
        let base = format!("{}/.cache/nomac/shot.", self.home);
        if !safe(d) || !d.starts_with(&base) || d.contains("..") {
            return;
        }
        match &self.user {
            None => {
                let _ = std::fs::remove_dir_all(d);
            }
            Some(_) => {
                let _ = self.finish(self.wrap(20, r#"rm -rf -- "$1""#, &[d]), 20);
            }
        }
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
        if self.user.is_none() {
            // Same user: read the files here. The fake (NOMAC_FAKE) takes this path too.
            for f in version_files(&self.dir, &self.home) {
                if let Some(v) = std::fs::read_to_string(&f)
                    .ok()
                    .and_then(|t| parse_version(t.lines().next().unwrap_or("")))
                {
                    return Some(v);
                }
            }
        } else if self.fake.is_none() {
            if let Ok(o) = self.shell(VERSION_SCRIPT, &[&self.dir, &self.home], 20) {
                if o.code == 0 {
                    if let Some(v) = parse_version(&o.stdout) {
                        return Some(v);
                    }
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
