#!/usr/bin/env bash
# Fix "llvm-lipo: not found" (exit 127) in the CocoaPods "Embed Pods Frameworks" phase.
# Makes the x86Sim lipo shim fall back to the lipo in the Darwin Swift SDK toolset.
set -euo pipefail
SHIM="${1:-$HOME/.local/share/x86sim/app/0.8.1/external/omarchy-apple-dev/flutter/shims/lipo}"
[ -f "$SHIM.orig" ] || cp "$SHIM" "$SHIM.orig"
cat > "$SHIM" <<'SH'
#!/usr/bin/env bash
SDKB=${DARWIN_SDK_BUNDLE:-$HOME/.swiftpm/swift-sdks/darwin.artifactbundle}
if command -v llvm-lipo >/dev/null 2>&1; then exec llvm-lipo "$@"; fi
exec "$SDKB/toolset/bin/lipo" "$@"
SH
chmod +x "$SHIM"
echo "patched $SHIM (backup: $SHIM.orig)"
