#!/usr/bin/env bash
# First-run setup inside the nomac container: download x86Sim, verify its checksum, extract it.
# Apple's runtime and SDK are NOT in the image. Fetch them with: nomac x86sim runtime fetch <build>
set -euo pipefail
VER="${X86SIM_VERSION:-0.8.1}"
BASE="https://github.com/x86sim/x86sim/releases/download/v${VER}"
DIR="${HOME}/dl"
mkdir -p "$DIR" && cd "$DIR"
if [ -x squashfs-root/AppRun ]; then echo "x86Sim ${VER} already extracted"; else
  curl -fsSL -O "${BASE}/x86sim-${VER}-x86_64.AppImage"
  curl -fsSL -O "${BASE}/SHA256SUMS"
  grep " x86sim-${VER}-x86_64.AppImage\$" SHA256SUMS | sha256sum -c -
  chmod +x "x86sim-${VER}-x86_64.AppImage"
  "./x86sim-${VER}-x86_64.AppImage" --appimage-extract >/dev/null
  rm -f "x86sim-${VER}-x86_64.AppImage"
  echo "x86Sim ${VER} extracted to $DIR/squashfs-root"
fi
cd squashfs-root && ./AppRun x86sim check --no-aot || true
