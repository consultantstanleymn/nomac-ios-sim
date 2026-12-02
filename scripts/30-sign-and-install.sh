#!/usr/bin/env bash
# Ad-hoc sign with entitlements (expo-secure-store needs keychain-access-groups), then install.
# usage: 30-sign-and-install.sh path/to/App.app ent.plist [device]
set -euo pipefail
APP="$1"; ENT="$2"; DEV="${3:-work}"
. "$(dirname "$0")/env.sh"
rcodesign sign --entitlements-xml-file "$ENT" "$APP"
xs x86sim --phone "$DEV" install "$APP"
