# mechrevo-panel-helper

Small one-shot helper for the Omarchy plugin. No external crates, no async
runtime, no daemon.

## Commands

```text
mechrevo-panel-helper status
mechrevo-panel-helper brightness <0..max>
mechrevo-panel-helper keyboard-mode <off|cyclic|fixed|custom>
```

- `status` is read-only and runnable by the desktop user.
- `brightness` and `keyboard-mode` require root. The intended path is the
  restricted polkit rule installed by `packaging/`.
- Success and failure are JSON on stdout. Failure exits with status 2.

## Safety

- Exact MRID6-23 / BIOS `MRID6_23_V33` DMI allowlist.
- Fixed sysfs paths only; no path or value comes from an environment variable.
- Writes are read back. A write error is only a warning when the read-back
  already matches the target (the WMI driver returns EIO/ENOMSG after applying
  some values). Otherwise the previous value is restored and an error returned.
- Status never writes; the write commands never touch EC, battery thresholds,
  GPU/MUX or firmware.

## Build and test

```bash
cd helper
cargo test
cargo build --release
./target/release/mechrevo-panel-helper status
```

The unit/integration tests use a temporary sysfs root and never touch the
host's real sysfs.

## Live verification (2026-12-23, V33)

| Check | Result |
|---|---|
| `status` as user | `allowed=true`, profile `low-power`, brightness `3/3`, mode `fixed` |
| `brightness` as user | refused with `permission_denied`, exit 2 |
| `brightness 2` as root, then restore `3` | read-back confirmed both ways |
| `keyboard-mode cyclic`, then restore `fixed` | read-back confirmed; write returned EIO and was reported as `warning` |
| final status | same as baseline |

No EC or firmware write was performed.
