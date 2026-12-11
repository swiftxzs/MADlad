use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::device::{Mad68, OpenOptions};
use crate::profile::{available_profiles, Profile};

pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundApp {
    pub exe: String,
    pub path: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct RunningProcess {
    pub exe: String,
    pub path: String,
    pub title: String,
}

#[cfg(windows)]
mod win_fg {
    use super::{ForegroundApp, RunningProcess};
    use std::collections::HashMap;
    use std::path::Path;
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsWindowVisible,
    };

    fn window_title(hwnd: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if got <= 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..got as usize])
        }
    }

    fn pid_image_path(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return String::new();
            }
            let mut buf = vec![0u16; 4096];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(handle);
            if ok == 0 || size == 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..size as usize])
        }
    }

    pub fn foreground_app() -> Option<ForegroundApp> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return None;
            }
            let title = window_title(hwnd);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return Some(ForegroundApp {
                    exe: String::new(),
                    path: String::new(),
                    title,
                });
            }
            let path = pid_image_path(pid);
            let exe = Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            Some(ForegroundApp { exe, path, title })
        }
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let title = window_title(hwnd).trim().to_string();
        if title.is_empty() {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }
        let path = pid_image_path(pid);
        if path.is_empty() {
            return 1;
        }
        let Some(exe) = Path::new(&path).file_name().and_then(|s| s.to_str()) else {
            return 1;
        };
        if exe.is_empty() {
            return 1;
        }
        let map = &mut *(lparam as *mut HashMap<String, RunningProcess>);
        let exe = exe.to_string();
        map.entry(exe.to_lowercase()).or_insert_with(|| RunningProcess {
            exe,
            path,
            title,
        });
        1
    }

    pub fn list_windowed_processes() -> Vec<RunningProcess> {
        let mut map: HashMap<String, RunningProcess> = HashMap::new();
        unsafe {
            EnumWindows(Some(enum_cb), (&mut map as *mut HashMap<String, RunningProcess>) as LPARAM);
        }
        let mut list: Vec<RunningProcess> = map.into_values().collect();
        list.sort_by(|a, b| a.exe.to_lowercase().cmp(&b.exe.to_lowercase()));
        list
    }
}

#[cfg(not(windows))]
mod win_fg {
    use super::{ForegroundApp, RunningProcess};
    pub fn foreground_app() -> Option<ForegroundApp> {
        None
    }
    pub fn list_windowed_processes() -> Vec<RunningProcess> {
        Vec::new()
    }
}

pub use win_fg::{foreground_app, list_windowed_processes};

fn glob_match_ci(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let mut dp = vec![vec![false; t.len() + 1]; p.len() + 1];
    dp[0][0] = true;
    for i in 1..=p.len() {
        if p[i - 1] == '*' {
            dp[i][0] = dp[i - 1][0];
        }
        for j in 1..=t.len() {
            if p[i - 1] == '*' {
                dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
            } else if p[i - 1] == '?' || p[i - 1] == t[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            }
        }
    }
    dp[p.len()][t.len()]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub profile: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
}

