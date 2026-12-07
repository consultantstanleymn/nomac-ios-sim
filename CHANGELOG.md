# Changelog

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
