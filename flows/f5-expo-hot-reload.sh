#!/usr/bin/env bash
# F5: Expo dev client plus Metro Fast Refresh.
# usage: flows/f5-expo-hot-reload.sh APP_DIR
# APP_DIR is the sandbox copy of examples/expo-sample that Metro serves. The script edits
# src/app/(tabs)/tests.tsx (marker A -> B), checks that the app shows B, then sets A again.
# Prints one JSON object like `nomac test`: {"ok":bool,"ms":N,"data"|"error":...}.
set -u
DIR="$1"; NOMAC="${NOMAC:-nomac}"; HERE="$(cd "$(dirname "$0")" && pwd)"
F="$DIR/src/app/(tabs)/tests.tsx"
AS="${NOMAC_USER:-iossim}"
edit() { if [ "$AS" = "-" ]; then sed -i "$1" "$F"; else sudo -n -u "$AS" sed -i "$1" "$F"; fi; }
t0=$(date +%s%3N)
fail() { printf '{"ok":false,"ms":%s,"error":{"code":"assert","message":"%s"}}\n' "$(( $(date +%s%3N) - t0 ))" "$1"; edit 's/Reload marker: B/Reload marker: A/'; exit 1; }
# The dev client may load the last bundle by itself after a launch. Open the Metro URL only when it does
# not: a second load while the first one runs breaks Reanimated ("no active surface on its discarded instance").
"$NOMAC" run com.example.exposample --timeout 300 > /dev/null || fail "launch failed"
if ! "$NOMAC" expect "Tests" --timeout 45 > /dev/null; then
  "$NOMAC" device open "exp+expo-sample://expo-development-client/?url=http%3A%2F%2Flocalhost%3A8081" > /dev/null || fail "device open failed"
  "$NOMAC" expect "Tests" --timeout 300 > /dev/null || fail "the bundle did not load"
fi
"$NOMAC" do tap "Tests" > /dev/null || fail "tap Tests failed"
"$NOMAC" expect "Reload marker: A" --timeout 60 > /dev/null || fail "marker A not shown"
t1=$(date +%s%3N)
edit 's/Reload marker: A/Reload marker: B/'
"$NOMAC" expect "Reload marker: B" --timeout 120 > /dev/null || fail "Fast Refresh did not show marker B"
t2=$(date +%s%3N)
edit 's/Reload marker: B/Reload marker: A/'
"$NOMAC" expect "Reload marker: A" --timeout 120 > /dev/null || fail "Fast Refresh did not show marker A again"
t3=$(date +%s%3N)
printf '{"ok":true,"ms":%s,"data":{"open_ms":%s,"reload_b_ms":%s,"reload_a_ms":%s}}\n' "$((t3 - t0))" "$((t1 - t0))" "$((t2 - t1))" "$((t3 - t2))"
