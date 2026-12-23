// SPDX-License-Identifier: GPL-2.0-or-later

use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{
    Change, HelperError, KeyboardMode, Status, Value, CODE_DMI, CODE_DRIVER, CODE_DEVICE,
    CODE_INVALID, CODE_READ, CODE_READBACK, SUPPORTED_KEYBOARD_MODES,
};

const CONTROL_GUID: &str = "B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B";
const DRIVER_NAME: &str = "bitland-mifs-wmi";
const LED_NAME: &str = "bitland-mifs-wmi::kbd_backlight";
const DMI_FIELDS: [(&str, &str); 8] = [
    ("sys_vendor", "MECHREVO"),
    ("product_name", "Jiaolong Series MRID6"),
    ("product_version", "1"),
    ("board_vendor", "MECHREVO"),
    ("board_name", "MRID6-23"),
    ("board_version", "Base Board Version"),
    ("bios_vendor", "INSYDE Corp."),
    ("bios_version", "MRID6_23_V33"),
];

fn rooted(root: &Path, absolute: &str) -> PathBuf {
    root.join(absolute.trim_start_matches('/'))
}

fn read_text(root: &Path, absolute: &str) -> Result<String, HelperError> {
    let path = rooted(root, absolute);
    fs::read_to_string(&path)
        .map(|text| text.trim().to_string())
        .map_err(|err| HelperError::new(CODE_READ, format!("read {} failed: {err}", path.display())))
}

fn read_number(root: &Path, absolute: &str) -> Result<i64, HelperError> {
    let text = read_text(root, absolute)?;
    text.parse::<i64>().map_err(|_| {
        HelperError::new(CODE_READ, format!("{absolute} is not an integer: {text}"))
    })
}

fn guid_instance(name: &str, guid: &str) -> bool {
    if name.len() < guid.len() || !name[..guid.len()].eq_ignore_ascii_case(guid) {
        return false;
    }
    let suffix = &name[guid.len()..];
    suffix.is_empty()
        || (suffix.starts_with('-')
            && suffix.len() > 1
            && suffix[1..].bytes().all(|byte| byte.is_ascii_digit()))
}

fn driver_name(device: &Path) -> Option<String> {
    fs::canonicalize(device.join("driver"))
        .ok()
        .and_then(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
}

fn find_control(root: &Path, issues: &mut Vec<String>) -> Option<String> {
    let base = rooted(root, "/sys/bus/wmi/devices");
    let entries = match fs::read_dir(&base) {
        Ok(entries) => entries,
        Err(_) => {
            issues.push("control_device_missing".into());
            return None;
        }
    };
    let mut matches = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if guid_instance(&name, CONTROL_GUID) && driver_name(&entry.path()).as_deref() == Some(DRIVER_NAME) {
            matches.push(name);
        }
    }
    if matches.len() == 1 {
        Some(format!("/sys/bus/wmi/devices/{}", matches[0]))
    } else {
        issues.push(if matches.is_empty() {
            "control_device_missing".into()
        } else {
            "control_device_ambiguous".into()
        });
        None
    }
}

