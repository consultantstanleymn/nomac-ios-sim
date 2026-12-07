#!/usr/bin/env bash
# Stand-in for x86sim in tests. Replays a fixture.
dir="$(cd "$(dirname "$0")" && pwd)"
fx="$dir/fixtures/x86sim-0.11.0"
case "$1" in
  version) if [ -n "$FAKE_VERSION" ]; then echo "$FAKE_VERSION"; else echo "x86sim: unknown command version" >&2; exit 2; fi ;;
  check) f=check.json; [ -n "$FAKE_CHECK_FAIL" ] && f=check-fail.json; cat "$fx/$f"; [ -n "$FAKE_CHECK_FAIL" ] && exit 1; exit 0 ;;
  snapshot) [ -n "$FAKE_NOSNAP" ] && { echo "x86sim: snapshot failed" >&2; exit 1; }
    if [ -n "$FAKE_STRICT" ] && case "$*" in *--compact*) true ;; *) false ;; esac; then echo "x86sim: unknown flag --compact" >&2; exit 2; fi
    if [ -n "$FAKE_NEW" ]; then case "$*" in *--compact*) cat "$fx/${FAKE_SNAP:-snapshot-compact.json}" ;; *) cat "$fx/snapshot-full.json" ;; esac; exit 0; fi
    if [ -n "$FAKE_OFF" ] && [ ! -f "$FAKE_OFF.on" ]; then echo "x86sim: work is off (start it: sim_start)"; exit 1; fi; if [ -n "$FAKE_STATE" ] && [ -f "$FAKE_STATE.changed" ]; then sed 's/Sign in/Signed in/' "$dir/fixtures/snapshot.json"; else cat "$dir/fixtures/snapshot.json"; fi ;;
  expect) case "$*" in *missing*) echo 'FAIL "missing" (waited 1 s): nothing matches' ; exit 1 ;; *) echo 'PASS "x" after 5 ms: @e3'; echo 'second line' ;; esac ;;
  screenshot) [ -n "$FAKE_SHOT_DIR_LOG" ] && { dirname "$2" > "$FAKE_SHOT_DIR_LOG"; stat -c %a "$(dirname "$2")" >> "$FAKE_SHOT_DIR_LOG"; }
    [ -n "$FAKE_STATE" ] && [ -n "$FAKE_SHOT_CHANGES" ] && touch "$FAKE_STATE.changed"
    head -c 400 /dev/zero > "$2" ;;
  tap|type) [ -n "$FAKE_EXIT124" ] && { echo "x86sim own failure" >&2; exit 124; }
    if [ -n "$FAKE_STATE" ]; then echo x >> "$FAKE_STATE.count"; fi
    # A slow action: sleep past the --timeout the test gives, so nomac's timeout fires.
    if [ -n "$FAKE_STATE" ] && [ ! -f "$FAKE_STATE.tried" ]; then touch "$FAKE_STATE.tried"; [ "$FAKE_MODE" = landed ] && touch "$FAKE_STATE.changed"; exec sleep 8; fi; echo "did $*" ;;
  fill|press|home) echo "did $*" ;;
  status_bar) echo ok ;;
  install) [ -n "$FAKE_INSTALL_LOG" ] && echo "$2" > "$FAKE_INSTALL_LOG"; echo "installed $2" ;;
  terminate|launch|app) echo "did $*" ;;
  open) printf 'opened %s\nsystem (SBAlertItemWindow) on top:\n@e75 text "Open in \xe2\x80\x9cApp\xe2\x80\x9d?" (197,407)\n@e76 button "Open" (271,462)\napp com.example.app:\n' "$2" ;;
  privacy) [ -n "$FAKE_DEVICE_FAIL" ] && { echo "x86sim privacy: unknown service $3" >&2; exit 1; }; echo "privacy $*" ;;
  ui|locale|keychain|location) echo "ok $*" ;;
  listapps) if [ -n "$FAKE_NEW" ]; then case "$*" in *--json*) cat "$fx/listapps.json"; exit 0 ;; esac; fi; echo "com.example.app  User  Example" ;;
  dev) if [ "$2" = status ]; then
      if [ -n "$FAKE_DEV_NOT_READY" ]; then printf 'update  xtool              commit a installed, x86Sim pins b\n        -> x86sim dev setup toolchain\nmode: full\nsimulator builds: not ready   real devices: not ready\n'; else printf 'ok      Swift              Swift 6.4.2\nmode: full\nsimulator builds: ready   real devices: not ready\n'; fi
    else echo "did $*"; fi ;;
  device) echo "work booted" ;;
  sim) echo "sim $2 ok"; if [ -n "$FAKE_OFF" ]; then touch "$FAKE_OFF.on"; fi ;;
  *) echo "unknown $*" >&2; exit 2 ;;
esac
