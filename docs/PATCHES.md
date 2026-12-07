# Patches and why

Status of every build patch on x86Sim 0.12.0 (and 0.11.0 where it differs). Retested on 2026-12-06 (0.11.0) with `examples/swiftui-sample` and
`examples/expo-sample` (Expo SDK 58.1.1, React Native 0.88.1, Swift 6.4.2, iPhoneSimulator 27.0 SDK).
Each patch was first tested without the old workaround. Build logs: see "Evidence" (log names from the W1-C run).

`nomac build` applies only the patches marked LIVE. It works in a throwaway copy of the app and keeps a `.orig`
file for each file it changes. `nomac build --patches` prints the same list.

Status words:

- LIVE: still needed. `nomac build` applies it. On 2026-12-07 `examples/swiftui-sample`, `examples/expo-sample` and one ML Kit Expo app were built on 0.12.0. The Expo sample was also built on 0.12.0 on 2026-12-07 (see V030 notes in RESULTS.md).
- LIVE BEFORE 0.12.0: needed on 0.11.0 and older. `nomac build` applies it only on those versions.
- OBSOLETE: the build works without it. Not applied.
- NOT RETESTED: not built today. The old status stays.

| # | Patch | Why | Status on 0.12.0 | Evidence | Upstream | Remove when |
|---|---|---|---|---|---|---|
| 1 | `EXPO_USE_PRECOMPILED_MODULES=0` | CocoaPods could not read the plists of Expo's precompiled xcframeworks | OBSOLETE | `pod install` and the full build pass without it (expo-build1, expo-build7) | none (fixed in x86Sim: GNU tar `--wildcards`) | removed from nomac on 2026-12-06 |
| 2 | expo-modules-jsi `create-stub-xcframework.sh` called plain `clang` | the stub dylib failed on Linux | OBSOLETE | Expo now calls `xcrun --sdk macosx clang`; x86Sim's `xcrun` shim runs it (expo-build1) | none (fixed in Expo) | removed |
| 3 | x86Sim `xcbuild.py` passed `-Xlinker -install_name` to the SwiftPM manifest link | Python xcbuild | OBSOLETE | xcbuild is Rust in 0.11.0; no `install_name` error in any build | none | removed |
| 4 | `ld-host`: Linux host links reach ld64.lld | SwiftPM links `Package.swift` manifests for Linux. clang finds x86Sim's `ld` shim, which always runs ld64.lld: `ld64.lld: error: unknown argument '--hash-style=gnu'`, `ld64.lld: error: must specify -arch` | LIVE BEFORE 0.12.0 (0.12.0: fixed upstream, nomac skips it) | fails in expo-build1 and expo-build2 (`[CP-User] Build ExpoModulesJSI xcframework`); passes in expo-build3 with the wrapper | draft UN-1 (x86Sim, plan U1) | x86Sim's `tool ld` sends GNU-style calls to the host linker |
| 5 | react-native-screens imports `"RCTAssert.h"` | header not found on non-Xcode builds | OBSOLETE | react-native-screens 4.30.1 compiles without a change (expo-build3) | none | removed |
| 6 | Expo macro tool is a macOS Mach-O (`Exec format error`) | the Swift macro tool could not run on Linux | OBSOLETE | x86Sim uses `@expo/modules-macros-linux-x64`; no `Exec format error` | none | removed |
| 7 | react-native-skia `SkiaWebGPUView.mm` import path | header import | NOT RETESTED | Skia is not in the samples | none | retest on a scratch copy with Skia |
| 8 | `mlkit-exclude`: ML Kit pods excluded | ld64.lld crashes when it links Google ML Kit objects | LIVE (when the app uses `@react-native-ml-kit/*`). 0.12.0 runs the model code, so `nomac build --mlkit link` ran an Expo ML Kit app end to end (1 run each for barcode and text recognition); `nomac build` links it by default on 0.12.0 and newer (`--mlkit exclude` opts out); older versions exclude it | 0.12.0: `--mlkit link` build 944 s, barcode and OCR ran; without the flag LLD 23.1.7 still crashes (link step re-run). Earlier: crash recorded on 0.8.1 | Root cause found on 2026-12-06: the ML Kit objects have no `MH_SUBSECTIONS_VIA_SYMBOLS` flag, and lld's relative method list code assumes one list per input section. Filed as [llvm/llvm-project#249535](https://github.com/llvm/llvm-project/issues/249535); fix drafted in #249536. Not LLVM 243558. Workaround: the link flag `-no_objc_relative_method_lists`. All ML Kit libraries link in isolation with it (57 MB dylib, lld 22.1.8). An app build with the flag passes (885 s) and the app launches. On 0.11.0 calls into ML Kit aborted in x86Sim's JIT (`sqrshl.4s`); SQRSHL was fixed in 0.12.0 (x86sim#216). `nomac build --mlkit link` is the opt-in | ld64.lld links ML Kit |
| 9 | `lipo-path`: no `llvm-lipo` on PATH | x86Sim's `lipo` shim runs `llvm-lipo` by name: `llvm-lipo: No such file or directory (os error 2)`, then `script phase '[CP] Embed Pods Frameworks' of ExpoSample failed (exit 127)` | LIVE (hosts without LLVM); retested on 0.12.0 (Expo sample): still needed | fails in expo-build6; passes in expo-build7 | plan U2 (x86Sim), not drafted yet | x86Sim's `tool lipo` uses the SDK toolset `lipo` |
| 10 | `LINK_SDK_VERSION_OVERRIDE=26.4` | old SDK 26 workaround for the UIScene trap | OBSOLETE | replaced by the UIScene patch on 2026-12-03 | none | removed (`scripts/20-patch-ld64-sdk-override.sh` deleted) |
| 11 | Reanimated FadeIn `settled=true` | delayed fades did not settle | NOT RETESTED (app side) | the samples have no delayed `entering` animation | none | not a build patch |
| 12 | `entitlements`: sign with an entitlements file | keychain calls fail: `Keychain error -34018` (SwiftUI), `A required entitlement is not present.` (expo-secure-store) | ON REQUEST. On 0.12.0 an xtool app gets a default ad hoc signature with `application-identifier`, and the keychain works without a file (F6 passes). Use `--entitlements FILE` (or `entitlementsPath` in xtool.yml) for extra entitlements. Expo keychain on 0.12.0 (expo-secure-store): works without a file too (1 run) | F6 fails without it, passes with `Sample.entitlements` (SwiftUI); Expo keychain screen saves and reads with `simulator.entitlements` | draft UN-4 (x86Sim, plan U4) | Retested on 0.12.0: not needed for the keychain |
| 13 | `ui reduce_motion`, `reduce_transparency` | stable screenshots | KEEP as a test default | settings, not a build patch | none | none |
| new | `uiscene`: SceneDelegate and scene manifest | iOS 27 refuses to launch an app built with the 27 SDK without the UIScene life cycle | LIVE only when missing; retested on 0.12.0 (Expo sample): still needed | Expo SDK 58 templates have `SceneDelegate.swift` (`ExpoAppSceneDelegate`) and `UISceneDelegateClassName`, so nomac skips it. The old check missed this and added a second `SceneDelegate` (`error: invalid redeclaration of 'SceneDelegate'`, expo-build5); fixed | none | all supported Expo templates have a scene delegate |
| new | `dev-launcher-sdk-gate` | expo-dev-launcher 58.1.0 gates the iOS 27.1 API `axisBehavior` with `compiler(>=6.4)`, which also matches the 27.0 SDK: `error: cannot find 'axisBehavior' in scope` | LIVE (when the file matches); retested on 0.12.0 (Expo sample): still needed | fails in expo-build3; passes after the patch | fixed upstream: [expo/expo#53668](https://github.com/expo/expo/pull/53668), merged 2026-11-17. NOT VERIFIED: which expo-dev-launcher release has it (58.1.0 did not) | Expo uses `canImport(SwiftUICore, _version: 8.0.85)` |
| new | `expo-scan-timeout` | expo-modules-autolinking 58.1.0 stops the `@ExpoModule` scan after 5000 ms: `` `ExpoModulesMacros scan-modules` timed out after 5000 ms ``, then `script phase '[Expo] Configure project' of ExpoSample failed (exit 1)` | LIVE (when the file matches); retested on 0.12.0 (Expo sample): still needed | warning in expo-build1, failure in expo-build4; no scan timeout in 4 later builds with the limit at 120 s (expo-build5 to 7, expo-clean) | draft UN-5 (Expo) | Expo makes the limit configurable or larger |

## Fixed upstream in x86Sim 0.12.0

x86Sim 0.12.0 (released 2026-12-07) has the fixes for six of our reports. We retested each one on 0.12.0 on 2026-12-07 (evidence in [RESULTS.md](RESULTS.md)).

| Report | What | Retest on 0.12.0 |
|---|---|---|
| [x86sim#213](https://github.com/x86sim/x86sim/issues/213) | `fill` refused a SwiftUI text field | fixed: 5 of 5 fills landed in the right field |
| [x86sim#214](https://github.com/x86sim/x86sim/issues/214) | simulator builds had no entitlements (keychain error -34018) | fixed: the keychain flow passes without `--entitlements` for the xtool sample and for the Expo sample (expo-secure-store, 1 run each) |
| [x86sim#215](https://github.com/x86sim/x86sim/issues/215) | the `ld` shim sent Linux host links (Swift package manifests) to ld64.lld | fixed: clang link and `swift package dump-package` both pass without the nomac wrapper |
| [x86sim#216](https://github.com/x86sim/x86sim/issues/216) | the JIT lacked `SQRSHL` and `UQRSHL`, so ML Kit aborted | fixed: ML Kit barcode and text recognition both ran (1 run each) |
| [x86sim#217](https://github.com/x86sim/x86sim/issues/217) | the resources step failed on read-only ML Kit files (mode 0555) | fixed: the step passes on 0555 files, 4 of 4 |
| [x86sim#218](https://github.com/x86sim/x86sim/issues/218) | a launch lost to the SpringBoard restart after `locale` | fixed: `device locale` waits for the restart (median 39 s). 10 of 10 relaunches worked (before: 1 lost in 30) |

Still open on 0.12.0: the ML Kit linker crash. The toolset `ld64.lld` is now LLD 23.1.7. It still crashes without `-no_objc_relative_method_lists`, so nomac keeps that flag ([llvm/llvm-project#249535](https://github.com/llvm/llvm-project/issues/249535)).

## Where each LIVE patch lives

| Patch | What `nomac build` changes |
|---|---|
| ld-host (x86Sim before 0.12.0 only) | writes an `ld` wrapper next to the Swift toolchain's `clang` (`~/.local/share/x86sim-dev/toolchains/*/usr/bin/ld`, marker `nomac:ld-host`). x86Sim writes its PATH shims again at the start of every `dev build`, so a patch in the shim does not last |
| lipo-path | links `~/.swiftpm/swift-sdks/darwin.artifactbundle/toolset/bin/lipo` as `llvm-lipo` in the same toolchain directory, only when the host has no `llvm-lipo` |
| uiscene | `ios/*/AppDelegate.swift` and `ios/*/Info.plist` of the copy, only when no scene delegate exists |
| dev-launcher-sdk-gate | `node_modules/expo-dev-launcher/ios/SwiftUI/Navigation/DevLauncherToolbar.swift` of the copy |
| expo-scan-timeout | `node_modules/expo-modules-autolinking/build/platforms/apple/moduleScanner.js` of the copy |
| mlkit-exclude | writes `react-native.config.js` in the copy when the app uses `@react-native-ml-kit/*` |
| entitlements | signs the built `.app` with `rcodesign --entitlements-xml-file FILE` |

To undo the two toolchain changes: delete the `ld` file that has the `nomac:ld-host` marker and the `llvm-lipo`
link. NOT VERIFIED: whether `x86sim dev setup repair` removes them. `nomac build` adds them again when they are missing.
