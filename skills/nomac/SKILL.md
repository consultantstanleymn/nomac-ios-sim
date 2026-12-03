---
name: nomac
description: Test an iOS app in the x86Sim simulator on Linux with the nomac CLI. Use when asked to run, tap through, check or screenshot an iOS app on this Linux machine, or to build an Expo or SwiftUI app for the simulator without a Mac.
---

# nomac

`nomac` is a CLI over the x86Sim iOS simulator. Every command prints one JSON object `{ok, data|error, ms}`.
Exit codes: 0 ok, 1 assertion or action failed, 2 usage, 3 device busy, 4 timeout, 5 setup.

## The loop

1. `nomac status`. If the device is `off`, run `nomac up`. If it is unresponsive, run `nomac settle`, then try again.
2. `nomac run BUNDLE_ID` (or a `.app` path). Wait for `"ready":true`.
3. `nomac look`. Use `label` or `ref` as the target. `changed:false` means the screen is the same as the last look.
4. `nomac do tap "Label"`, `nomac do fill "Email=a@b.c" --submit`. The call is safe to repeat: after a timeout it checks the screen before it taps again.
5. `nomac expect "text" --timeout 20` after each step that matters.
6. `nomac shot out.png` for evidence.

## Build

`nomac build DIR` builds a throwaway copy of an Expo or SwiftUI app for the simulator and checks the SDK (`sdk27:true`).
Never run it on the real repository: it patches files. Pass `--entitlements FILE` to sign for keychain use.
A failed build lists the known fixes that match the log.

## Flows

Write one nomac command per line in a `.flow` file. Run `nomac test x.flow --junit out.xml`. It stops at the first failure.

## Rules

- The simulator is slow. Do not retry fast. After a timeout run `nomac settle`.
- Read the `hint` in an error. It names the next step.
- Never publish a screenshot with private app names. Set `NOMAC_DENY`; `shot` then refuses.
- There is no microphone, camera or ML Kit in the simulator.
- Stop processes by PID. Never set `CI=1` for Metro.
- Every call is logged to `~/.cache/nomac/trace.jsonl`.
