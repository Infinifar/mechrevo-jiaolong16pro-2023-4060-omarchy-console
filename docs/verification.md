# Verification log

Machine: MECHREVO Jiaolong 16 Pro 2023, `MRID6-23`, BIOS `MRID6_23_V33`,
Omarchy kernel `7.3.10-5-omarchy`. All tests are read-only or reversible;
no EC, battery-threshold or firmware write was performed.

## Stage 1 — Rust helper

- `cargo test`: 7 integration tests pass against a temporary sysfs root.
- `status` as user: allowed, profile `low-power`, brightness `3/3`, mode `fixed`.
- `brightness` as user: refused (`permission_denied`, exit 2).
- As root via transient unit: brightness `3 -> 2 -> 3`, mode `fixed -> cyclic
  -> fixed`; read-back confirmed both ways. The `kb_mode` write returned EIO
  after applying; the helper reported it as `warning`.

## Stage 2 — read-only plugin

- `omarchy plugin validate` passes on a real copy under
  `~/.config/omarchy/plugins/` (a symlinked plugin directory is rejected by
  the validator; use `packaging/install-user.sh`).
- `omarchy agent look plugin` renders the bar icon with no QML errors.

## Stage 3 — writes and privilege bridge

- Root install via `packaging/install-root.sh` installs
  `/usr/libexec/mechrevo-panel-helper` and
  `/etc/polkit-1/rules.d/60-mechrevo-panel.rules`.
- `pkexec /usr/libexec/mechrevo-panel-helper status` returns the JSON status
  without an interactive prompt for the active `wheel` user.
- `pkexec ... brightness 2` then `brightness 3` confirmed; `keyboard-mode
  cyclic` then `fixed` confirmed with an EIO warning; final state equals the
  baseline.

### PPD / platform_profile note

On this 7.3 kernel, writing `platform_profile` can apply the value and still
return `ENOMSG` (`No message of desired type`). `omarchy-powerprofiles-set`
therefore exits non-zero even when the profile changed:

| Request | Exit | Actual sysfs | PPD active |
|---|---|---|---|
| balanced | 1 | `balanced` | `balanced` |
| power-saver | 1 | `low-power` | `power-saver` |

The panel treats a non-zero PPD exit as *unverified*, refreshes actual sysfs
state and reports success with a driver warning when the read-back matches the
requested target. If it does not match, the error is shown. `performance` is
not assumed to work on this kernel and is verified the same way.

## Final baseline after tests

`profile=low-power`, `brightness=3`, `keyboard_mode=fixed`, PPD
`power-saver`. The kernel still has `event_driver_conflict=true`
(`redmi-wmi` binds the event GUID); the panel does not depend on that binding.

## Stage 4 — tests, CI and installation

- `./tests/run.sh`: Rust 7 integration tests pass; `tests/model.test.mjs`
  passes the JS mapping/parser assertions.
- `omarchy plugin validate` passes on the installed copy.
- `omarchy agent look plugin` renders the bar widget without QML errors.
- `omarchy bar put cassius.mechrevo --section right` placed the widget in
  `bar.layout.right` and the plugin is listed as enabled.
- No plugin QML errors appeared in the user journal during load; the only
  nearby warnings were an unrelated built-in audio panel binding loop and a
  qmlscanner path note from the offscreen `look` command.
- The popup itself was validated by QML load; an automated pointer click is not
  available in this environment, so the interactive click-through remains for
  the user to try once.

## Keyboard mode finding (v0.1.1)

The popup originally exposed all four driver modes. Testing each mode on V33
showed that only two survive write + read-back:

| Requested | Read-back | Helper result |
|---|---|---|
| `cyclic` | `cyclic` | applied (EIO warning on the write) |
| `fixed` | `fixed` | applied (EIO warning on the write) |
| `off` | `fixed` | `readback_mismatch`; previous value restored |
| `custom` | `fixed` | `readback_mismatch`; previous value restored |

The V33 firmware therefore exposes only `cyclic` and `fixed`. The helper now
advertises `keyboard_modes: ["cyclic", "fixed"]` in `status`, rejects
`off`/`custom` with `invalid_value`, and the popup renders only the advertised
modes (plus a short note). Rust integration tests are now 8 (plus 4 unit
tests); the JS model test also covers `keyboard_modes`.

The helper keeps the driver's EIO/ENOMSG return as a diagnostic `warning` in
its JSON when the read-back matches. The popup no longer displays that
benign warning on every keyboard write; only failures are shown.
