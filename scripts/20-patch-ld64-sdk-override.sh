#!/usr/bin/env bash
# Fix the launch crash "UIScene life cycle is required for apps built with this SDK" (SIGTRAP).
# The toolset ld64.lld trampoline records the new SDK version. This adds an override:
#   LINK_SDK_VERSION_OVERRIDE=26.4 x86sim dev build
set -euo pipefail
T="${1:-$HOME/.swiftpm/swift-sdks/darwin.artifactbundle/toolset/bin/ld64.lld}"
[ -f "$T.trampoline.orig" ] || cp "$T" "$T.trampoline.orig"
grep -q LINK_SDK_VERSION_OVERRIDE "$T" && { echo "already patched"; exit 0; }
grep -n 'sdk_version=' "$T" || { echo "no sdk_version= line found; edit by hand (see docs/PATCHES.md)"; exit 1; }
LAST=$(grep -n 'sdk_version=' "$T" | tail -1 | cut -d: -f1)
sed -i "${LAST}a [ -n \"\${LINK_SDK_VERSION_OVERRIDE:-}\" ] \&\& sdk_version=\$LINK_SDK_VERSION_OVERRIDE" "$T"
echo "patched $T (backup: $T.trampoline.orig). Check with: otool -l <binary> | grep -A4 LC_BUILD_VERSION"
