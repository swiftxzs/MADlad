use std::path::PathBuf;
use std::sync::OnceLock;

const EMBEDDED_VERSION_INI: &str = include_str!("../version.ini");

#[derive(Debug, Clone)]
pub struct AppIdentity {
    pub name: String,
    pub version: String,
    pub repo: String,
    pub publisher: String,
    pub url: String,
}

impl Default for AppIdentity {
    fn default() -> Self {
        Self {
            name: "MADlad".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            repo: "swiftxzs/MADlad".to_string(),
            publisher: "swiftxzs".to_string(),
            url: "https://github.com/swiftxzs/MADlad".to_string(),
        }
    }
}

fn is_valid_repo_slug(s: &str) -> bool {
    let Some((owner, repo)) = s.split_once('/') else {
        return false;
    };
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return false;
    }
    let ok = |part: &str| {
        part.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    };
    ok(owner) && ok(repo)
}

fn parse_version_ini(text: &str) -> AppIdentity {
    let mut id = AppIdentity::default();
    let mut in_app = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_app = line[1..line.len() - 1].trim().eq_ignore_ascii_case("app");
            continue;
        }
        if !in_app {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim().to_string();
            match key {
                "name" if !val.is_empty() => id.name = val,
                "version" if !val.is_empty() => id.version = val,
                "repo" if is_valid_repo_slug(&val) => id.repo = val,
                "publisher" if !val.is_empty() => id.publisher = val,
                "url" if val.starts_with("https://") => id.url = val,
                _ => {}
            }
        }
    }
    id
}

fn locate_external_ini() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("version.ini");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    #[cfg(debug_assertions)]
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("version.ini");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

pub fn app_identity() -> &'static AppIdentity {
    static IDENTITY: OnceLock<AppIdentity> = OnceLock::new();
    IDENTITY.get_or_init(|| {
        if let Some(path) = locate_external_ini() {
            if let Ok(text) = std::fs::read_to_string(path) {
                return parse_version_ini(&text);
            }
        }
        parse_version_ini(EMBEDDED_VERSION_INI)
    })
}
