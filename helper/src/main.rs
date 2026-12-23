// SPDX-License-Identifier: GPL-2.0-or-later

use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::ExitCode;

use mechrevo_panel_helper::model::{
    HelperError, KeyboardMode, CODE_INVALID, CODE_PERMISSION, CODE_USAGE,
};
use mechrevo_panel_helper::sysfs;

const HELP: &str = concat!(
"mechrevo-panel-helper ",
env!("CARGO_PKG_VERSION"),
"

Usage:
  mechrevo-panel-helper status
  mechrevo-panel-helper brightness <0..max>
  mechrevo-panel-helper keyboard-mode <cyclic|fixed>

status is read-only and needs no privileges. The write commands require root
and are intended to run through the restricted polkit rule from packaging/.
All results are JSON on stdout; errors exit with status 2.
"
);

fn is_root() -> bool {
    fs::metadata("/proc/self").map(|meta| meta.uid() == 0).unwrap_or(false)
}

fn require_root() -> Result<(), HelperError> {
    if is_root() {
        Ok(())
    } else {
        Err(HelperError::new(
            CODE_PERMISSION,
            "write commands require root; run through pkexec/mechrevo-panel-helper",
        ))
    }
}

fn run(args: &[String]) -> Result<String, HelperError> {
    match args {
        [cmd] if cmd == "status" => Ok(sysfs::status(Path::new("/")).to_json()),
        [cmd, level] if cmd == "brightness" => {
            require_root()?;
            let level = level.parse::<i64>().map_err(|_| {
                HelperError::new(CODE_INVALID, format!("brightness must be an integer: {level}"))
            })?;
            sysfs::set_brightness(Path::new("/"), level).map(|change| change.to_json())
        }
        [cmd, mode] if cmd == "keyboard-mode" => {
            require_root()?;
            let mode = KeyboardMode::parse(mode).ok_or_else(|| {
                HelperError::new(
                    CODE_INVALID,
                    format!("keyboard mode must be off, cyclic, fixed or custom: {mode}"),
                )
            })?;
            sysfs::set_keyboard_mode(Path::new("/"), &mode).map(|change| change.to_json())
        }
        [] => Err(HelperError::new(CODE_USAGE, "missing command; use --help")),
        _ => Err(HelperError::new(CODE_USAGE, "invalid arguments; use --help")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("{}", error.to_json());
            eprintln!("{}: {}", error.code, error.message);
            ExitCode::from(2)
        }
    }
}