impl Rule {
    pub fn matches(&self, app: &ForegroundApp) -> bool {
        if let Some(ref exe) = self.exe {
            if !glob_match_ci(exe, &app.exe) {
                return false;
            }
        }
        if let Some(ref title) = self.title_contains {
            if !app.title.to_lowercase().contains(&title.to_lowercase()) {
                return false;
            }
        }
        self.exe.is_some() || self.title_contains.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitcherConfig {
    #[serde(default = "default_cfg_version")]
    pub config_version: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub default_profile: String,
    #[serde(default = "default_poll_ms")]
    pub poll_interval_ms: u64,
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,
    #[serde(default = "default_min_dwell_ms")]
    pub min_dwell_ms: u64,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn default_cfg_version() -> u32 {
    CONFIG_VERSION
}
fn default_true() -> bool {
    true
}
fn default_poll_ms() -> u64 {
    400
}
fn default_debounce_ms() -> u64 {
    800
}
fn default_min_dwell_ms() -> u64 {
    3000
}

impl Default for SwitcherConfig {
    fn default() -> Self {
        Self {
            config_version: CONFIG_VERSION,
            enabled: true,
            default_profile: String::new(),
            poll_interval_ms: 400,
            debounce_ms: 800,
            min_dwell_ms: 3000,
            rules: Vec::new(),
        }
    }
}

impl SwitcherConfig {
    pub fn resolve(&self, app: Option<&ForegroundApp>) -> Option<String> {
        if let Some(a) = app {
            for rule in &self.rules {
                if rule.matches(a) {
                    return Some(rule.profile.clone());
                }
            }
        }
        if self.default_profile.is_empty() {
            None
        } else {
            Some(self.default_profile.clone())
        }
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let stripped = raw.trim_start_matches('\u{feff}');
        let cfg: Self = serde_json::from_str(stripped).map_err(|e| e.to_string())?;
        if cfg.config_version > CONFIG_VERSION {
            return Err(format!(
                "unsupported config_version {}, expected {} or older",
                cfg.config_version, CONFIG_VERSION
            ));
        }
        Ok(cfg)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut copy = self.clone();
        copy.config_version = CONFIG_VERSION;
        let text = serde_json::to_string_pretty(&copy).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct SwitchEvent {
    pub app: Option<ForegroundApp>,
    pub profile: String,
    pub writes: usize,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitcherHealth {
    Active,
    Paused,
    Error,
}

#[derive(Debug, Clone)]
pub struct SwitcherStatus {
    pub enabled: bool,
    pub health: SwitcherHealth,
    pub active_profile: Option<String>,
    pub current_app: Option<ForegroundApp>,
    pub last_note: String,
}

pub struct SwitcherState {
    pub config: SwitcherConfig,
    pub active_profile: Option<String>,
    pub current_app: Option<ForegroundApp>,
    pub last_note: String,
    pub health: SwitcherHealth,
    last_switch_at: Instant,
    candidate: Option<String>,
    candidate_since: Instant,
    retry_after: Instant,
    consecutive_failures: usize,
}

const BACKOFF_SECONDS: &[u64] = &[2, 5, 15, 60];

pub struct Switcher {
    profile_dir: PathBuf,
    config_path: PathBuf,
    log_path: PathBuf,
    dry_run: bool,
    inner: Arc<Mutex<SwitcherState>>,
}

impl Switcher {
    pub fn new(
        profile_dir: PathBuf,
        config_path: PathBuf,
        log_path: PathBuf,
        dry_run: bool,
    ) -> Self {
        let config = if config_path.exists() {
            SwitcherConfig::load(&config_path).unwrap_or_default()
        } else {
            let c = SwitcherConfig::default();
            let _ = c.save(&config_path);
            c
        };
        let health = if config.enabled {
            SwitcherHealth::Active
        } else {
            SwitcherHealth::Paused
        };
        let now = Instant::now();
        let past = now - Duration::from_secs(60);
        Self {
            profile_dir,
            config_path,
            log_path,
            dry_run,
            inner: Arc::new(Mutex::new(SwitcherState {
                config,
                active_profile: None,
                current_app: None,
                last_note: String::new(),
                health,
                last_switch_at: past,
                candidate: None,
                candidate_since: now,
                retry_after: now,
                consecutive_failures: 0,
            })),
        }
    }

    pub fn status(&self) -> SwitcherStatus {
        let s = self.inner.lock().unwrap();
        SwitcherStatus {
            enabled: s.config.enabled,
            health: s.health.clone(),
            active_profile: s.active_profile.clone(),
            current_app: s.current_app.clone(),
            last_note: s.last_note.clone(),
        }
    }

    pub fn available_profiles(&self) -> Vec<String> {
        available_profiles(&self.profile_dir)
    }

    pub fn set_enabled(&self, enabled: bool) {
        {
            let mut s = self.inner.lock().unwrap();
            s.config.enabled = enabled;
            s.health = if enabled {
                SwitcherHealth::Active
            } else {
                SwitcherHealth::Paused
            };
            s.last_note = if enabled {
                String::new()
            } else {
                "auto-switch paused".to_string()
            };
        }
        self.save_enabled_to_disk(enabled);
    }

    fn save_enabled_to_disk(&self, enabled: bool) {
        let mut on_disk = if self.config_path.exists() {
            match SwitcherConfig::load(&self.config_path) {
                Ok(c) => c,
                Err(_) => return,
            }
        } else {
            SwitcherConfig::default()
        };
        on_disk.enabled = enabled;
        if on_disk.save(&self.config_path).is_ok() {
            let mut s = self.inner.lock().unwrap();
            s.config.rules = on_disk.rules;
            s.config.default_profile = on_disk.default_profile;
        }
    }

    pub fn reload_config(&self) {
        if let Ok(fresh) = SwitcherConfig::load(&self.config_path) {
            let mut s = self.inner.lock().unwrap();
            let enabled = fresh.enabled;
            s.config = fresh;
            s.health = if enabled {
                SwitcherHealth::Active
            } else {
                SwitcherHealth::Paused
            };
            s.last_note = "config reloaded".to_string();
        }
    }

    pub fn reload_rules_preserve_enabled(&self) {
        if let Ok(fresh) = SwitcherConfig::load(&self.config_path) {
            let mut s = self.inner.lock().unwrap();
            s.config.rules = fresh.rules;
            s.config.default_profile = fresh.default_profile;
            s.config.poll_interval_ms = fresh.poll_interval_ms;
            s.config.debounce_ms = fresh.debounce_ms;
            s.config.min_dwell_ms = fresh.min_dwell_ms;
        }
    }

    pub fn set_active_profile_hint(&self, name: Option<String>) {
        let mut s = self.inner.lock().unwrap();
        s.active_profile = name;
        s.last_switch_at = Instant::now();
    }

    fn log_event(&self, ev: &SwitchEvent) {
        if ev.writes > 0 || !ev.note.is_empty() {
            let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
            let exe = ev
                .app
                .as_ref()
                .map(|a| a.exe.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("-");
            let line = format!(
                "{ts}  app={exe:<24} profile={:<12} writes={:<4} {}",
                ev.profile, ev.writes, ev.note
            );
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log_path)
            {
                use std::io::Write;
                let _ = writeln!(file, "{line}");
            }
        }
    }

    fn note_failure(s: &mut SwitcherState, now: Instant) -> u64 {
        let idx = s.consecutive_failures.min(BACKOFF_SECONDS.len() - 1);
        let secs = BACKOFF_SECONDS[idx];
        s.retry_after = now + Duration::from_secs(secs);
        s.consecutive_failures += 1;
        s.health = SwitcherHealth::Error;
        secs
    }

    fn note_success(s: &mut SwitcherState, now: Instant, name: &str) {
        s.active_profile = Some(name.to_string());
        s.last_switch_at = now;
        s.retry_after = now;
        s.consecutive_failures = 0;
        s.health = if s.config.enabled {
            SwitcherHealth::Active
        } else {
            SwitcherHealth::Paused
        };
    }

    pub fn apply_profile(&self, name: &str, force: bool) -> SwitchEvent {
        let now = Instant::now();
        let current_app = {
            let s = self.inner.lock().unwrap();
            if !force && s.active_profile.as_deref() == Some(name) {
                return SwitchEvent {
                    app: s.current_app.clone(),
                    profile: name.to_string(),
                    writes: 0,
                    note: "already active".into(),
                };
            }
            s.current_app.clone()
        };

        let path = self.profile_dir.join(format!("{name}.json"));
        let prof = match Profile::load(&path) {
            Ok(p) => p,
            Err(err) => {
                let mut s = self.inner.lock().unwrap();
                Self::note_failure(&mut s, now);
                let note = if !path.exists() {
                    format!("profile '{name}' not found")
                } else {
                    format!("profile '{name}' unreadable: {err}")
                };
                s.last_note = note.clone();
                let ev = SwitchEvent {
                    app: current_app,
                    profile: name.to_string(),
                    writes: 0,
                    note,
                };
                self.log_event(&ev);
                return ev;
            }
        };

        let opts = OpenOptions {
            writes: !self.dry_run,
            ..Default::default()
        };
        let res = (|| -> Result<(usize, String), String> {
            let mut kb = Mad68::open(opts)?;
            let plan = prof.plan(&mut kb, false)?;
            if plan.is_empty() {
                return Ok((0, "device already matched".into()));
            }
            if self.dry_run {
                return Ok((
                    0,
                    format!("dry run: would send {} packet(s)", plan.packet_estimate()),
                ));
            }
            let packets = plan.execute(&kb, false)?;
            Ok((packets, String::new()))
        })();

        let mut s = self.inner.lock().unwrap();
        let ev = match res {
            Ok((writes, note)) => {
                Self::note_success(&mut s, now, name);
                s.last_note = note.clone();
                SwitchEvent {
                    app: current_app,
                    profile: name.to_string(),
                    writes,
                    note,
                }
            }
            Err(err) => {
                let retry_in = Self::note_failure(&mut s, now);
                let note = format!("apply failed: {err} (retry in {retry_in}s)");
                s.last_note = note.clone();
                SwitchEvent {
                    app: current_app,
                    profile: name.to_string(),
                    writes: 0,
                    note,
                }
            }
        };
        drop(s);
        self.log_event(&ev);
        ev
    }

    pub fn poll_once(&self) -> Option<SwitchEvent> {
        let app = foreground_app();
        let want = {
            let mut s = self.inner.lock().unwrap();
            s.current_app = app.clone();
            if !s.config.enabled {
                return None;
            }
            let Some(want) = s.config.resolve(app.as_ref()) else {
                s.candidate = None;
                return None;
            };
            let now = Instant::now();
            if s.candidate.as_deref() != Some(&want) {
                s.candidate = Some(want);
                s.candidate_since = now;
                s.retry_after = now;
                s.consecutive_failures = 0;
                return None;
            }
            if s.active_profile.as_deref() == Some(&want) {
                return None;
            }
            if now < s.retry_after {
                return None;
            }
            if now.duration_since(s.candidate_since).as_millis() < s.config.debounce_ms as u128 {
                return None;
            }
            if now.duration_since(s.last_switch_at).as_millis() < s.config.min_dwell_ms as u128 {
                return None;
            }
            want
        };
        Some(self.apply_profile(&want, false))
    }

    pub fn poll_interval_ms(&self) -> u64 {
        self.inner.lock().unwrap().config.poll_interval_ms.max(100)
    }

    pub fn startup_apply(&self) {
        let app = foreground_app();
        let want = {
            let mut s = self.inner.lock().unwrap();
            s.current_app = app.clone();
            if !s.config.enabled {
                None
            } else {
                s.config.resolve(app.as_ref())
            }
        };
        if let Some(name) = want {
            self.apply_profile(&name, false);
        }
    }
}

pub fn reconcile_rules(profile_dir: &Path, config_path: &Path) -> usize {
    let mut cfg = if config_path.exists() {
        match SwitcherConfig::load(config_path) {
            Ok(c) => c,
            Err(_) => return 0,
        }
    } else {
        SwitcherConfig::default()
    };

    let mut wanted = Vec::new();
    for name in available_profiles(profile_dir) {
        let p = profile_dir.join(format!("{name}.json"));
        if let Ok(prof) = Profile::load(&p) {
            for t in prof.trigger_list() {
                wanted.push(Rule {
                    profile: name.clone(),
                    exe: if t.exe.is_empty() { None } else { Some(t.exe) },
                    title_contains: if t.title.is_empty() { None } else { Some(t.title) },
                });
            }
        }
    }

    if cfg.rules == wanted {
        return 0;
    }
    cfg.rules = wanted;
    let count = cfg.rules.len();
    let _ = cfg.save(config_path);
    count
}

pub fn sync_rule_for(profile_dir: &Path, config_path: &Path, name: &str, prof: &Profile) {
    let mut cfg = if config_path.exists() {
        SwitcherConfig::load(config_path).unwrap_or_default()
    } else {
        SwitcherConfig::default()
    };

    let triggers = prof.trigger_list();
    let exes: std::collections::HashSet<String> = triggers
        .iter()
        .filter(|t| !t.exe.is_empty() && t.title.is_empty())
        .map(|t| t.exe.to_lowercase())
        .collect();

    cfg.rules.retain(|r| {
        if r.profile == name {
            return false;
        }
        if let Some(ref exe) = r.exe {
            if r.title_contains.is_none() && exes.contains(&exe.to_lowercase()) {
                return false;
            }
        }
        true
    });

    for t in triggers {
        cfg.rules.push(Rule {
            profile: name.to_string(),
            exe: if t.exe.is_empty() { None } else { Some(t.exe) },
            title_contains: if t.title.is_empty() { None } else { Some(t.title) },
        });
    }
    let _ = cfg.save(config_path);
}

pub fn switcher_references(config_path: &Path, name: &str) -> Vec<String> {
    let Ok(cfg) = SwitcherConfig::load(config_path) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    if cfg.default_profile == name {
        hits.push("default_profile".to_string());
    }
    for r in cfg.rules {
        if r.profile == name {
            hits.push(
                r.exe
                    .or(r.title_contains)
                    .unwrap_or_else(|| "rule".to_string()),
            );
        }
    }
    hits
}

#[allow(dead_code)]
fn _unused_hash_map(_m: HashMap<String, String>) {}
