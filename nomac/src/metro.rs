//! `nomac metro DIR [--stop]`: start Metro for a React Native / Expo app, bound to 127.0.0.1.
//! `x86sim dev metro` listens on all interfaces (`*:8081`) and has no host option, so nomac
//! starts Metro itself with the same command plus `--host 127.0.0.1`.
use crate::args::{take_flag, take_val};
use crate::fail::*;
use crate::runner::Runner;
use serde_json::json;
use std::time::{Duration, Instant};

pub const PORT: u16 = 8081;

/// Runs as the sandbox user. $1 is the app folder. Prints the PID of the new Metro session.
pub const START_SCRIPT: &str = r#"d="$1"
[ -f "$d/package.json" ] || { echo "not a React Native / Expo app (no package.json): $d" >&2; exit 2; }
if (exec 3<>/dev/tcp/127.0.0.1/8081) 2>/dev/null; then echo "something already answers on localhost:8081" >&2; exit 3; fi
m="$HOME/.cache/nomac"; mkdir -p -- "$m"
cd -- "$d" || exit 2
# CI=1 turns off Fast Refresh.
unset CI
export BROWSER=none EXPO_NO_TELEMETRY=1
# The Expo template has no @react-native-community/cli, so `react-native start` cannot run there.
if grep -q '"expo"' package.json; then
  # Node resolves "localhost" to ::1 on some hosts; Expo's --localhost binds that name, so ask for IPv4 first.
  export NODE_OPTIONS="--dns-result-order=ipv4first"
  setsid npx expo start --dev-client --localhost --port 8081 > "$m/metro.log" 2>&1 < /dev/null &
else
  setsid npx react-native start --host 127.0.0.1 --port 8081 > "$m/metro.log" 2>&1 < /dev/null &
fi
echo $! > "$m/metro.pid"
echo $!"#;

/// Runs as the sandbox user. $1 is the PID. Prints "up", or "down" and the last lines of the Metro log.
pub const ALIVE_SCRIPT: &str = r#"if kill -0 "$1" 2>/dev/null; then echo up; else echo down; tail -n 6 "$HOME/.cache/nomac/metro.log" 2>/dev/null; fi"#;

/// Runs as the sandbox user. Stops the Metro session that START_SCRIPT made, by its PID.
pub const STOP_SCRIPT: &str = r#"m="$HOME/.cache/nomac"; p=$(cat "$m/metro.pid" 2>/dev/null)
case "$p" in ""|*[!0-9]*) rm -f -- "$m/metro.pid"; echo "no Metro started by nomac"; exit 0 ;; esac
# Still the session that START_SCRIPT made (a session leader with this PID), not a reused PID.
if [ "$(ps -o sid= -p "$p" 2>/dev/null | tr -d ' ')" = "$p" ]; then
  kill -TERM -- "-$p" 2>/dev/null || kill -TERM "$p"; echo "stopped $p"
else
  echo "process $p is gone"
fi
rm -f -- "$m/metro.pid""#;

fn answers() -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], PORT));
    std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_ok()
}

pub fn cmd_metro(r: &Runner, args: &mut Vec<String>) -> R {
    let stop = take_flag(args, "--stop");
    let secs: u64 = match take_val(args, "--timeout") {
        None => 180,
        Some(v) => v
            .parse()
            .map_err(|_| Fail::usage("--timeout needs a number"))?,
    };
    if stop {
        let o = r.shell(STOP_SCRIPT, &[], 30)?;
        return Ok(json!({"stopped": true, "output": o.stdout.trim()}));
    }
    let dir = args.first().cloned().ok_or_else(|| {
        Fail::usage(
            "metro needs the app folder, for example: nomac metro /home/iossim/work/expo-sample",
        )
    })?;
    if dir.starts_with('-') {
        return Err(Fail::usage(format!("unknown option '{}'", dir)));
    }
    let o = r.shell(START_SCRIPT, &[&dir], 60)?;
    if o.code != 0 {
        return Err(Fail::new("metro", 1, o.stderr.trim().to_string())
            .hint("the folder must be readable by the sandbox user; stop an old Metro with `nomac metro --stop`"));
    }
    let pid = o.stdout.trim().to_string();
    let t0 = Instant::now();
    while !answers() {
        let st = r.shell(ALIVE_SCRIPT, &[&pid], 20)?;
        if st.stdout.trim_start().starts_with("down") {
            let log: String = st
                .stdout
                .trim_start()
                .trim_start_matches("down")
                .trim()
                .to_string();
            return Err(Fail::new(
                "metro",
                1,
                format!("Metro exited before it answered: {}", log),
            )
            .hint("read ~/.cache/nomac/metro.log of the sandbox user"));
        }
        if t0.elapsed() >= Duration::from_secs(secs) {
            return Err(Fail::timeout(format!(
                "Metro did not answer on 127.0.0.1:{} within {}s",
                PORT, secs
            ))
            .hint("read ~/.cache/nomac/metro.log of the sandbox user; stop it with `nomac metro --stop`"));
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    Ok(
        json!({"pid": pid, "bind": format!("127.0.0.1:{}", PORT), "url": format!("http://localhost:{}", PORT), "log": "~/.cache/nomac/metro.log (sandbox user)"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metro_binds_to_loopback_only() {
        assert!(START_SCRIPT.contains("--host 127.0.0.1 --port 8081"));
        assert!(!START_SCRIPT.contains("0.0.0.0"));
        assert!(START_SCRIPT.contains("unset CI"));
        // The Expo branch binds "localhost": it must resolve to 127.0.0.1, which answers() checks.
        assert!(START_SCRIPT.contains("expo start --dev-client --localhost"));
        assert!(START_SCRIPT.contains("--dns-result-order=ipv4first"));
        // Stop by PID (the session), never by name.
        assert!(STOP_SCRIPT.contains("kill -TERM -- \"-$p\""));
        assert!(!STOP_SCRIPT.contains("pkill"));
    }
}
