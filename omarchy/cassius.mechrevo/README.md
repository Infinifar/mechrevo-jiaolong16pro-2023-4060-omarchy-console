# cassius.mechrevo (Omarchy Shell plugin)

Bar widget and popup card for the MECHREVO Jiaolong 16 Pro 2023 (`MRID6-23`,
BIOS `MRID6_23_V33`).

Stage 3. The plugin runs `/usr/libexec/mechrevo-panel-helper status` when it
loads and when the popup opens; it does not start timers or background
processes. The popup contains:

- profile buttons: `omarchy-powerprofiles-set autodetect <profile>`, followed
  by a helper read-back verification (the current kernel can apply a profile
  and return ENOMSG from the underlying write);
- brightness `-`/`+`: `pkexec .../mechrevo-panel-helper brightness <n>`;
- keyboard mode buttons: `pkexec .../mechrevo-panel-helper keyboard-mode <m>`.

Only the firmware-verified keyboard modes `cyclic` and `fixed` are exposed.
The V33 firmware writes `off`/`custom` but reads back `fixed`; the helper
rejects those modes instead of leaving a mismatched state. The status JSON
advertises `keyboard_modes`, and the popup is built from it.

A write can be applied and still return EIO/ENOMSG from the WMI driver. The
helper keeps that as a diagnostic `warning` in its JSON after read-back
confirms the value; the popup suppresses the benign warning and only shows
real failures.

The helper is invoked through a narrow polkit rule for the fixed helper path;
the helper itself validates the V33 allowlist and read-back.

## Install (development)

```bash
sudo install -Dm0755 helper/target/release/mechrevo-panel-helper /usr/libexec/mechrevo-panel-helper
mkdir -p ~/.config/omarchy/plugins
cp -a omarchy/cassius.mechrevo ~/.config/omarchy/plugins/cassius.mechrevo
omarchy plugin validate ~/.config/omarchy/plugins/cassius.mechrevo
omarchy agent look plugin ~/.config/omarchy/plugins/cassius.mechrevo
omarchy bar put cassius.mechrevo --section right
```

`omarchy plugin validate` rejects a plugin directory that is itself a symlink;
use a real copy under `~/.config/omarchy/plugins/`.
