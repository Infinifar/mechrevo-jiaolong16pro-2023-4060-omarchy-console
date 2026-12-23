# Design and delivery plan

Target: MECHREVO Jiaolong 16 Pro 2023, `MRID6-23`, Ryzen 9 7945HX, RTX 4060,
BIOS `MRID6_23_V33`, Omarchy on Arch Linux.

## Scope

Deliver an Omarchy Shell plugin with a bar widget and popup card for:

1. platform performance profile;
2. keyboard backlight brightness;
3. keyboard lighting mode.

Out of scope: EC access, battery charge thresholds, GPU/MUX switching, manual
fans, bypass operation, background daemons, and standalone desktop apps.

## Architecture

```text
omarchy-shell (Quickshell)
  cassius.mechrevo plugin (QML)
    read state: helper status (one-shot, unprivileged)
    profile:    omarchy-powerprofiles-set autodetect <profile>
    keyboard:   helper brightness / keyboard-mode (root via polkit)

helper: Rust, one-shot CLI, fixed sysfs paths, exact DMI allowlist,
read-back verification, restore-on-mismatch.
```

### Why this split

- The Omarchy Shell plugin must be QML; a C++/Rust plugin cannot replace the
  QML bar widget/popup.
- Performance profile is owned by Omarchy/Power Profiles Daemon. Writing
  `platform_profile` directly would fight the built-in power panel and leave
  PPD's active profile out of sync.
- Keyboard brightness and mode have no Omarchy-native control path, so they
  use a narrowly scoped privileged helper.
- The helper is a one-shot process: no daemon, no async runtime, no idle
  timers, minimal resident memory.

### Why Rust for the helper

- Memory safety at a root privilege boundary.
- Single small binary, no Qt or Python runtime; fast startup and low RSS.
- Strong typed error handling for allowlist, value validation, read-back and
  rollback paths.
- Cargo tests can exercise a temporary sysfs root without touching hardware.

C++ is only a fallback if a Rust toolchain is undesirable; the Omarchy app
ecosystem uses C++/Qt, but this helper is a small fixed CLI, not a Qt app.

## Helper protocol

```text
mechrevo-panel-helper status
mechrevo-panel-helper brightness <0..3>
mechrevo-panel-helper keyboard-mode <off|cyclic|fixed|custom>
```

- `status` is read-only and runnable by the desktop user.
- Write commands are installed root-owned and run through a restricted polkit
  rule; the helper validates DMI, enum values, ranges, read-back and rollback.
- Output is JSON on stdout; errors are returned as stable error codes.

## State and sync rules

- Profile display reads the actual `platform_profile` sysfs value; PPD is the
  write path.
- If PPD and the platform profile disagree (observed after Fn-key changes on
  the current kernel), the popup shows the actual state and reports the
  mismatch; profile actions go through
  `omarchy-powerprofiles-set autodetect <profile>`.
- `performance` may be unavailable on the current 7.3 kernel because of the
  MRID6 AC-type check; the popup reports the failure instead of forcing a
  write. Kernel 7.5/quirks or a verified local DKMS patch is a prerequisite.
- No idle polling. Read state when the popup opens and after each action.

## Stages

### Stage 0 — scaffold and plan

- repository, license, README, this plan.

### Stage 1 — Rust helper

- implement status / brightness / keyboard-mode;
- exact V33 DMI allowlist;
- read-back verification and restore-on-mismatch;
- unit tests with a temporary sysfs root;
- live reversible verification on the V33 machine;
- commit and push.

### Stage 2 — Omarchy plugin UI (read-only)

- `manifest.json`, `BarWidget.qml`, `PopupCard.qml`, `Model.js`, i18n;
- `omarchy plugin validate`, `omarchy agent look plugin`;
- read current profile and keyboard state through the helper;
- commit and push.

### Stage 3 — write integration and privilege bridge

- install helper to `/usr/libexec/mechrevo-panel-helper`;
- restricted polkit rule for the fixed helper path;
- profile buttons call `omarchy-powerprofiles-set autodetect ...`;
- keyboard buttons call helper via `pkexec`;
- live reversible verification; commit and push.

### Stage 4 — polish and packaging

- i18n, keyboard navigation, error states, README/install notes;
- final visual checks in light/dark themes;
- commit and push.

## Test matrix

- Rust unit tests (temporary sysfs root, no hardware writes).
- `omarchy plugin validate` and `omarchy agent look plugin`.
- Live V33: brightness set/restore, keyboard mode set/restore.
- Profile path: verify PPD behavior for quiet/balanced; keep `performance`
  gated until kernel 7.5/quirks or a verified local patch.

## References

- `Tanpinsary/JiaoLongOnArch`: CLI/TUI plus restricted polkit helper.
- `LukaKrajina/Jiaolong16_Omarchy_powerfix`: MRID6/Omarchy PPD performance
  path and AC-type check; different hardware/kernel, architecture reference.
- Omarchy built-in `panels/power` and `panels/clock`; local
  `superwhisper-panel` for bar widget + popup structure.
