# Measured results

Every number on this page was measured on 2026-12-06 on the host below. The one exception is the 0.8.1 column of
the table "x86Sim 0.8.1 versus 0.11.0", which was measured on 2026-12-02 and 2026-12-03 on the same host.
Numbers from other hosts are not here. Where a value comes from one run only, the table says so.

## Host and versions

| Item | Value |
|---|---|
| Host | MacBook Pro (mid 2015), Intel Core i7-4770HQ (4 cores, 8 threads), 15 GiB RAM, zram swap 8 GiB |
| OS | Fedora 44, kernel 7.3.3 |
| Drawing | CPU (Mesa lavapipe). No GPU acceleration |
| x86Sim | 0.11.0 (AppImage, extracted), AOT image built |
| Device | iPhone 15 Pro, iOS 27.2 (24B8117) |
| SDK | iPhoneSimulator 27.0 (from Xcode 27 .xip), Swift 6.4.2 |
| nomac | 0.1.0 crate version, git main after the 2026-12-06 commits (device verb, patch registry) |
| Expo sample | Expo SDK 58.1.1, React Native 0.88.1, expo-dev-client 58.0.22 |

## x86Sim 0.8.1 versus 0.11.0

Same host, same device (iPhone 15 Pro, iOS 27.2 24B8117). Single runs, except where a cell gives more.
Source: the W1-A upgrade measurement log of 2026-12-06 (`W1A-RESULT.md`, kept by the maintainer, not in this repository).
The 0.8.1 values were measured on 2026-12-02 and 2026-12-03. The 0.11.0 values were measured on 2026-12-06.
The load average was 11 to 15 during the 0.11.0 boots (the host was busy).

| Item | x86Sim 0.8.1 | x86Sim 0.11.0, no AOT image | x86Sim 0.11.0, AOT image |
|---|---|---|---|
| Boot to home screen (`wait home`) | 268 s | 127 s | 87 s |
| Phone memory (phone scope) | 4 to 5 GB | 6.4 GB (peak 6.66 GB) | 3.34 GB (20 s after boot) |
| Tap plus screenshot (includes the CLI start) | 7 s | median 1.15 s (3 runs: 1.15, 0.86, 1.39 s) | median 0.72 s (3 runs: 0.73, 0.72, 0.72 s) |

The AOT image build took 73 s. Phone memory grows with use: see the next tables (5.9 GB after about 75 minutes, peak 10.4 GB).

## Builds (`nomac build`)

| Build | Result | Time |
|---|---|---|
| swiftui-sample, first build | pass, SDK 27.0, minos 27.0 | 17.0 s |
| expo-sample, clean copy (npm install, prebuild, pod install, 906 build steps, sign) | pass in one run, all live patches applied | 16 min 54 s (1 run) |
| expo-sample, build again after a full build (no source change) | pass | 15.2 s (1 run) |

The first expo-sample builds failed, one problem at a time. The failures and the patches are in `docs/PATCHES.md`.

## Phone

| Item | Value |
|---|---|
| `nomac up`, phone off to home screen (AOT image) | 87 s (1 run, first boot of the day); F1 below: median 59.7 s in 10 runs |
| Phone memory (cgroup `MemoryCurrent` of the phone scope, includes page cache) | 5.9 GB current, 10.4 GB peak, after about 75 min of builds and flows |
| First install and launch of swiftui-sample | 262 s (Expo build ran at the same time); a reinstall later: 100 s |
| First install and launch of expo-sample (dev client screen) | 94 s; a reinstall later: 79 s |
| App relaunch after `device locale` | median 54 s (16 relaunches, 20 to 67 s); 3 more did not show the app within 300 s (F8) |
| Fast Refresh, file edit to new text on screen | median 0.64 s (20 edits in F5) |

## Live flows (10 runs each)

Times are wall time for the whole flow, from `nomac test` start to end. p90 is the nearest-rank value.
Flow files are in `flows/`. One phone, no build at the same time.

