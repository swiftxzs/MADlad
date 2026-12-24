//! One running copy per data folder. A second launch asks the first to show its
//! window, then exits.
//!
//! A named event does both jobs: whoever creates it is the running copy, and
//! setting it is the request to come to the front.

#[cfg(windows)]
mod imp {
    use sha2::{Digest, Sha256};
    use std::path::{Path, PathBuf};
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, ASFW_ANY,
    };

    pub struct Instance(HANDLE);

    // SAFETY: an event handle may be waited on from any thread.
    unsafe impl Send for Instance {}

    /// Canonicalize `path` even if leaf directories do not exist yet by
    /// canonicalizing the deepest existing ancestor (resolving Windows 8.3
    /// short names like `RUNNER~1` and junctions) and re-appending the tail.
    fn canonicalize_best_effort(path: &Path) -> PathBuf {
        if let Ok(c) = std::fs::canonicalize(path) {
            return c;
        }
        let mut tail = Vec::new();
        let mut cur = path;
        while let Some(name) = cur.file_name() {
            tail.push(name.to_os_string());
            match cur.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => {
                    cur = parent;
                    if let Ok(mut base) = std::fs::canonicalize(cur) {
                        for part in tail.into_iter().rev() {
                            base.push(part);
                        }
                        return base;
                    }
                }
                _ => break,
            }
        }
        path.to_path_buf()
    }

    pub(crate) fn event_name(data_dir: &Path) -> String {
        let canonical = canonicalize_best_effort(data_dir);
        let raw = canonical.to_string_lossy().replace('/', "\\");
        let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
        let normalized = stripped.trim_end_matches('\\').to_lowercase();
        let digest = Sha256::digest(normalized.as_bytes());
        let hash_hex = hex::encode(&digest[..8]);
        format!("Local\\MADlad-{hash_hex}")
    }

    fn event_name_wide(data_dir: &Path) -> Vec<u16> {
        format!("{}\0", event_name(data_dir))
            .encode_utf16()
            .collect()
    }

    /// Returns true if another MADlad instance already owns this data folder.
    pub fn is_running(data_dir: &Path) -> bool {
        let name = event_name_wide(data_dir);
        // SAFETY: `name` is NUL-terminated and outlives the call.
        unsafe {
            let handle = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
            if handle.is_null() {
                false
            } else {
                CloseHandle(handle);
                true
            }
        }
    }

    /// `None` if a copy is already running; with `show`, it is asked to appear.
    pub fn claim(data_dir: &Path, show: bool) -> Option<Instance> {
        let _ = std::fs::create_dir_all(data_dir);
        let name = event_name_wide(data_dir);

        // SAFETY: `name` is NUL-terminated and outlives the call.
        unsafe {
            // Auto-reset, initially unset.
            let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
            if event.is_null() {
                // Could not create/open the event (e.g., access denied); don't claim ownership.
                return None;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if show {
                    // Prefer scoping foreground permission to the running MADlad PID.
                    let title: Vec<u16> = "MADlad\0".encode_utf16().collect();
                    let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
                    let mut pid = 0u32;
                    if !hwnd.is_null() {
                        GetWindowThreadProcessId(hwnd, &mut pid);
                    }
                    AllowSetForegroundWindow(if pid != 0 { pid } else { ASFW_ANY });
                    SetEvent(event);
                }
                CloseHandle(event);
                return None;
            }
            // The handle stays open for the life of the process.
            Some(Instance(event))
        }
    }

    impl Instance {
        pub fn on_second_launch(self, show: impl Fn() + Send + 'static) {
            if self.0.is_null() {
                return;
            }
            let _ = std::thread::Builder::new()
                .name("second-launch".into())
                .spawn(move || {
                    let this = self;
                    // SAFETY: the handle is never closed.
                    while unsafe { WaitForSingleObject(this.0, INFINITE) } == 0 {
                        show();
                    }
                });
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Instance;

    pub fn is_running(_data_dir: &std::path::Path) -> bool {
        false
    }

    pub fn claim(_data_dir: &std::path::Path, _show: bool) -> Option<Instance> {
        Some(Instance)
    }

    impl Instance {
        pub fn on_second_launch(self, _show: impl Fn() + Send + 'static) {}
    }
}

#[cfg(all(test, windows))]
pub(crate) use imp::event_name;
pub use imp::{claim, is_running};
