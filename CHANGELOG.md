# Changelog

## 0.4.0 (2026-12-07)

- `nomac build` now links Google ML Kit by default on x86Sim 0.12.0 and newer, when the app uses `@react-native-ml-kit/*`. Before, ML Kit was left out unless you passed `--mlkit link`. Use `--mlkit exclude` to leave it out. x86Sim 0.11.0 and older still exclude it by default, because the app aborts on the first ML Kit call there. The linker flag `-no_objc_relative_method_lists` is still added.

## 0.3.1 (2026-12-07)

- The keychain hint no longer says Expo needs `--entitlements` on x86Sim 0.12.0: the Expo sample (expo-secure-store) saves and reads without a file (1 run).
- `nomac help` showed 0.2.0. It now shows the crate version.
- Docs: the Expo sample was built on 0.12.0 (662 s). The dev-launcher gate, scan-timeout and `lipo-path` patches are still needed; `uiscene` is skipped on the Expo SDK 58 template. Details in `docs/RESULTS.md`.

## 0.3.0 (2026-12-07)

- Works with x86Sim 0.12.0 and 0.11.0 and 0.8.x (fallbacks kept). x86Sim 0.12.0 was retested with nomac 0.2.0. The 0.3.0 binary then ran once on 0.12.0: `doctor` (no warning), `build` of swiftui-sample (ld-host skipped) and flows F2, F6 and F8, all passed. The other 0.3.0 changes (junit warning, `dev status` check, AOT hint) have unit tests only. `nomac doctor` now warns when the version is not 0.12.0.
- x86Sim 0.12.0 fixed six of our reports. On 0.12.0 nomac skips the `ld-host` wrapper (an existing one stays and does no harm), and its hints no longer ask for `--entitlements` (xtool apps) or `type --into` (SwiftUI fields). `device locale` waits for the SpringBoard restart. The ML Kit `chmod` in the Podfile template and the `run` relaunch retry stay (harmless). The old handling stays for 0.11.0.
- Google ML Kit model code runs on 0.12.0 (barcode and text recognition, one run each). `nomac build --mlkit link` is the way to use it. The default still excludes ML Kit. The linker flag `-no_objc_relative_method_lists` is still needed.
- Fixed: `nomac build` called `x86sim dev pod DIR ios install`, which CocoaPods rejects (`Unknown command: 'ios'`). It now calls `x86sim dev pod DIR/ios install`.
- `nomac doctor` reads `x86sim dev status` and fails with the fix commands when it says `simulator builds: not ready`. It also prints the AOT build command when there is no AOT image (not a failure: boots are slow without it).
- `nomac device locale` waits up to 300 s (x86Sim itself waits up to 120 s).
- `nomac test --junit OUT`: when the junit file cannot be written, the flow result is kept and a `warning` is added.

## 0.2.3 (2026-12-06)

- `nomac run` starts the app again when it is not running 30 s after the first front request. A language change restarts SpringBoard and kills the app, and one lost launch request left `run` waiting for 300 s (1 hang in 30 relaunches, measured). Tested: 16 more relaunches after language changes, all passed. The lost-launch case did not come up again, so the new relaunch step is covered by a unit test only.
- `nomac device locale` now says that the language change restarts SpringBoard and that the next `run` takes about 50 s.

## 0.2.2 (2026-12-06)

- `nomac build --mlkit link`: links Google ML Kit into a simulator build (adds `-no_objc_relative_method_lists` and writable pods to the Podfile). The default stays to exclude ML Kit, because x86Sim 0.11.0 cannot run its model code.
- A build error now shows the first `FAILED:` block, not the last lines of the log. New known failure: `xcbuild: Permission denied`.
- `nomac metro` starts `expo start --dev-client --localhost` for Expo apps, which have no `react-native start`. It stops waiting when Metro exits and shows the end of its log.

## 0.2.1 (2026-12-06)

- Published to crates.io (`cargo install nomac`). The build templates now live inside the crate, so the package builds on its own.
- No behaviour change.

## 0.2 (quiet release, 2026-12)

- Works with x86Sim 0.11.0. nomac also works with 0.8.x.
- nomac reads the version from the install `VERSION` file, because 0.11.0 has no `version` command.
- `look` asks x86Sim for a compact snapshot and reads the shared fields from the top of the answer. Output stays the same for both versions.
- `doctor` checks the x86Sim version, the runtime build and the SDK. It names the SDK setup step when `check` fails.
- JSON `listapps` output is supported.
- Docs rewritten: README, agent guide, skill, llms.txt, legal note, licences, troubleshooting.

## 0.1 (2026-12-03)

- First version: `up`, `down`, `status`, `doctor`, `settle`, `run`, `look`, `do`, `expect`, `shot`, `build`, `test`, `mcp`, `sdk`.
- Flow runner with JUnit output. MCP server with 8 tools.
- Container file for CI. It holds no Apple files.
