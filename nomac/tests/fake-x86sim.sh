#!/usr/bin/env bash
# Stand-in for x86sim in tests. Replays a fixture.
dir="$(cd "$(dirname "$0")" && pwd)"
case "$1" in
  snapshot) if [ -n "$FAKE_OFF" ] && [ ! -f "$FAKE_OFF.on" ]; then echo "x86sim: work is off (start it: sim_start)"; exit 1; fi; if [ -n "$FAKE_STATE" ] && [ -f "$FAKE_STATE.changed" ]; then sed 's/Sign in/Signed in/' "$dir/fixtures/snapshot.json"; else cat "$dir/fixtures/snapshot.json"; fi ;;
  expect) case "$*" in *missing*) echo 'FAIL "missing" (waited 1 s): nothing matches' ; exit 1 ;; *) echo 'PASS "x" after 5 ms: @e3'; echo 'second line' ;; esac ;;
  screenshot) head -c 400 /dev/zero > "$2" ;;
  tap) if [ -n "$FAKE_STATE" ] && [ ! -f "$FAKE_STATE.tried" ]; then touch "$FAKE_STATE.tried"; [ "$FAKE_MODE" = landed ] && touch "$FAKE_STATE.changed"; exit 124; fi; echo "did $*" ;;
  type|fill|press|home) echo "did $*" ;;
  status_bar) echo ok ;;
  listapps) echo "com.example.app  User  Example" ;;
  device) echo "work booted" ;;
  sim) echo "sim $2 ok"; if [ -n "$FAKE_OFF" ]; then touch "$FAKE_OFF.on"; fi ;;
  *) echo "unknown $*" >&2; exit 2 ;;
esac
