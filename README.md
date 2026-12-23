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

Stage 2 — the read-only Omarchy bar widget/popup is in place and validated with
`omarchy plugin validate` and `omarchy agent look plugin`. Write controls,
packaging and final integration are tracked in [docs/plan.md](docs/plan.md).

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

The helper builds with the system Rust toolchain:

```bash
cd helper
cargo test
cargo build --release
./target/release/mechrevo-panel-helper status
```

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
