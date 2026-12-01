//! "Start with Windows" via the per-user Run key.
//! HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AQUA = "<exe>" --autostart
//! The uninstaller removes the same value (see nsis/hooks.nsh).

use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "AQUA";
pub const AUTOSTART_ARG: &str = "--autostart";

fn command_line() -> std::io::Result<String> {
    let exe = std::env::current_exe()?;
    Ok(format!("\"{}\" {AUTOSTART_ARG}", exe.display()))
}

/// Task Manager's "Disable" on the Startup tab is stored here, separately from
/// the Run key. Turning autostart on inside AQUA should clear that block,
/// otherwise Windows would silently keep ignoring the Run entry.
const APPROVED_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

fn clear_task_manager_block() {
    if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(APPROVED_KEY, KEY_READ | KEY_WRITE) {
        if let Ok(v) = k.get_raw_value(VALUE) {
            // First byte 0x02 = enabled, 0x03 = disabled by the user.
            if v.bytes.first().copied().unwrap_or(2) & 1 == 1 && k.delete_value(VALUE).is_ok() {
                log::info!("startup: cleared Task Manager block");
            }
        }
    }
}

#[allow(dead_code)]
pub fn is_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN_KEY, KEY_READ)
        .and_then(|k| k.get_value::<String, _>(VALUE))
        .is_ok()
}

/// Make the registry match the setting. Also refreshes the path, so moving or
/// updating the app keeps autostart pointing at the right executable.
pub fn apply(enabled: bool) -> Result<(), String> {
    // Never register a development build: it would launch a debug binary at login.
    if cfg!(debug_assertions) && enabled {
        log::info!("startup: skipping registration in a debug build");
        return Ok(());
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(RUN_KEY, KEY_READ | KEY_WRITE)
        .map_err(|e| format!("cannot open Run key: {e}"))?;
    if enabled {
        let cmd = command_line().map_err(|e| e.to_string())?;
        let current: Option<String> = key.get_value(VALUE).ok();
        if current.as_deref() != Some(cmd.as_str()) {
            key.set_value(VALUE, &cmd).map_err(|e| format!("cannot write Run value: {e}"))?;
            log::info!("startup: registered");
        }
        clear_task_manager_block();
    } else if key.get_value::<String, _>(VALUE).is_ok() {
        key.delete_value(VALUE).map_err(|e| format!("cannot remove Run value: {e}"))?;
        log::info!("startup: unregistered");
    }
    Ok(())
}
