#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

cargo test --manifest-path "$ROOT/helper/Cargo.toml"
node "$ROOT/tests/model.test.mjs"
echo "all tests passed"
