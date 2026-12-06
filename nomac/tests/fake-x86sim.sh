#!/usr/bin/env bash
# Stand-in for x86sim in tests. Replays a fixture.
dir="$(cd "$(dirname "$0")" && pwd)"
fx="$dir/fixtures/x86sim-0.11.0"
case "$1" in
  version) if [ -n "$FAKE_VERSION" ]; then echo "$FAKE_VERSION"; else echo "x86sim: unknown command version" >&2; exit 2; fi ;;
  check) f=check.json; [ -n "$FAKE_CHECK_FAIL" ] && f=check-fail.json; cat "$fx/$f"; [ -n "$FAKE_CHECK_FAIL" ] && exit 1; exit 0 ;;
  snapshot) if [ -n "$FAKE_STRICT" ] && case "$*" in *--compact*) true ;; *) false ;; esac; then echo "x86sim: unknown flag --compact" >&2; exit 2; fi
    if [ -n "$FAKE_NEW" ]; then case "$*" in *--compact*) cat "$fx/${FAKE_SNAP:-snapshot-compact.json}" ;; *) cat "$fx/snapshot-full.json" ;; esac; exit 0; fi
    if [ -n "$FAKE_OFF" ] && [ ! -f "$FAKE_OFF.on" ]; then echo "x86sim: work is off (start it: sim_start)"; exit 1; fi; if [ -n "$FAKE_STATE" ] && [ -f "$FAKE_STATE.changed" ]; then sed 's/Sign in/Signed in/' "$dir/fixtures/snapshot.json"; else cat "$dir/fixtures/snapshot.json"; fi ;;
  expect) case "$*" in *missing*) echo 'FAIL "missing" (waited 1 s): nothing matches' ; exit 1 ;; *) echo 'PASS "x" after 5 ms: @e3'; echo 'second line' ;; esac ;;
  screenshot) head -c 400 /dev/zero > "$2" ;;
  tap) if [ -n "$FAKE_STATE" ] && [ ! -f "$FAKE_STATE.tried" ]; then touch "$FAKE_STATE.tried"; [ "$FAKE_MODE" = landed ] && touch "$FAKE_STATE.changed"; exit 124; fi; echo "did $*" ;;
  type|fill|press|home) echo "did $*" ;;
  status_bar) echo ok ;;
  install) [ -n "$FAKE_INSTALL_LOG" ] && echo "$2" > "$FAKE_INSTALL_LOG"; echo "installed $2" ;;
  terminate|launch|app) echo "did $*" ;;
  listapps) if [ -n "$FAKE_NEW" ]; then case "$*" in *--json*) cat "$fx/listapps.json"; exit 0 ;; esac; fi; echo "com.example.app  User  Example" ;;
  device) echo "work booted" ;;
  sim) echo "sim $2 ok"; if [ -n "$FAKE_OFF" ]; then touch "$FAKE_OFF.on"; fi ;;
  *) echo "unknown $*" >&2; exit 2 ;;
esac