fn find_profile(root: &Path, issues: &mut Vec<String>) -> Option<String> {
    let base = rooted(root, "/sys/class/platform-profile");
    let entries = match fs::read_dir(&base) {
        Ok(entries) => entries,
        Err(_) => {
            issues.push("profile_device_missing".into());
            return None;
        }
    };
    let mut matches = Vec::new();
    for entry in entries.flatten() {
        let name_path = entry.path().join("name");
        if fs::read_to_string(name_path).map(|name| name.trim() == DRIVER_NAME).unwrap_or(false) {
            matches.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    if matches.len() == 1 {
        Some(format!("/sys/class/platform-profile/{}", matches[0]))
    } else {
        issues.push("profile_device_missing".into());
        None
    }
}

fn find_led(root: &Path, issues: &mut Vec<String>) -> Option<String> {
    let absolute = format!("/sys/class/leds/{LED_NAME}");
    if rooted(root, &absolute).is_dir() {
        Some(absolute)
    } else {
        issues.push("keyboard_led_missing".into());
        None
    }
}

fn allowed(root: &Path, issues: &mut Vec<String>) -> bool {
    let mut ok = true;
    for (field, expected) in DMI_FIELDS {
        let path = format!("/sys/class/dmi/id/{field}");
        match read_text(root, &path) {
            Ok(actual) if actual == expected => {}
            Ok(_) => {
                ok = false;
                issues.push(format!("dmi_mismatch:{field}"));
            }
            Err(_) => {
                ok = false;
                issues.push(format!("dmi_unreadable:{field}"));
            }
        }
    }
    ok
}

fn require_v33(root: &Path) -> Result<(), HelperError> {
    let mut issues = Vec::new();
    if allowed(root, &mut issues) {
        Ok(())
    } else {
        Err(HelperError::new(
            CODE_DMI,
            format!("DMI does not match the supported MRID6-23 / V33 allowlist ({})", issues.join(", ")),
        ))
    }
}

fn require_control(root: &Path) -> Result<String, HelperError> {
    let mut issues = Vec::new();
    find_control(root, &mut issues).ok_or_else(|| {
        HelperError::new(CODE_DRIVER, format!("no unique {DRIVER_NAME} control device ({})", issues.join(", ")))
    })
}

pub fn status(root: &Path) -> Status {
    let mut issues = Vec::new();
    let allowed = allowed(root, &mut issues);
    let control = find_control(root, &mut issues);
    let profile_device = find_profile(root, &mut issues);
    let led = find_led(root, &mut issues);

    let profile = profile_device.as_deref().and_then(|device| read_text(root, &format!("{device}/profile")).ok());
    let profile_choices = profile_device
        .as_deref()
        .and_then(|device| read_text(root, &format!("{device}/choices")).ok())
        .map(|choices| choices.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default();
    let brightness = led.as_deref().and_then(|device| read_number(root, &format!("{device}/brightness")).ok());
    let max_brightness = led.as_deref().and_then(|device| read_number(root, &format!("{device}/max_brightness")).ok());
    let keyboard_mode = control
        .as_deref()
        .and_then(|device| read_text(root, &format!("{device}/kb_mode")).ok());

    Status {
        allowed,
        profile,
        profile_choices,
        brightness,
        max_brightness,
        keyboard_mode,
        keyboard_modes: SUPPORTED_KEYBOARD_MODES.iter().map(|mode| mode.to_string()).collect(),
        issues,
    }
}

fn write_verified(
    root: &Path,
    absolute: &str,
    target: &str,
    previous: &str,
    label: &str,
) -> Result<Option<String>, HelperError> {
    let path = rooted(root, absolute);
    let mut warning = None;
    if let Err(err) = fs::write(&path, format!("{target}\n")) {
        // Some WMI sysfs writes report an errno after applying the value. The
        // read-back below is authoritative; keep the write error as a warning.
        warning = Some(format!("write {} returned: {err}", path.display()));
    }

    let actual = fs::read_to_string(&path)
        .map(|text| text.trim().to_string())
        .map_err(|err| HelperError::new(CODE_READ, format!("read {} failed: {err}", path.display())))?;
    if actual == target {
        return Ok(warning);
    }

    let restore_result = fs::write(&path, format!("{previous}\n"));
    let restored = fs::read_to_string(&path)
        .map(|text| text.trim() == previous)
        .unwrap_or(false);
    let mut message = format!(
        "{label} read-back mismatch: expected {target}, got {actual}; "
    );
    if restored {
        if actual == previous {
            message.push_str("the previous value remains in place");
        } else {
            message.push_str("restored the previous value");
        }
    } else {
        message.push_str("failed to restore the previous value");
        if let Err(err) = restore_result {
            message.push_str(&format!(" ({err})"));
        }
    }
    Err(HelperError {
        code: CODE_READBACK,
        message,
        restored: Some(restored),
    })
}

pub fn set_brightness(root: &Path, level: i64) -> Result<Change, HelperError> {
    require_v33(root)?;
    let mut issues = Vec::new();
    let led = find_led(root, &mut issues).ok_or_else(|| {
        HelperError::new(CODE_DEVICE, format!("keyboard LED is missing ({})", issues.join(", ")))
    })?;
    let maximum = read_number(root, &format!("{led}/max_brightness"))?;
    if level < 0 || level > maximum {
        return Err(HelperError::new(
            CODE_INVALID,
            format!("brightness must be between 0 and {maximum}, got {level}"),
        ));
    }
    let previous = read_number(root, &format!("{led}/brightness"))?;
    let mut result = Change {
        kind: "brightness",
        requested: Value::Int(level),
        previous: Value::Int(previous),
        readback: Value::Int(previous),
        warning: None,
    };
    if previous == level {
        return Ok(result);
    }
    let warning = write_verified(
        root,
        &format!("{led}/brightness"),
        &level.to_string(),
        &previous.to_string(),
        "brightness",
    )?;
    result.readback = Value::Int(level);
    result.warning = warning;
    Ok(result)
}

pub fn set_keyboard_mode(root: &Path, mode: &KeyboardMode) -> Result<Change, HelperError> {
    require_v33(root)?;
    if !SUPPORTED_KEYBOARD_MODES.contains(&mode.as_str()) {
        return Err(HelperError::new(
            CODE_INVALID,
            format!(
                "keyboard mode {} is not verified on MRID6-23 / V33; supported: {}",
                mode.as_str(),
                SUPPORTED_KEYBOARD_MODES.join(", ")
            ),
        ));
    }
    let control = require_control(root)?;
    let path = format!("{control}/kb_mode");
    let previous = read_text(root, &path)?;
    let mut result = Change {
        kind: "keyboard_mode",
        requested: Value::Text(mode.as_str().into()),
        previous: Value::Text(previous.clone()),
        readback: Value::Text(previous.clone()),
        warning: None,
    };
    if previous == mode.as_str() {
        return Ok(result);
    }
    let warning = write_verified(root, &path, mode.as_str(), &previous, "keyboard mode")?;
    result.readback = Value::Text(mode.as_str().into());
    result.warning = warning;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_instance_accepts_suffix_only() {
        assert!(guid_instance("B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B", CONTROL_GUID));
        assert!(guid_instance("B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4", CONTROL_GUID));
        assert!(!guid_instance("B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434B-4x", CONTROL_GUID));
        assert!(!guid_instance("B60BFB48-3E5B-49E4-A0E9-8CFFE1B3434Bx", CONTROL_GUID));
    }

}
