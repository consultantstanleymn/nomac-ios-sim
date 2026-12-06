# Licences and credits

nomac code, scripts, templates, docs and samples are MIT. Copyright (c) 2026 Stanley Sujith Nelavala. See [../LICENSE](../LICENSE).

nomac does not copy code, docs or images from x86Sim. Check each project's own repository for its current licence. The table lists what we know. Where we are unsure, we say so.

## GPL boundary

x86Sim is GPL-3.0. nomac is a separate program. It starts `x86sim` with arguments (argv) and reads its JSON output. It does not link x86Sim code. It does not contain x86Sim code. Users download x86Sim from its own releases page. We believe this keeps the MIT licence of nomac valid. This is our reading, not legal advice.

If you copy x86Sim code into nomac, that file must become GPL-3.0.

## Projects nomac uses or credits

| Project | Role | Licence (as we understand it) |
|---|---|---|
| [x86Sim](https://github.com/x86sim/x86sim) and its contributors | The simulator engine nomac drives | GPL-3.0. Check its repository and its NOTICE file. |
| Darling | Darwin layer inside x86Sim | GPL-3 with parts under APSL-2.0, BSD and MIT |
| dynarmic | arm64 to x86 translation inside x86Sim | 0BSD |
| metal2vulkan | Metal to Vulkan layer inside x86Sim | GPL-2.0-or-later OR LGPL-3.0-or-later (per the x86Sim NOTICE) |
| Mesa lavapipe | CPU Vulkan drawing | MIT |
| rcodesign (apple-platform-rs) | Code signing on Linux | MPL-2.0 |
| xtool | Swift build tools and Darwin SDK for Linux | MIT |
| ipsw | Apple firmware and runtime tools | MIT |
| Swift toolchain | Compiler for the SwiftUI sample | Apache-2.0 |
| CocoaPods | Dependency manager for React Native iOS builds | MIT |
| Expo | App framework used by the Expo samples | MIT |

x86Sim, Darling, dynarmic, metal2vulkan, Mesa lavapipe, rcodesign and ipsw run inside the x86Sim AppImage or its tools. nomac does not ship them.

## Apple files

The iOS runtime, the Xcode SDK and Xcode.xip belong to Apple. nomac does not ship or host them. You download them yourself. See [LEGAL.md](LEGAL.md).
