#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Run as the desktop user: installs the plugin under ~/.config and validates it.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
DEST=${XDG_CONFIG_HOME:-"$HOME/.config"}/omarchy/plugins/cassius.mechrevo

mkdir -p "$(dirname -- "$DEST")"
rm -rf "$DEST"
cp -a "$ROOT/omarchy/cassius.mechrevo" "$DEST"

omarchy plugin validate "$DEST"
echo "installed plugin at $DEST"
echo "preview: omarchy agent look plugin $DEST"
echo "add to bar: omarchy bar put cassius.mechrevo --section right"
