#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if [ "$(id -u)" -eq 0 ]; then
    echo "Run this script as your desktop user, not root." >&2
    exit 1
fi

echo "==> Removing plugin from Omarchy"
if command -v omarchy >/dev/null 2>&1; then
    omarchy plugin remove cassius.mechrevo --yes || true
else
    rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/omarchy/plugins/cassius.mechrevo"
fi

echo "==> Removing helper and polkit rule"
sudo "$ROOT/packaging/uninstall-root.sh"

if command -v omarchy >/dev/null 2>&1; then
    omarchy restart shell || true
fi

echo "Uninstalled."
