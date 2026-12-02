#!/usr/bin/env bash
# Avoid stalled animations and hidden blur views in the simulator.
set -euo pipefail
. "$(dirname "$0")/env.sh"
DEV="${1:-work}"
xs x86sim --phone "$DEV" ui reduce_motion on
xs x86sim --phone "$DEV" ui reduce_transparency on
