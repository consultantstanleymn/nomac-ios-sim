---
name: nomac
description: Build, run and test an iOS app in the x86Sim simulator on Linux with the nomac CLI. Use when asked to run, tap through, assert on or screenshot an iOS app on a Linux machine, or to build an Expo, React Native or SwiftUI app for the simulator without a Mac.
---

# nomac

nomac is a command-line and MCP layer over the x86Sim iOS simulator on Linux. Every command prints one JSON object: `{ok, data|error, ms}`.
Exit codes: 0 ok, 1 assertion or action failed, 2 usage, 3 device busy, 4 timeout, 5 setup problem.

## Start the phone

1. Run `nomac status`. If `device` is `off`, run `nomac up`. A boot takes minutes.
2. If the device does not answer, run `nomac settle`. Then try again.
3. If setup is wrong, run `nomac doctor`. It names the next fix.

## The loop: run, look, do, expect, shot

1. `nomac run BUNDLE_ID` (or a `.app` path). Wait for `"ready":true`.
2. `nomac look`. Read `elements`. Use `label` or `ref` as the target.
3. `nomac do tap "Label"` or `nomac do fill "Email=a@b.c" --submit`. Add `--verify` to learn if the screen changed.
4. `nomac expect "text" --timeout 20` after each step that matters.
5. `nomac shot out.png` to keep evidence.

All `do` verbs: tap, long-press, type, fill, drag, scroll, scroll-to, swipe, set-value, key, press, open, app, home, lock, openurl, terminate. Flags: `--verify`, `--unsafe`, `--timeout S`.

## Build

`nomac build DIR` builds a throwaway copy of an Expo, React Native or SwiftUI app for the simulator. It checks the SDK. Never run it on your real repository, because it patches files. A failed build lists known fixes that match the log.

## Flows

Write one nomac command per line in a `.flow` file. Run `nomac test x.flow --junit out.xml`. It stops at the first failure.

## Save tokens

- Use `nomac look`. It is compact. Use `--all` or `--hints` only when you need more.
- Check `changed`. If it is `false`, the screen is the same. Do not read it again.
- Use `expect` instead of `look` when you only need to know if text is there.
- Use `settle` after a timeout. Do not retry fast.

## Handle errors

- Read `error.hint`. It says the next step.
- Exit 1: the check or action failed. Look at the screen, then change the plan.
- Exit 3 or 4: the device is busy or slow. Run `nomac settle`, then try once more.
- Exit 5: setup problem. Run `nomac doctor`.

## Rules

- The simulator is slow on CPU drawing. A tap can take seconds. On the test host with x86Sim 0.11.0 and an AOT image: boot 87 s, tap plus screenshot median 0.72 s, phone memory 3.34 GB at boot (docs/RESULTS.md, single runs).
- There is no camera. There is no microphone by default. Google ML Kit runs on x86Sim 0.12.0 or newer. `nomac build` links it by default there (`--mlkit exclude` leaves it out); older versions exclude it.
- Set `NOMAC_DENY` to a list of private names. `shot` then refuses to save a screen that shows them. The check reads the accessibility text (labels, values, ids), not the pixels. A name inside a picture is not found. `nomac x86sim screenshot` is refused, so use `nomac shot`.
- Stop processes by PID. Do not set `CI=1` for Metro.
- nomac does not ship Apple files. The user downloads them. See docs/LEGAL.md.
- Every call is logged to `~/.cache/nomac/trace.jsonl` (mode 600). Text typed with `type`, `fill` and `set-value` is not logged, only its length.
