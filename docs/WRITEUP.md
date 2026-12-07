# An iOS simulator on Linux, with no Mac anywhere

Author: Stanley Sujith Nelavala. Published 2026-12-02. Canonical: https://stanley-n.com/ios-on-linux/
Summary: Run an Expo SDK 57 / React Native 0.86 app in an iOS 27.2 simulator on Fedora Linux with x86Sim 0.8.1, xtool, CocoaPods and rcodesign. No Mac, no Xcode app, no Apple ID for the runtime download. Includes a failure lookup table and an ordered runbook.

## Facts at a glance

For readers and for agents. Every value below was measured or read on the machine.

| Item | Value |
|----|----|
| Machine | MacBook Pro mid 2015, Haswell 2.2 GHz, 15 GiB RAM, Intel Iris Pro 5200, Fedora 44 |
| Simulator | x86Sim 0.8.1 (Darling in userns mode, no root), iOS 27.2 build 24B8117 |
| Device | iPhone 15 Pro, about 4 GB RAM in use, CPU drawing |
| App | Expo SDK 57, React Native 0.86, Reanimated 4.5 |
| Toolchain | Swift 6.4.2, xtool 1.22.2, CocoaPods 1.16.2, rcodesign |
| Downloads | x86Sim AppImage 264 MB, iOS runtime 8.3 GB (27 GB unpacked) |
| Speed | Tap plus screenshot about 7 s. Metro bundled 6,295 modules in 5.6 s. |
| Apple ID needed | no, for the runtime download |
| Mac needed | no |

## The short answer

Apple only ships the iOS Simulator inside Xcode, and Xcode only runs on macOS. The usual Linux advice is to rent a Mac in the cloud. That was not an option here: I wanted everything local.

The path that worked uses three parts:

- **x86Sim.** It runs an iOS simulator runtime on Linux. It uses Darling for the Darwin layer, dynarmic to translate arm64 code to x86, and a Metal-to-Vulkan layer for graphics.
- **xtool and the Darwin Swift SDK.** They give a Linux machine the compilers and SDK to build for iOS.
- **CocoaPods plus a few shims.** The shims fix the places where Linux tools differ from the Mac tools that the React Native build expects.

I ran the simulator as a separate sandbox user, because it is a large binary that I had not audited.

## Paths I looked at first

| Path | Verdict |
|----|----|
| x86Sim | Worked. Young project, GPL, built with agents, no build attestation, so I ran it as a sandbox user. |
| macOS VM in QEMU | Expo SDK 57 needs Xcode 26.4 or newer. About 90 GB of disk and no GPU path on this Intel chip. Rejected. |
| xtool alone | Builds Swift packages and installs to a real iPhone. No CocoaPods, no React Native, no Linux simulator. |
| Darling, touchHLE, old QEMU iOS | Cannot run a current iOS app. |
| Cloud simulators and rented Macs | Work, but not local. |
| Expo web, Android emulator | Good stand-ins. They are not iOS. |

The sandbox user has a locked password and cannot read my home directory. I forced Darling into `userns` mode with `X86SIM_DARLING_MODE=userns`, so no root install was needed. The machine check passed, with one warning: the Iris GPU lacks Vulkan features, so the phone draws on the CPU.

## The build, in order

    # 1. Start the simulator device (iPhone 15 Pro, iOS 27.2 runtime)
    x86sim --phone work snapshot

    # 2. Install pods, build for the simulator, sign, install
    x86sim dev pod ios install
    # ... build ...
    rcodesign sign --entitlements-xml-file ent.plist RxApp.app
    x86sim --phone work install RxApp.app

    # 3. Start Metro (never with CI=1) and point the app at the local stack.
    #    x86sim dev metro listens on all interfaces (*:8081). `nomac metro ./app` binds to 127.0.0.1 only.
    x86sim dev metro ./app

    # 4. Drive the UI from the shell
    x86sim --phone work tap "button:Log in"
    x86sim --phone work type "123456" --into @e12

The commands look simple. Getting there took many small fixes. Each one was a place where a tool assumed a Mac.

## What broke, and the fix

