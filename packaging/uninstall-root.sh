#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Run as root: removes the helper and the polkit rule.
set -eu

rm -f /usr/libexec/mechrevo-panel-helper
rm -f /etc/polkit-1/rules.d/60-mechrevo-panel.rules
echo "removed helper and polkit rule"
