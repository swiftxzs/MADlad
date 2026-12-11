use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub start_at_login: bool,
    /// For keyboards without RGB: leaves the lighting controls out of the app.
    #[serde(default)]
    pub hide_lighting: bool,
    /// Closing the window keeps the app running in the tray instead of quitting.
    #[serde(default)]
    pub close_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_at_login: get_start_at_login(),
            hide_lighting: false,
            close_to_tray: false,
        }
    }
}

impl AppSettings {
    pub fn load(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let stripped = raw.trim_start_matches('\u{feff}');
        let mut s: Self = serde_json::from_str(stripped).unwrap_or_default();
        s.start_at_login = get_start_at_login();
        s
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        crate::paths::atomic_write(path, text.as_bytes())
    }
}

#[cfg(windows)]
mod win_reg {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
        REG_VALUE_TYPE,
    };

    const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const RUN_KEY_NAME: &str = "openmad-rs";

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    pub fn get_start_at_login() -> bool {
        let subkey = to_wide(RUN_KEY_PATH);
        let val_name = to_wide(RUN_KEY_NAME);
        let mut hkey: HKEY = std::ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
                != ERROR_SUCCESS
            {
                return false;
            }
            let mut len = 0u32;
            let mut kind: REG_VALUE_TYPE = 0;
            let rc = RegQueryValueExW(
                hkey,
                val_name.as_ptr(),
                std::ptr::null_mut(),
                &mut kind,
                std::ptr::null_mut(),
                &mut len,
            );
            RegCloseKey(hkey);
            rc == ERROR_SUCCESS && kind == REG_SZ && len > 2
        }
    }

    pub fn set_start_at_login(enabled: bool) -> bool {
        let subkey = to_wide(RUN_KEY_PATH);
        let val_name = to_wide(RUN_KEY_NAME);
        let mut hkey: HKEY = std::ptr::null_mut();
        unsafe {
            if RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            ) != ERROR_SUCCESS
            {
                return get_start_at_login();
            }
            if enabled {
                if let Ok(exe_path) = std::env::current_exe() {
                    let mut wide: Vec<u16> = Vec::new();
                    wide.push(b'"' as u16);
                    wide.extend(exe_path.as_os_str().encode_wide());
                    wide.extend(OsStr::new("\" --minimized").encode_wide());
                    wide.push(0);
                    let byte_len = (wide.len() * 2) as u32;
                    let _ = RegSetValueExW(
                        hkey,
                        val_name.as_ptr(),
                        0,
                        REG_SZ,
                        wide.as_ptr().cast::<u8>(),
                        byte_len,
                    );
                }
            } else {
                let _ = RegDeleteValueW(hkey, val_name.as_ptr());
            }
            RegCloseKey(hkey);
        }
        get_start_at_login()
    }
}

#[cfg(not(windows))]
mod win_reg {
    pub fn get_start_at_login() -> bool {
        false
    }
    pub fn set_start_at_login(_enabled: bool) -> bool {
        false
    }
}

pub use win_reg::{get_start_at_login, set_start_at_login};