| Symptom | Cause and fix |
|----|----|
| pod install errors | Plist parsing differed on Linux. Patched the scripts the pods call. |
| Linker segfault | Two Google ML Kit pods crash the Linux linker. I excluded them from autolinking for the simulator build only. |
| llvm-lipo not found | A build script phase expected it. I changed the lipo shim to fall back to the toolset copy. |
| Crash at launch (SIGTRAP) | iOS 27 requires apps linked against the iOS 27 SDK to use the scene life cycle. First I faked an older SDK version in the linker (26.4). Later I did the real fix: a `SceneDelegate` and a scene manifest. The app now links as SDK 27.0 and launches. |
| Keychain error | The secure store needs a keychain entitlement. I signed the app ad hoc with rcodesign and an entitlements file. |
| Blank login card | A delayed Reanimated fade never finished in the simulator. I made it settle at once, in the sandbox copy only. |
| Message bar invisible | The native blur view hid its children. Turning on Reduce Transparency gives the opaque fallback. |
| Linux manifest link fails | x86Sim passes `-Xlinker -install_name` to SwiftPM, which also applies it to the host link. Move it to `-Xswiftc -Xlinker`. |
| Host links go to ld64.lld | The `ld` shim sent every call to ld64.lld. Pass GNU-style calls to `/usr/bin/ld.bfd`. |
| Precompiled pod plists unreadable | CocoaPods on Linux cannot read the Expo SDK 57 xcframework plists. Set `EXPO_USE_PRECOMPILED_MODULES=0`. |
| Stub xcframework link error | `create-stub-xcframework.sh` in expo-modules-jsi called plain clang. Patch it to copy an arm64 dylib. |
| Header not found | react-native-screens and Skia import headers in a way Linux does not resolve. Use `<React/RCTAssert.h>` and fix the Skia import. |
| Exec format error on a macro plugin | The Expo Swift macro tool shipped as a macOS binary. Build `ExpoModulesMacros-tool` for Linux from source. |
| Link reuses old pods | After a change to `react-native.config.js`, run `x86sim dev pod ios install` before the build. |

Every patch lives in a throwaway sandbox copy of the app. The real repository stayed untouched.

## Running the real login on a local stack

My first run pointed at a shared test environment. That blocked the login, because I could not read the TOTP secret there.

So I moved the whole backend to my laptop: an auth service, the asset API, Postgres, a local DynamoDB stand-in and a mail sink. The auth service signs tokens with a throwaway key, and I know the TOTP secret. A small script prints the current code.

With the secret under my control, the full flow worked: password, TOTP, home screen with live counts, and every list screen reading real rows.

Everything ran locally. No data left the machine.

## Testing an assistant feature in the simulator

The app has a chat assistant with a rule-based mode that needs no model. I used it to test a hard case: look up an asset, then say "create a work order for it".

- The lookup returned the right record from the local database.
- "It" bound to the asset I had just discussed.
- The assistant asked for the two missing fields in one message.
- It created the work order, and I confirmed the row through the API.

The test also found bugs I would not have seen from the code. Spoken-style tags such as "a c one oh three" are not understood in the rule-based mode. It asks for a facility even when the asset exists in only one. The new order got a junk description. The confirm card showed no summary. These are now on my fix list.

## Limits

- **No microphone or camera.** Voice and scanning need a real phone.
- **No model-backed assistant modes.** I tested only the rule-based mode.
- **Slow input.** Taps take from 10 to 80 seconds. Some do not register.
- **Memory.** The simulated phone uses about 4 GB of RAM.
- **Animations.** Some animation libraries stall, so I could not judge motion.
- **Ahead-of-time translation.** The pre-translation step fails for most chunks. The device runs without it.
- **Young tool.** x86Sim is new, GPL, and has no build attestation. Review it and sandbox it.

It is a good tool for logic, navigation, login flows and data. It does not replace a device for audio, camera or feel.

## Runbook for agents

This section is written for coding agents. A plain Markdown copy is at [/ios-on-linux/index.md](/ios-on-linux/index.md). The site index for agents is [/llms.txt](/llms.txt).

### Preconditions

- Linux with glibc 2.39 or newer, SSE4.1, POPCNT, CX16.
- At least 8 GB RAM (16 GB advised) and 45 GB free disk.
- Unprivileged user namespaces enabled.
- An Xcode xip that you downloaded yourself, for the iOS SDK.

