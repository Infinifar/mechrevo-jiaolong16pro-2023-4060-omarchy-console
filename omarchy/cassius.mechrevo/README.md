# cassius.mechrevo (Omarchy Shell plugin)

Bar widget and popup card for the MECHREVO Jiaolong 16 Pro 2023 (`MRID6-23`,
BIOS `MRID6_23_V33`).

Stage 2 is the read-only UI. It runs `/usr/libexec/mechrevo-panel-helper status`
when the plugin loads and when the popup opens; it does not start timers or
background processes.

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
