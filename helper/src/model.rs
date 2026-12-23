// SPDX-License-Identifier: GPL-2.0-or-later

use std::fmt::Write as _;

pub const CODE_USAGE: &str = "usage";
pub const CODE_PERMISSION: &str = "permission_denied";
pub const CODE_DMI: &str = "dmi_mismatch";
pub const CODE_DRIVER: &str = "driver_missing";
pub const CODE_DEVICE: &str = "device_missing";
pub const CODE_INVALID: &str = "invalid_value";
pub const CODE_READ: &str = "read_failed";
pub const CODE_READBACK: &str = "readback_mismatch";

/// Only these modes survive a write/read-back cycle on MRID6-23 / V33.
pub const SUPPORTED_KEYBOARD_MODES: [&str; 2] = ["cyclic", "fixed"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardMode {
    Off,
    Cyclic,
    Fixed,
    Custom,
}

impl KeyboardMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "off" => Some(Self::Off),
            "cyclic" => Some(Self::Cyclic),
            "fixed" => Some(Self::Fixed),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Cyclic => "cyclic",
            Self::Fixed => "fixed",
            Self::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Int(i64),
}

impl Value {
    fn json(&self) -> String {
        match self {
            Self::Text(text) => json_string(text),
            Self::Int(number) => number.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub allowed: bool,
    pub profile: Option<String>,
    pub profile_choices: Vec<String>,
    pub brightness: Option<i64>,
    pub max_brightness: Option<i64>,
    pub keyboard_mode: Option<String>,
    pub keyboard_modes: Vec<String>,
    pub issues: Vec<String>,
}

impl Status {
    pub fn to_json(&self) -> String {
        let choices = self
            .profile_choices
            .iter()
            .map(|choice| json_string(choice))
            .collect::<Vec<_>>()
            .join(",");
        let issues = self
            .issues
            .iter()
            .map(|issue| json_string(issue))
            .collect::<Vec<_>>()
            .join(",");
        let modes = self
            .keyboard_modes
            .iter()
            .map(|mode| json_string(mode))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"ok\":true,\"data\":{{\"allowed\":{},\"profile\":{},\"profile_choices\":[{}],\"brightness\":{},\"max_brightness\":{},\"keyboard_mode\":{},\"keyboard_modes\":[{}],\"issues\":[{}]}}}}",
            self.allowed,
            option_text(&self.profile),
            choices,
            option_number(self.brightness),
            option_number(self.max_brightness),
            option_text(&self.keyboard_mode),
            modes,
            issues
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub kind: &'static str,
    pub requested: Value,
    pub previous: Value,
    pub readback: Value,
    pub warning: Option<String>,
}

impl Change {
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"ok\":true,\"data\":{");
        write!(
            out,
            "\"kind\":{},\"requested\":{},\"previous\":{},\"readback\":{},\"changed\":true",
            json_string(self.kind),
            self.requested.json(),
            self.previous.json(),
            self.readback.json()
        )
        .expect("writing to a String cannot fail");
        if let Some(warning) = &self.warning {
            write!(out, ",\"warning\":{}", json_string(warning))
                .expect("writing to a String cannot fail");
        }
        out.push_str("}}");
        out
    }
}

#[derive(Debug)]
pub struct HelperError {
    pub code: &'static str,
    pub message: String,
    pub restored: Option<bool>,
}

impl HelperError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            restored: None,
        }
    }

    pub fn to_json(&self) -> String {
        let mut out = format!(
            "{{\"ok\":false,\"error\":{{\"code\":{},\"message\":{}",
            json_string(self.code),
            json_string(&self.message)
        );
        if let Some(restored) = self.restored {
            write!(out, ",\"restored\":{restored}").expect("writing to a String cannot fail");
        }
        out.push_str("}}");
        out
    }
}

pub fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch < '\u{20}' => {
                write!(out, "\\u{:04x}", ch as u32).expect("writing to a String cannot fail");
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn option_text(value: &Option<String>) -> String {
    value.as_deref().map(json_string).unwrap_or_else(|| "null".into())
}

fn option_number(value: Option<i64>) -> String {
    value.map(|number| number.to_string()).unwrap_or_else(|| "null".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_string_escapes_control_characters() {
        assert_eq!(json_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }

    #[test]
    fn keyboard_mode_round_trips() {
        for mode in [KeyboardMode::Off, KeyboardMode::Cyclic, KeyboardMode::Fixed, KeyboardMode::Custom] {
            assert_eq!(KeyboardMode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(KeyboardMode::parse("bogus"), None);
    }

    #[test]
    fn status_serializes_nullable_values() {
        let status = Status {
            allowed: true,
            profile: Some("balanced".into()),
            profile_choices: vec!["balanced".into(), "low-power".into()],
            brightness: Some(2),
            max_brightness: Some(3),
            keyboard_mode: None,
            keyboard_modes: vec!["cyclic".into(), "fixed".into()],
            issues: Vec::new(),
        };
        assert_eq!(
            status.to_json(),
            "{\"ok\":true,\"data\":{\"allowed\":true,\"profile\":\"balanced\",\"profile_choices\":[\"balanced\",\"low-power\"],\"brightness\":2,\"max_brightness\":3,\"keyboard_mode\":null,\"keyboard_modes\":[\"cyclic\",\"fixed\"],\"issues\":[]}}"
        );
    }
}
