#!/usr/bin/env bash
# Create a locked-password user so the unaudited simulator binary cannot read your home directory.
set -euo pipefail
U="${1:-iossim}"
sudo useradd -m -s /bin/bash -G video,render "$U"
sudo passwd -l "$U"
sudo chmod 755 "/home/$U"
echo "Created $U. Run later steps with: sudo -u $U bash -lc '...'"
