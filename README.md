# 蛟龙 16 Pro 2023 · Omarchy 控制台

[English](README_EN.md) | 简体中文

为 **MECHREVO 蛟龙 16 Pro 2023**（`MRID6-23`、R9 7945HX、RTX 4060、BIOS V33）
提供 Omarchy bar 插件和 Rust helper：切换性能模式、键盘亮度、键盘灯效模式。

只做已经验证的低风险控制，不碰 EC、电池阈值、GPU/MUX、风扇或旁路。

## 一键安装

```bash
git clone https://github.com/Infinifar/mechrevo-jiaolong16pro-2023-4060-omarchy-console.git
cd mechrevo-jiaolong16pro-2023-4060-omarchy-console
./install.sh
```

脚本会自动完成：

1. 编译 Rust helper（缺少 Rust 时用 pacman 安装）
2. 安装 `/usr/libexec/mechrevo-panel-helper` 和受限 polkit 规则（需要 sudo）
3. 安装插件到 `~/.config/omarchy/plugins/cassius.mechrevo/`
4. 重启 Omarchy Shell，并把 `cassius.mechrevo` 启用到 bar 右侧

更新代码后重新执行 `./install.sh` 即可。

## 使用

点击 bar 右侧的 Mechrevo 图标打开 popup：

| 功能 | 操作 |
|---|---|
| 性能模式 | Quiet / Balanced / Performance |
| 键盘亮度 | `−` / `+`，范围 0–3；调到 0 可关灯 |
| 键盘灯效 | Cyclic / Fixed（V33 固件只支持这两种） |

当前状态：

- 性能模式走 `omarchy-powerprofiles-set` → PPD；
- 键盘控制走受限 `pkexec` helper；
- 写完后读回确认；失败会恢复原值并提示。

## 已知限制

- **Performance 档位**：当前 7.3 内核下 MRID6 的 AC 类型检查会阻止它；需要内核的
  MRID6 `bitland-mifs-wmi` quirk。已提交上游请求：
  [Omarchy Discussion #24306](https://github.com/omacom/omarchy/discussions/24306)
- **ENOMSG**：当前驱动可能写入成功但返回错误码；PPD 会报错，面板会读回确认，
  实际生效时不会误报失败。
- **事件驱动冲突**：`redmi-wmi` 仍可能占用 Fn 事件设备；本插件不依赖它，
  上游 redmi/bitland 合并已在 Linux 7.5 队列中。
- 只支持 V33 DMI；其他 BIOS/机型会拒绝写入。

## 安全

- 精确匹配 V33 DMI/BIOS 白名单后才允许写入。
- helper 固定 sysfs 路径，不接收任意路径；写入后读回，不符则恢复原值。
- helper 通过窄 polkit 规则仅允许活动 `wheel` 用户执行固定路径。
- 不访问 EC、不写电池阈值、不切 GPU/MUX、不改风扇或固件。

## 卸载

```bash
./uninstall.sh
```

## 开发与测试

```bash
./tests/run.sh                      # Rust 12 项 + Model.js 逻辑测试
omarchy plugin validate ~/.config/omarchy/plugins/cassius.mechrevo
omarchy agent look plugin ~/.config/omarchy/plugins/cassius.mechrevo
```

目录：

```text
omarchy/cassius.mechrevo/   QML bar widget + popup
helper/                     Rust helper（无第三方 crate）
packaging/                  root 安装脚本、polkit 规则、用户安装脚本
docs/                       设计与实机验证记录
```

详细设计见 [docs/plan.md](docs/plan.md)，验证记录见
[docs/verification.md](docs/verification.md)。

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
