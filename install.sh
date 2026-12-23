#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# One-click installer for the Mechrevo Console Omarchy plugin.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if [ "$(id -u)" -eq 0 ]; then
    echo "Run this script as your desktop user, not root." >&2
    echo "It asks for sudo only for the helper/polkit installation." >&2
    exit 1
fi

if ! command -v omarchy >/dev/null 2>&1; then
    echo "Omarchy is required (omarchy command not found)." >&2
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust/cargo not found; installing the rust package..."
    if command -v sudo >/dev/null 2>&1; then
        sudo pacman -S --needed --noconfirm rust
    else
        echo "Install Rust first: pacman -S rust" >&2
        exit 1
    fi
fi

echo "==> Building helper"
cargo build --release --quiet --manifest-path "$ROOT/helper/Cargo.toml"

echo "==> Installing helper and polkit rule"
sudo "$ROOT/packaging/install-root.sh"

echo "==> Installing plugin"
"$ROOT/packaging/install-user.sh" >/dev/null

echo "==> Restarting Omarchy Shell"
omarchy restart shell

echo "==> Enabling plugin on the bar"
enabled=0
for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
    if omarchy plugin enable cassius.mechrevo --section right >/dev/null 2>&1; then
        enabled=1
        break
    fi
    sleep 0.5
done
if [ "$enabled" -ne 1 ]; then
    echo "Could not enable cassius.mechrevo; run: omarchy plugin enable cassius.mechrevo --section right" >&2
    exit 1
fi

echo
echo "Installed. Click the Mechrevo icon on the right side of the bar."
echo "Plugin:  ~/.config/omarchy/plugins/cassius.mechrevo"
echo "Helper:  /usr/libexec/mechrevo-panel-helper"
