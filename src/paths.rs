use std::path::PathBuf;

/// Kept from before the rename, so existing profiles and backups stay in use.
const DATA_FOLDER: &str = "OpenMAD";

pub fn is_dev_checkout() -> bool {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("Cargo.toml").exists() && cwd.join("src").join("protocol.rs").exists() {
            return true;
        }
    }
    false
}

pub fn data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("OPENMAD_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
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
        return PathBuf::from(home).join("AppData").join("Roaming").join(app_name);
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
