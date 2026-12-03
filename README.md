# nomac-ios-sim

**iOS simulation. No macOS.**

Run a React Native / Expo app in a real iOS 27.2 simulator on Linux. No Mac, no Xcode app, no cloud.
This repo holds the small scripts, templates and notes from getting an Expo SDK 57 app to build, sign,
install, log in and run on a 2015 MacBook running Fedora, using x86Sim 0.8.1,
the xtool Darwin Swift SDK and CocoaPods.

```
Linux  ->  x86Sim (Darling + arm64-to-x86 translation + Metal-to-Vulkan)  ->  iOS 27.2 simulator  ->  your app
```

## Status

Worked on one machine (Fedora 44, Haswell 2.2 GHz, 15 GiB RAM, CPU drawing). The scripts are small
extracts of the manual steps. Read each one before you run it. They are not tested as a standalone installer.

| Works | Does not work |
|---|---|
| Build, sign, install, launch | Microphone, camera |
| Metro, hot reload, login with TOTP | ML Kit scanning (pods excluded) |
| Drive the UI from the shell (snapshot, tap, type) | Some Reanimated animations stall |
| Local backend with real data | Slow input: taps take 10 to 80 s |

## Quick start

1. `scripts/00-create-sandbox-user.sh` : locked-password sandbox user. x86Sim is young, GPL and unaudited.
2. As that user, extract x86Sim, `source scripts/env.sh`, then `xs x86sim check` and `xs x86sim dev setup`.
3. Copy `templates/react-native.config.js` into a throwaway copy of your app. Run `xs x86sim dev pod ios install`.
4. `scripts/10-patch-lipo-shim.sh`. Add the UIScene life cycle to the app: `templates/SceneDelegate.swift` and `templates/uiscene-manifest.plist.fragment`.
5. `xs x86sim dev build`. The binary records SDK 27.0. No override is needed.
6. `scripts/30-sign-and-install.sh App.app templates/ent.plist` (edit the plist first).
7. `scripts/40-simulator-settings.sh`, then `xs x86sim dev metro ./app`.

Full story, facts table, failure lookup and agent runbook: [docs/WRITEUP.md](docs/WRITEUP.md).
Patch list: [docs/PATCHES.md](docs/PATCHES.md).
Blog post: https://stanley-n.com/ios-on-linux/

## nomac: a CLI for agents

`nomac/` is a small Rust CLI over x86Sim: JSON output, fixed exit codes, `run`, `look`, `do`, `expect`, `shot`, `sdk`. See [nomac/README.md](nomac/README.md) and [nomac/AGENTS.md](nomac/AGENTS.md).

## For agents

Plain-text index: https://stanley-n.com/llms.txt. Start with `docs/WRITEUP.md`, section "Runbook for agents".
Rules: patch only a throwaway copy, never set `CI=1` for Metro, stop processes by PID, drive the UI with snapshots.

## Notes

You supply the iOS SDK from an Xcode download you make yourself. Nothing from Apple is stored here.
MIT licence.
