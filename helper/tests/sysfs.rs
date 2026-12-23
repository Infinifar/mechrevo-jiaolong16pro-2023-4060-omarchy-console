// SPDX-License-Identifier: GPL-2.0-or-later

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use mechrevo_panel_helper::model::KeyboardMode;
use mechrevo_panel_helper::sysfs;

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "mechrevo-panel-helper-test-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let fixture = Self { root };
        for (field, value) in [
            ("sys_vendor", "MECHREVO"),
            ("product_name", "Jiaolong Series MRID6"),
            ("product_version", "1"),
            ("board_vendor", "MECHREVO"),
            ("board_name", "MRID6-23"),
            ("board_version", "Base Board Version"),
            ("bios_vendor", "INSYDE Corp."),
            ("bios_version", "MRID6_23_V33"),
        ] {
            fixture.write(&format!("sys/class/dmi/id/{field}"), value);
        }
        let driver = fixture.root.join("sys/bus/wmi/drivers/bitland-mifs-wmi");
        fs::create_dir_all(&driver).unwrap();
        let device = fixture
            .root
            .join("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4");
        fs::create_dir_all(&device).unwrap();
        symlink("../../drivers/bitland-mifs-wmi", device.join("driver")).unwrap();
        fixture.write(
            "sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/kb_mode",
            "fixed",
        );
        fixture.write(
            "sys/class/platform-profile/platform-profile-0/name",
            "bitland-mifs-wmi",
        );
        fixture.write(
            "sys/class/platform-profile/platform-profile-0/choices",
            "low-power balanced balanced-performance performance",
        );
        fixture.write(
            "sys/class/platform-profile/platform-profile-0/profile",
            "balanced",
        );
        fixture.write(
            "sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness",
            "1",
        );
        fixture.write(
            "sys/class/leds/bitland-mifs-wmi::kbd_backlight/max_brightness",
            "3",
        );
        fixture
    }

    fn write(&self, relative: &str, value: &str) -> PathBuf {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{value}\n")).unwrap();
        path
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.root.join(relative)).unwrap().trim().to_string()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn status_reads_verified_values() {
    let fixture = Fixture::new();
    let status = sysfs::status(&fixture.root);
    assert!(status.allowed);
    assert_eq!(status.profile.as_deref(), Some("balanced"));
    assert_eq!(status.profile_choices, vec!["low-power", "balanced", "balanced-performance", "performance"]);
    assert_eq!(status.brightness, Some(1));
    assert_eq!(status.max_brightness, Some(3));
    assert_eq!(status.keyboard_mode.as_deref(), Some("fixed"));
    assert_eq!(status.keyboard_modes, vec!["cyclic", "fixed"]);
    assert!(status.issues.is_empty());
}

#[test]
fn brightness_write_and_restore() {
    let fixture = Fixture::new();
    let change = sysfs::set_brightness(&fixture.root, 2).unwrap();
    assert_eq!(change.previous, mechrevo_panel_helper::model::Value::Int(1));
    assert_eq!(change.readback, mechrevo_panel_helper::model::Value::Int(2));
    assert_eq!(fixture.read("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness"), "2");
    let noop = sysfs::set_brightness(&fixture.root, 2).unwrap();
    assert!(noop.warning.is_none());
    assert_eq!(noop.previous, mechrevo_panel_helper::model::Value::Int(2));
    assert_eq!(noop.readback, mechrevo_panel_helper::model::Value::Int(2));
    let restored = sysfs::set_brightness(&fixture.root, 1).unwrap();
    assert_eq!(restored.readback, mechrevo_panel_helper::model::Value::Int(1));
    assert_eq!(fixture.read("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness"), "1");
}

#[test]
fn brightness_rejects_out_of_range_and_non_integer_values() {
    let fixture = Fixture::new();
    assert_eq!(sysfs::set_brightness(&fixture.root, 4).unwrap_err().code, "invalid_value");
    assert_eq!(sysfs::set_brightness(&fixture.root, -1).unwrap_err().code, "invalid_value");
    assert_eq!(fixture.read("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness"), "1");
}

#[test]
fn keyboard_mode_write_and_restore() {
    let fixture = Fixture::new();
    let change = sysfs::set_keyboard_mode(&fixture.root, &KeyboardMode::Cyclic).unwrap();
    assert_eq!(fixture.read("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/kb_mode"), "cyclic");
    assert_eq!(change.readback, mechrevo_panel_helper::model::Value::Text("cyclic".into()));
    let noop = sysfs::set_keyboard_mode(&fixture.root, &KeyboardMode::Cyclic).unwrap();
    assert!(noop.warning.is_none());
    assert_eq!(noop.previous, mechrevo_panel_helper::model::Value::Text("cyclic".into()));
    sysfs::set_keyboard_mode(&fixture.root, &KeyboardMode::Fixed).unwrap();
    assert_eq!(fixture.read("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/kb_mode"), "fixed");
}

#[test]
fn dmi_mismatch_blocks_writes_but_not_status() {
    let fixture = Fixture::new();
    fixture.write("sys/class/dmi/id/bios_version", "MRID6_23_P_V35");
    let status = sysfs::status(&fixture.root);
    assert!(!status.allowed);
    assert!(status.issues.iter().any(|issue| issue == "dmi_mismatch:bios_version"));
    let error = sysfs::set_brightness(&fixture.root, 2).unwrap_err();
    assert_eq!(error.code, "dmi_mismatch");
    assert_eq!(fixture.read("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness"), "1");
}

#[test]
fn missing_or_ambiguous_control_device_is_rejected() {
    let fixture = Fixture::new();
    let driver = fixture.root.join("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/driver");
    fs::remove_file(&driver).unwrap();
    let error = sysfs::set_keyboard_mode(&fixture.root, &KeyboardMode::Cyclic).unwrap_err();
    assert_eq!(error.code, "driver_missing");
    assert_eq!(fixture.read("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/kb_mode"), "fixed");
}

#[test]
fn unverified_keyboard_modes_are_rejected_without_writing() {
    let fixture = Fixture::new();
    for mode in [KeyboardMode::Off, KeyboardMode::Custom] {
        let error = sysfs::set_keyboard_mode(&fixture.root, &mode).unwrap_err();
        assert_eq!(error.code, "invalid_value");
    }
    assert_eq!(fixture.read("sys/bus/wmi/devices/B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4/kb_mode"), "fixed");
}

#[test]
fn read_only_node_reports_readback_mismatch() {
    let fixture = Fixture::new();
    let led = fixture.root.join("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness");
    let mut permissions = fs::metadata(&led).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o444);
    fs::set_permissions(&led, permissions).unwrap();
    let error = sysfs::set_brightness(&fixture.root, 2).unwrap_err();
    assert_eq!(error.code, "readback_mismatch");
    assert_eq!(error.restored, Some(true));
    assert!(error.message.contains("previous value remains in place"));
    assert_eq!(fixture.read("sys/class/leds/bitland-mifs-wmi::kbd_backlight/brightness"), "1");
}
