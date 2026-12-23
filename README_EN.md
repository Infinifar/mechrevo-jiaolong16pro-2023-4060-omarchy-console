# MECHREVO Jiaolong 16 Pro 2023 · Omarchy Console

[简体中文](README.md) | English

An Omarchy bar plugin and Rust helper for the **MECHREVO Jiaolong 16 Pro 2023**
(`MRID6-23`, Ryzen 9 7945HX, RTX 4060, BIOS V33): switch power profiles,
keyboard brightness, and keyboard lighting mode.

Only verified low-risk controls are exposed. No EC access, battery thresholds,
GPU/MUX switching, fan control, or bypass operation.

## One-click install

```bash
git clone https://github.com/Infinifar/mechrevo-jiaolong16pro-2023-4060-omarchy-console.git
cd mechrevo-jiaolong16pro-2023-4060-omarchy-console
./install.sh
```

The script:

1. builds the Rust helper (installs `rust` via pacman if `cargo` is missing);
2. installs `/usr/libexec/mechrevo-panel-helper` and the restricted polkit rule
   (asks for sudo);
3. installs the plugin to `~/.config/omarchy/plugins/cassius.mechrevo/`;
4. restarts Omarchy Shell and enables `cassius.mechrevo` on the right side of
   the bar.

Run `./install.sh` again to update.

## Usage

Click the Mechrevo icon on the right side of the bar to open the popup:

| Control | Options |
|---|---|
| Power profile | Quiet / Balanced / Performance |
| Keyboard brightness | `−` / `+`, range 0–3; set 0 to turn the backlight off |
| Keyboard lighting | Cyclic / Fixed (V33 firmware supports only these two) |

Current behavior:

- power profile goes through `omarchy-powerprofiles-set` → PPD;
- keyboard controls go through the restricted `pkexec` helper;
- every write is read back; a mismatch restores the previous value and shows
  an error.

## Known limitations

- **Performance profile**: on the current 7.3 kernel the MRID6 AC-type check
  blocks it; a kernel `bitland-mifs-wmi` MRID6 quirk is needed. Upstream
  request: [Omarchy Discussion #24306](https://github.com/omacom/omarchy/discussions/24306).
- **ENOMSG**: the driver can apply a write and still return an error; PPD then
  reports failure. The popup verifies the actual sysfs value and reports
  success only when the read-back matches.
- **Event driver conflict**: `redmi-wmi` may still claim the Fn event device.
  This plugin does not depend on it; the redmi/bitland merge is queued for
  Linux 7.5.
- V33 DMI/BIOS only; other models or BIOS versions reject writes.

## Safety

- Writes require an exact V33 DMI/BIOS allowlist match.
- The helper uses fixed sysfs paths only, reads back after writing, and
  restores the previous value on mismatch.
- A narrow polkit rule allows active `wheel` users to run only the fixed helper
  path.
- No EC access, no battery threshold writes, no GPU/MUX or fan changes, no
  firmware writes.

## Uninstall

```bash
./uninstall.sh
```

## Development and tests

```bash
./tests/run.sh                      # 12 Rust tests + Model.js tests
omarchy plugin validate ~/.config/omarchy/plugins/cassius.mechrevo
omarchy agent look plugin ~/.config/omarchy/plugins/cassius.mechrevo
```

Layout:

```text
omarchy/cassius.mechrevo/   QML bar widget + popup
helper/                     Rust helper (no third-party crates)
packaging/                  root installer, polkit rule, user installer
docs/                       design and live verification notes
```

Details: [docs/plan.md](docs/plan.md) · live verification:
[docs/verification.md](docs/verification.md).

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
