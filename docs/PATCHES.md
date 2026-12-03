# Patches and why

Keep every patch in a throwaway copy of the app and save a `.orig` first. Do not commit these to the real app.

| Problem | Patch |
|---|---|
| CocoaPods cannot read Expo SDK 57 precompiled xcframework plists | `EXPO_USE_PRECOMPILED_MODULES=0` |
| `expo-modules-jsi` `create-stub-xcframework.sh` calls plain clang | copy an arm64 dylib instead |
| x86Sim `xcbuild.py` passes `-Xlinker -install_name`, which SwiftPM also applies to the host manifest link | pass it as `-Xswiftc -Xlinker` |
| The `ld` shim sends every call to ld64.lld, which breaks Linux host links | send GNU-style calls to `/usr/bin/ld.bfd` |
| react-native-screens imports `"RCTAssert.h"` | `<React/RCTAssert.h>` |
| Skia `SkiaWebGPUView.mm` header import | fix the import path |
| Expo Swift macro tool is a macOS Mach-O binary (exec format error) | build `ExpoModulesMacros-tool` for Linux from source (swift-syntax 602) |
| ld64.lld segfault on ML Kit | `templates/react-native.config.js`, then pod install |
| `llvm-lipo: not found`, exit 127 | `scripts/10-patch-lipo-shim.sh` |
| SIGTRAP "UIScene life cycle is required" (iOS 27 and SDK 27) | Real fix: add a `UIWindowSceneDelegate` and `UIApplicationSceneManifest` (`templates/SceneDelegate.swift`, `templates/uiscene-manifest.plist.fragment`). The old workaround, `scripts/20-patch-ld64-sdk-override.sh` with `LINK_SDK_VERSION_OVERRIDE=26.4`, is no longer needed. |
| Keychain "required entitlement is not present" | `scripts/30-sign-and-install.sh` |
| Blank cards, hidden message bar | `scripts/40-simulator-settings.sh`; also make delayed Reanimated fades settle in the sandbox copy |
