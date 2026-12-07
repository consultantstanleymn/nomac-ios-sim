# Flows

Live test flows for `examples/swiftui-sample` and `examples/expo-sample`. A flow file has one `nomac` command on
each line. `#` starts a comment. `nomac test FILE` stops at the first failed step and prints JSON
(`--junit OUT.xml` writes a junit file).

| Flow | App | What it proves |
|---|---|---|
| `f1-cold-to-ready.flow` | none | the phone stops, starts cold and shows the home screen |
| `f2-form.flow` | swiftui-sample | type into two fields, tap Save, see "Saved" |
| `f3-list.flow` | swiftui-sample | scroll a 60-item list to item 40, open it |
| `f4-deep-link.flow` | swiftui-sample | `sample://detail/7` opens item 7 |
| `f4-deep-link-expo.flow` | expo-sample | the same deep link in the Expo app (Metro must run; uninstall swiftui-sample first, it also owns `sample://`) |
| `f5-expo-dev-client.flow` + `f5-expo-hot-reload.sh` | expo-sample | the dev client loads the bundle from Metro; an edit shows by Fast Refresh |
| `f6-keychain.flow` | swiftui-sample | a keychain item stays after a relaunch (x86Sim before 0.12.0: build with `--entitlements`) |
| `f6-keychain-expo.flow` | expo-sample | the same with expo-secure-store (Metro must run; uninstall swiftui-sample first; passed once on 0.12.0 without `--entitlements`) |
| `f7-location.flow` | swiftui-sample | location permission without a prompt, a set position reaches the app |
| `f8-appearance-locale.flow` | swiftui-sample | dark mode and French reach the app, then light mode and English again |

## Before you run them

1. Copy the sample to a folder that the sandbox user can read, then build it:
   `nomac build /home/iossim/work/swiftui-sample --entitlements /home/iossim/work/swiftui-sample/Sample.entitlements`.
2. Start the phone (`nomac up`) and install the app once (`nomac run PATH/TO/App.app --bundle ID`).
3. For the Expo flows: `nomac metro DIR`. It binds Metro to 127.0.0.1:8081 only. Stop it with `nomac metro --stop`. Do not set `CI=1`: it turns off Fast Refresh.

## Repeat a flow

`flows/bench.sh FLOW N OUT_DIR [ARGS...]` runs a flow N times and prints the pass count, the median and the p90
time (nearest rank). A `.sh` flow gets ARGS, for example:

    flows/bench.sh flows/f2-form.flow 10 out/
    flows/bench.sh flows/f5-expo-hot-reload.sh 10 out/ /home/iossim/work/expo-sample

Measured numbers are in `docs/RESULTS.md`.
