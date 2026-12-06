# Source this as the sandbox user. Adjust paths if yours differ.
export X86SIM_DARLING_MODE=userns          # no root install
export HOME="${HOME:-/home/iossim}"
export X86SIM_DIR="${X86SIM_DIR:-$HOME/dl/0.11.0/squashfs-root}"   # x86Sim 0.11.0, extracted AppImage
# Run a command through x86Sim:  xs x86sim --phone work snapshot
xs() { ( cd "$X86SIM_DIR" && ./AppRun "$@" ); }
