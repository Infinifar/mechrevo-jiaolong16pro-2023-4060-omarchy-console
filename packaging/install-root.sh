#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Run as root: installs the helper and the restricted polkit rule.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
HELPER_BIN=${HELPER_BIN:-"$ROOT/helper/target/release/mechrevo-panel-helper"}

if [ ! -x "$HELPER_BIN" ]; then
    echo "helper binary not found: $HELPER_BIN" >&2
    echo "build it first: cargo build --release --manifest-path helper/Cargo.toml" >&2
    exit 1
fi

install -Dm0755 "$HELPER_BIN" /usr/libexec/mechrevo-panel-helper
install -Dm0644 "$ROOT/packaging/60-mechrevo-panel.rules" \
    /etc/polkit-1/rules.d/60-mechrevo-panel.rules

echo "installed /usr/libexec/mechrevo-panel-helper"
echo "installed /etc/polkit-1/rules.d/60-mechrevo-panel.rules"
