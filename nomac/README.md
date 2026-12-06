# nomac

An agent-friendly CLI for the [x86Sim](https://github.com/x86sim/x86sim) iOS simulator on Linux.
One small static binary (about 500 KB). It wraps `x86sim`, so you do not need long environment prefixes,
and every command returns one JSON object with a fixed exit code.

    nomac up                         # start the device (refuses when memory is short)
    nomac run com.example.App        # install (if a .app path), launch, front, wait until ready
    nomac look                       # compact screen: app elements, rev, changed
    nomac do tap "Sign in" --verify  # act, and say if the screen changed
    nomac expect "Welcome" --timeout 20
    nomac shot out.png               # clean status bar, blocked if a denied name is on screen
    nomac sdk App.app                # prove which SDK a binary was built with

`do` verbs: tap, long-press, type, fill, drag, scroll, scroll-to, swipe, set-value, key, press, open, app, home, lock, openurl, terminate. `do` flags: `--verify`, `--unsafe`, `--timeout S`.
`build DIR` flags: `--entitlements F`, `--timeout S`. `nomac build --patches` lists the patches and their status.

## Output and exit codes

    {"ok":true,"data":{...},"ms":330}
    {"ok":false,"error":{"code":"assert","message":"...","hint":"..."},"ms":3494}

| Exit | Meaning |
|---|---|
| 0 | ok |
| 1 | assertion or action failed (`assert`, `action`, `redact`) |
| 2 | usage error |
| 3 | device busy or not answering |
| 4 | timeout (the command was stopped, it did not hang) |
| 5 | setup problem (sudo, sandbox user, missing tool) |

`--text` prints a short human form. `nomac help` lists every command.

## Why `look` is small

`x86sim snapshot --json` is about 330 bytes per element. `nomac look` keeps `ref`, `role`, `label`, `value`, `id`
and the tap point, and drops keyboard keys, the status bar and long hints (`--all`, `--hints` bring them back).
It adds `rev`, a hash of the screen. `changed` says if `rev` differs from the last `look`.
`rev` comes from x86Sim when its build sends one (`rev_source: x86sim`, added by x86Sim PR #173, merged), and from nomac's own hash otherwise.
Typical result: 13 elements in 1.5 KB.

## Setup

1. Install x86Sim in a sandbox user (see `../docs/WRITEUP.md`). Default user `iossim`, default device `work`.
2. Allow `sudo -n -u iossim` without a password for your login, or run nomac as that user.
   nomac never needs root. A sudoers rule limited to the sandbox user is enough. Edit it with `sudo visudo -f /etc/sudoers.d/nomac`:

       YOUR_LOGIN ALL=(iossim) NOPASSWD: ALL

   This rule lets your login run commands as `iossim` only, not as root.
   `nomac run PATH.app` copies the app into `/home/iossim/nomac-inbox`. Your login reads the app (`tar -c`) and `iossim` writes the copy (`tar -x`).
   The path must be a folder whose name ends in `.app` and has only letters, digits and `._-`. Your login must be able to read it.
3. `cargo build --release`, then copy `target/release/nomac` onto your PATH.
4. If x86Sim says "Apple's simulator parts" are missing, run `x86sim dev setup sdk --xip PATH_TO_Xcode.xip`. You download the .xip from Apple. `x86sim check` fails without this step.
5. `nomac doctor`. It prints the x86Sim version, the runtime build and the SDK. It warns when the version is not the tested one.

## x86Sim versions

nomac is tested with x86Sim 0.11.0 (`TESTED_X86SIM`). It also works with 0.8.x.
x86Sim 0.11.0 has no `version` command. nomac reads the `VERSION` file of the install (`usr/share/x86sim/VERSION`).
With 0.11.0, nomac asks for `snapshot --json --compact` and reads the common app, window and layer from the top of the answer.
`nomac look` output stays the same for both versions. Set `NOMAC_X86SIM_DIR` to the extracted AppImage folder.

Environment: `NOMAC_USER` (`-` for none), `NOMAC_X86SIM_DIR`, `NOMAC_PHONE`, `NOMAC_DENY` (comma list of names that must
not appear in a screenshot; also `~/.config/nomac/deny.txt`).
The deny check reads the accessibility text of the screen (labels, values, ids), not the pixels. It runs before and after the picture. `nomac x86sim screenshot` is refused, so use `nomac shot`.

## Measured (2026-12-03, MacBook Pro 2015, iPhone 15 Pro simulator, iOS 27.2)

| Item | Result |
|---|---|
| Flow `examples/sdk27-sample.flow` (run, expect, tap, expect, screenshot) | 20 of 20 passed |
| Time per flow | median 13.8 s, range 13.4 to 15.6 s |
| `look`, `status`, `expect` (idle machine) | about 0.2 to 0.4 s each |
| Tap | about 1 s |
| Binary size | about 540 KB |

Run it again with `nomac test examples/sdk27-sample.flow --junit out.xml`. The load was low (1 to 2). Under load 15 or more, calls are much slower; use `nomac settle`.

## Metro

    nomac metro /home/iossim/work/expo-sample   # Metro on 127.0.0.1:8081 only
    nomac metro --stop                          # stop it (by its PID, never by name)

`x86sim dev metro` listens on all interfaces (`*:8081`) and has no host option. `nomac metro` runs the same command
(`npx react-native start --port 8081`) with `--host 127.0.0.1`, as the sandbox user, with `CI` unset.
The log is `~/.cache/nomac/metro.log` of the sandbox user. The `nomac x86sim` passthrough refuses `dev metro` (except `--stop`).
`x86sim dev run` also starts a Metro on all interfaces for Debug builds. Start `nomac metro` first, or stop that Metro when you are done.

## Flow files and MCP

    nomac test login.flow --junit out.xml   # one nomac command per line, stops at the first failure
    nomac mcp                               # MCP server on stdio, 9 tools (same code as the CLI)

Add to Claude Code: `claude mcp add nomac -- nomac mcp`.

## Container for CI

`docker/Containerfile` builds an image (254 MB) with nomac only. x86Sim is downloaded on first run and its checksum is checked.
Apple's runtime and SDK are not in the image.

    podman build -f docker/Containerfile -t nomac .
    podman run --rm -it --device /dev/kvm --security-opt seccomp=unconfined --security-opt apparmor=unconfined \
        -v nomac-data:/home/sim:U nomac nomac-setup

Checked on 2026-12-03: the image builds, `nomac-setup` verifies and extracts x86Sim, and `x86sim check` passes (Darling runs without root)
except "Runtimes: none installed". NOT tested: downloading the 8 GB runtime and booting a phone inside the container.

## Tests

    cargo test        # 13 unit tests + 14 integration tests against a fake x86sim (no device needed)

Licence: MIT. nomac only runs the x86sim binary. It contains no x86Sim code (x86Sim is GPL-3).
