#!/usr/bin/env bash
# Stand-in for x86sim in tests. Replays a fixture.
dir="$(cd "$(dirname "$0")" && pwd)"
case "$1" in
  snapshot) cat "$dir/fixtures/snapshot.json" ;;
  expect) case "$*" in *missing*) echo 'FAIL "missing" (waited 1 s): nothing matches' ; exit 1 ;; *) echo 'PASS "x" after 5 ms: @e3'; echo 'second line' ;; esac ;;
  screenshot) head -c 400 /dev/zero > "$2" ;;
  tap|type|fill|press|home) echo "did $*" ;;
  status_bar) echo ok ;;
  listapps) echo "com.example.app  User  Example" ;;
  device) echo "work booted" ;;
  *) echo "unknown $*" >&2; exit 2 ;;
esac
