use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

/// Kept from before the rename, so existing profiles and backups stay in use.
const DATA_FOLDER: &str = "OpenMAD";

static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn is_dev_checkout() -> bool {
    #[cfg(debug_assertions)]
    {
        if let Ok(cwd) = std::env::current_dir() {
            if cwd.join("Cargo.toml").exists() && cwd.join("src").join("protocol.rs").exists() {
                return true;
            }
        }
    }
    false
}

/// Crash-safe file write via a sibling temporary file + rename.
pub fn atomic_write(path: &std::path::Path, content: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".{file_name}.{pid}.{nanos}.{seq}.tmp"));
    std::fs::write(&tmp, content).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub fn data_dir() -> PathBuf {
    for var in ["MADLAD_DATA_DIR", "OPENMAD_DATA_DIR"] {
        if let Ok(custom) = std::env::var(var) {
            if !custom.trim().is_empty() {
                return PathBuf::from(custom);
            }
        }
    }
    if is_dev_checkout() {
        if let Ok(cwd) = std::env::current_dir() {
            return cwd;
        }
    }
    let app_name = DATA_FOLDER;
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join(app_name);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local).join(app_name);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join("AppData")
                .join("Roaming")
                .join(app_name);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn profile_dir() -> PathBuf {
    data_dir().join("profiles")
}

pub fn backups_dir() -> PathBuf {
    data_dir().join("backups")
}

pub fn reports_dir() -> PathBuf {
    data_dir().join("reports")
}

pub fn switcher_config_path() -> PathBuf {
    data_dir().join("switcher.json")
}

pub fn switcher_log_path() -> PathBuf {
    data_dir().join("switcher.log")
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn onboard_path() -> PathBuf {
    data_dir().join("onboard.json")
}

pub fn unlocked_boards_path() -> PathBuf {
    data_dir().join("unlocked_boards.json")
}

pub fn led_gain_path() -> PathBuf {
    data_dir().join("led_gain.json")
}
