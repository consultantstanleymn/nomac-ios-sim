# Source this as the sandbox user. Adjust paths if yours differ.
export X86SIM_DARLING_MODE=userns          # no root install
export HOME="${HOME:-/home/iossim}"
export X86SIM_DIR="${X86SIM_DIR:-$HOME/dl/squashfs-root}"
# Build time
export EXPO_USE_PRECOMPILED_MODULES=0      # CocoaPods on Linux cannot read the precompiled plists
# Run a command through x86Sim:  xs x86sim --phone work snapshot
xs() { ( cd "$X86SIM_DIR" && ./AppRun "$@" ); }
