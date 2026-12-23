# MECHREVO Jiaolong 16 Pro 2023 · Omarchy Console

Omarchy Shell plugin (bar widget + popup card) and a small Rust helper for the
2023 MECHREVO Jiaolong 16 Pro (`MRID6-23`, Ryzen 9 7945HX, RTX 4060,
BIOS `MRID6_23_V33`).

The panel provides only the controls whose kernel/WMI paths are verified:

- platform performance profile via Omarchy's Power Profiles integration
- keyboard backlight brightness
- keyboard lighting mode

It deliberately does **not** expose EC access, battery charge thresholds,
GPU/MUX switching, fan control, or bypass operation.

## Status

Stage 4 — complete. The Omarchy bar widget/popup is installed on the right side
of the bar, with a restricted polkit helper and model tests. See
[docs/verification.md](docs/verification.md) for the live test log.

## Safety

- Writes require an exact V33 DMI/BIOS allowlist match.
- The privileged helper validates every argument and read-back value itself.
- Keyboard writes are verified by reading the sysfs node back and restoring the
  previous value when verification fails.
- Performance profiles are written through
  `omarchy-powerprofiles-set` / power-profiles-daemon, not by bypassing PPD.

## Layout

```text
omarchy/cassius.mechrevo/   Omarchy Shell plugin (QML)
helper/                     Rust helper crate
packaging/                  restricted install helper / polkit rule
docs/                       design and verification notes
```

Install (already done on this machine):

```bash
cargo build --release --manifest-path helper/Cargo.toml
sudo ./packaging/install-root.sh
./packaging/install-user.sh
omarchy bar put cassius.mechrevo --section right
```

## Usage

Click the Mechrevo icon in the bar (leaf = quiet, balance = balanced, speed =
performance). The popup offers:

- performance profile buttons (Quiet / Balanced / Performance);
- keyboard brightness `-` / `+`;
- keyboard mode Off / Cyclic / Fixed / Custom.

Keyboard operations run the fixed helper through a narrow polkit rule for the
active `wheel` user. Profile operations call
`omarchy-powerprofiles-set autodetect <profile>` and verify the actual sysfs
value by read-back. On the current 7.3 kernel, `platform_profile` can apply a
value and still return ENOMSG; the panel reports success only when the
read-back matches, otherwise it shows the error. `performance` remains gated
on kernel 7.5 / MRID6 quirks and is verified the same way.

The panel does not use EC access, battery thresholds, GPU/MUX, fans or bypass,
and does not depend on the `redmi-wmi` event-driver conflict being resolved.

The helper builds with the system Rust toolchain:

```bash
cd helper
cargo test
cargo build --release
./target/release/mechrevo-panel-helper status
```

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