| Flow | App | Passed | Median | p90 | Min to max |
|---|---|---|---|---|---|
| F1 cold to ready (`down`, `up`, expect home) | none | 10/10 | 59.7 s | 60.3 s | 59.3 to 63.0 s |
| F2 form | swiftui-sample | 10/10 | 28.3 s | 28.9 s | 24.3 to 33.8 s |
| F3 list (item 40 of 60) | swiftui-sample | 10/10 | 21.2 s | 21.7 s | 19.8 to 22.7 s |
| F4 deep link | swiftui-sample | 10/10 | 16.9 s | 17.3 s | 16.7 to 17.6 s |
| F4 deep link | expo-sample | 10/10 | 16.7 s | 17.5 s | 14.5 to 19.5 s |
| F5 Expo dev client + Fast Refresh (final version) | expo-sample | 10/10 | 21.0 s | 39.5 s | 20.7 to 45.7 s |
| F6 keychain (app signed with entitlements) | swiftui-sample | 10/10 | 34.6 s | 34.8 s | 33.9 to 36.1 s |
| F7 permission + location | swiftui-sample | 10/10 | 14.5 s | 15.2 s | 13.7 to 16.6 s |
| F8 appearance + locale | swiftui-sample | 7/10 | 110.3 s | 357.0 s | 83.4 to 371.0 s |

Notes:

- Each flow except F1 starts with `nomac run` (terminate, launch, wait for elements). That step took 10.5 to 21.5 s
  (median 10.9 s) in 30 runs of F2 to F4.
- F5: Fast Refresh, from the file edit to the new text found on screen, took 0.45 to 0.98 s (median 0.64 s, 20 edits).
  A first version of F5 passed 5 of 10: the edited route file also exported a constant, so Metro sometimes did a full
  reload and the app went back to the first tab. The final sample does not export the constant (see
  `examples/expo-sample/src/app/(tabs)/tests.tsx`).
- F8: the 3 failures are the same step. After `device locale`, the relaunched app showed no elements within 300 s.
  The 16 relaunches after a locale change that passed took 20 to 67 s (median 54 s).
- The load average was 4 to 8 during the runs, from the phone's own processes. No build ran.

## x86Sim 0.12.0 retest (2026-12-07)

Same host (MacBook Pro mid 2015, i7-4770HQ, 15 GiB), phone iPhone 15 Pro, iOS 27.2. nomac 0.2.0 binary through a sandbox user (the nomac 0.3.0 binary then ran `doctor`, a swiftui-sample build and flows F2, F6 and F8 once each on 0.12.0: all passed). The host was often busy (load 9 to 14, an Expo build ran beside some flows), so times are slower than the quiet-host numbers above. Evidence was kept in a local scratch folder; the numbers below are copied from it.

| Item | 0.11.0 | 0.12.0 |
|---|---|---|
| First boot, AOT image rebuilt | 87 s | 82 s (1 run, load 14) |
| After the upgrade | n/a | the AOT image is stale (codegen changed). `x86sim aot update` says `nothing to pre-translate yet`; `x86sim aot --jc ~/.cache/x86sim/jc-<build> build` rebuilds it in 65 s. Simulator builds also need `x86sim dev setup toolchain` (649 s) and `dev setup repair` (19 s) |
| swiftui-sample `nomac build` | 17 s | 15 s |
| Flows F1 to F8 | all pass, 10 of 10 | F1, F2, F4, F6, F7, F8 pass once; F3 failed while an Expo build ran |
| F8 (appearance and locale), quiet host | 7 of 10 pass; flow median 110 s | 5 of 5 pass; flow median 122 s |
| Relaunch after a locale change | median 54 s, 1 lost launch in 30 | median 21 s, 0 lost in 10 |
| F3 list scroll, quiet host | 10 of 10 | 5 of 5 (median 20 s). Under an Expo build: 3 of 5 (guess: a race with scroll momentum; 0.11.0 was never tried under load) |
| ML Kit barcode and text recognition | the app aborts (`unimplemented instruction 4ebd5e10`, `sqrshl.4s`) | both ran |
| `nomac build --mlkit link` | 885 s | 944 s (flows ran at the same time) |

Expo sample on 0.12.0 with the nomac 0.3.0 binary (2026-12-07, single runs):