### Environment for every command

    X86SIM_DARLING_MODE=userns
    HOME=/home/iossim
    EXPO_USE_PRECOMPILED_MODULES=0        # build time
    EXPO_PUBLIC_APP_ENV=development       # Metro time
    EXPO_PUBLIC_*_API_BASE=http://localhost:PORT/...

### Ordered steps with checks

    # 1 machine check. Expect: all ok, one GPU warning.
    ./AppRun x86sim check

    # 2 toolchain and runtime. Expect: iOS 27.2 runtime present.
    ./AppRun x86sim dev setup

    # 3 boot. Expect: SpringBoard screenshot.
    ./AppRun aot --device work sim start
    ./AppRun x86sim --phone work screenshot home.png

    # 4 build. Expect: Debug-iphonesimulator/App.app
    ./AppRun x86sim dev pod ios install
    ./AppRun x86sim dev build   # records SDK 27.0 once the app has a SceneDelegate

    # 5 sign, then install. Expect: app icon on the home screen.
    rcodesign sign --entitlements-xml-file ent.plist App.app
    ./AppRun x86sim --phone work install App.app

    # 6 simulator settings that avoid stalls
    ./AppRun x86sim --phone work ui reduce_motion on
    ./AppRun x86sim --phone work ui reduce_transparency on

    # 7 JS. Do not set CI=1. Stop Metro with --stop, never pkill -f.
    # This Metro listens on all interfaces (*:8081). `nomac metro ./app` binds to 127.0.0.1 only.
    ./AppRun x86sim dev metro ./app

    # 8 drive and verify
    ./AppRun x86sim --phone work launch --terminate-running-process com.example.app
    ./AppRun x86sim --phone work snapshot
    ./AppRun x86sim --phone work tap "button:Log in"
    ./AppRun x86sim --phone work type TEXT --into @e12 --clear
    ./AppRun x86sim --phone work key return

### Entitlements file

    application-identifier       = TEAMID.com.example.app
    keychain-access-groups       = [ TEAMID.com.example.app ]
    aps-environment              = development

### Failure lookup

| Message | Action |
|----|----|
| UIScene life cycle is required | Add `SceneDelegate` and the scene manifest (see `nomac/templates/`). |
| A required entitlement is not present | Sign with the entitlements file, then reinstall. |
| llvm-lipo: not found, exit 127 | Point the lipo shim at the toolset lipo. |
| ld64.lld segfault | Exclude the ML Kit pods in `react-native.config.js`, then run pod install. |
| Only part of a screen renders | Check delayed Reanimated animations and blur views. Turn on reduce motion and reduce transparency. |
| Tap did not register | Take a snapshot first. Use element refs. Wait 10 to 80 s. Retry once. |
| Stray character in a field | Use `type ... --clear --into`. The keyboard overlay can catch taps. |

### Rules that saved time

- Keep patches in a throwaway copy of the app. Save a `.orig` of each file.
- Run a local backend where you own the auth secrets. Then TOTP and token flows are testable.
- Drive the UI with accessibility snapshots, not coordinates.
- Never wait with a long foreground sleep. Poll in a short loop.

## Credits

**x86Sim** makes the simulator possible. **[xtool](https://github.com/xtool-org/xtool)** provides the Swift toolchain path. **Darling** and **dynarmic** do the hard work underneath.

Earlier case studies on this site: [a voice tutor built on Linux](/aurelia-ios/) and [openGym](/opengym-ios/).

## SDK 27 proof (2026-12-03)

Two apps were built against `iPhoneSimulator27.0.sdk` from Xcode 27 and run in the iOS 27.2 simulator on Linux.
Neither uses a linker override.

| App | What it shows | Binary header |
|----|----|----|
| `examples/swiftui-sample` (SwiftUI) | Liquid Glass card and `.glassProminent` button, `UIDevice.systemVersion` = 27.2 | `LC_BUILD_VERSION sdk 27.0 minos 27.0` |
| Expo SDK 57 / RN 0.86 dev client | Launches to the dev launcher, no SIGTRAP | `sdk 27.0` (minos 16.5) |

Check it yourself: `llvm-objdump --macho --private-headers App | grep -A4 LC_BUILD_VERSION`.
Screenshot: `docs/img/sdk27-liquid-glass.png`.
