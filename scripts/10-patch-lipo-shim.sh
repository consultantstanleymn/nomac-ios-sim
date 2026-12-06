#!/usr/bin/env bash
# Fix "llvm-lipo: No such file or directory" (exit 127) in the CocoaPods "Embed Pods Frameworks" phase
# on hosts without LLVM. x86Sim 0.11.0 runs `llvm-lipo` by name and writes its shims again on every build,
# so link the Darwin SDK toolset's lipo as `llvm-lipo` next to the Swift toolchain's clang (on the build PATH).
# `nomac build` does the same step (patch lipo-path). Run as the sandbox user.
set -euo pipefail
command -v llvm-lipo >/dev/null 2>&1 && { echo "host has llvm-lipo: nothing to do"; exit 0; }
L="$HOME/.swiftpm/swift-sdks/darwin.artifactbundle/toolset/bin/lipo"
[ -x "$L" ] || { echo "no toolset lipo at $L (run x86sim dev setup sdk --xip ...)" >&2; exit 1; }
for d in "$HOME"/.local/share/x86sim-dev/toolchains/*/usr/bin; do
  [ -x "$d/clang" ] || continue
  if [ -L "$d/llvm-lipo" ] || [ ! -e "$d/llvm-lipo" ]; then ln -sfn "$L" "$d/llvm-lipo"; echo "linked $d/llvm-lipo"; fi
done