- Default `nomac build`: 662 s, passed. `ld-host` skipped; `lipo-path`, the dev-launcher gate and the scan-timeout patch applied; `uiscene` skipped (the Expo SDK 58 template has a scene delegate).
- With the original dev-launcher file the build fails (`cannot find 'axisBehavior' in scope`). With the original autolinking file it fails (`scan-modules timed out after 5000 ms`, 2 of 2 runs). Both patches are still needed.
- The host has no `llvm-lipo`; `x86sim tool lipo` fails without nomac's link on PATH (`llvm-lipo: No such file or directory`, rc 127). The link is still needed on a host without LLVM. Not seen: the Embed Pods phase calling it in this build.
- Expo keychain (expo-secure-store) saves, survives a relaunch and reads back without `--entitlements`. The app is signed with `application-identifier` only.
- F5 dev client and Fast Refresh pass (reload about 1 s). F4 deep link passes on the Expo app only when no other installed app owns the same `sample://` scheme; with SwiftUISample installed the link went to SwiftUISample.
- In the Tests tab the first tap on a link after a launch did nothing three times; a second tap worked (cause not checked).

Not tested on 0.12.0: a build without nomac's `llvm-lipo` link, and microphone input.

## What does not work yet

Observed on 0.12.0 (2026-12-07), unless a line says otherwise.

| Area | What happens | Workaround |
|---|---|---|
| Camera | No camera. swiftui-sample shows `Camera: none`: `AVCaptureDevice.default(for: .video)` returns nil. Apple's simulator has no camera either | Use the photo library (`x86sim addmedia FILE`) and an image picker |
| Microphone | NOT TESTED today. x86Sim's docs say input is silence unless the phone starts with `X86SIM_AUDIO=1`, which records the host microphone | Start the phone with `X86SIM_AUDIO=1` |
| Google ML Kit | Works on x86Sim 0.12.0 (1 run each): barcode `[{"value":"HELLO-MLKIT-42","format":256}]` in 1.8 s, text recognition `HELLO MLKIT 42` in 0.7 s. Needs `nomac build --mlkit link` (944 s build). The linker still crashes without `-no_objc_relative_method_lists` (LLD 23.1.7). On 0.11.0 any ML Kit call killed the app (no `SQRSHL` in the JIT). The camera is still missing, so ML Kit reads images, not live video | Use `nomac build --mlkit link` and give the app an image |
| Keychain | Works on 0.12.0 for an xtool app without `--entitlements` (F6 passes). On 0.11.0: `SecItemAdd` returned -34018. Expo keychain also works on 0.12.0 without a file (1 run) | On 0.11.0 use `nomac build --entitlements FILE` |
| `do fill` on SwiftUI text fields | Works on 0.12.0 (5 of 5). On 0.11.0 `fill` stopped with `the focus is on SwiftUI.UIKitTextField` | On 0.11.0 use `nomac do type TEXT --into FIELD` |
| Deep links | iOS asks `Open in "App"?` for a custom scheme. The low-level `openurl` shows no change in the app | `nomac device open URL` taps Open for you |
| Expo dev client | The launcher shows `Searching for development servers...` and does not connect by itself | open `exp+SLUG://expo-development-client/?url=http%3A%2F%2Flocalhost%3A8081` (`flows/f5-expo-dev-client.flow`) |
| `nomac look` | shows app elements only. A system alert on top (for example the deep-link prompt) is not in its output | `nomac x86sim snapshot` shows the system part |
| Metro | `x86sim dev metro` and the Metro that `x86sim dev run` starts listen on all interfaces (`*:8081`) | use `nomac metro DIR`: it binds Metro to 127.0.0.1:8081. Stop it with `nomac metro --stop` |
| Relaunch after a language change | On 0.12.0 `device locale` waits for the SpringBoard restart (median 39 s, up to 80 s on a loaded host) and the relaunch takes about 21 s (10 of 10). On 0.11.0: median 54 s and 3 of 10 F8 runs failed | none needed on 0.12.0 on a quiet host (10 of 10; one run under load took 71 to 80 s for `locale`). On a loaded host give `device locale` time: nomac allows 300 s |
| Builds on a busy host | Expo's module scan stops after 5000 ms (2 of the first 4 Expo builds) | `nomac build` raises the limit to 120 s |
| react-native-skia, Reanimated delayed `entering` | NOT TESTED today | none |
