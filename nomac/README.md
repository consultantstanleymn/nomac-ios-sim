# nomac

An agent-friendly CLI for the [x86Sim](https://github.com/x86sim/x86sim) iOS simulator on Linux.
One small static binary (about 500 KB). It wraps `x86sim`, so you do not need long environment prefixes,
and every command returns one JSON object with a fixed exit code.

    nomac run com.example.App        # install (if a .app path), launch, front, wait until ready
    nomac look                       # compact screen: app elements, rev, changed
    nomac do tap "Sign in" --verify  # act, and say if the screen changed
    nomac expect "Welcome" --timeout 20
    nomac shot out.png               # clean status bar, blocked if a denied name is on screen
    nomac sdk App.app                # prove which SDK a binary was built with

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
Typical result: 13 elements in 1.5 KB.

## Setup

1. Install x86Sim in a sandbox user (see `../docs/WRITEUP.md`). Default user `iossim`, default device `work`.
2. Allow `sudo -n -u iossim` without a password for your login, or run nomac as that user.
3. `cargo build --release`, then copy `target/release/nomac` onto your PATH.
4. `nomac doctor`.

Environment: `NOMAC_USER` (`-` for none), `NOMAC_X86SIM_DIR`, `NOMAC_PHONE`, `NOMAC_DENY` (comma list of names that must
not appear in a screenshot; also `~/.config/nomac/deny.txt`).

## Tests

    cargo test        # 9 unit tests + 7 integration tests against a fake x86sim (no device needed)

Licence: MIT. nomac only runs the x86sim binary. It contains no x86Sim code (x86Sim is GPL-3).
