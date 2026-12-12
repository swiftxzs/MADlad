//! One running copy per data folder. A second launch asks the first to show its
//! window, then exits.
//!
//! A named event does both jobs: whoever creates it is the running copy, and
//! setting it is the request to come to the front.

#[cfg(windows)]
mod imp {
    use sha2::{Digest, Sha256};
    use std::path::Path;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, SetEvent, WaitForSingleObject, INFINITE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, ASFW_ANY,
    };

    pub struct Instance(HANDLE);

    // SAFETY: an event handle may be waited on from any thread.
    unsafe impl Send for Instance {}

    /// `None` if a copy is already running; with `show`, it is asked to appear.
    pub fn claim(data_dir: &Path, show: bool) -> Option<Instance> {
        let canonical = std::fs::canonicalize(data_dir).unwrap_or_else(|_| data_dir.to_path_buf());
        let normalized = canonical
            .to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase();
        let digest = Sha256::digest(normalized.as_bytes());
        let hash_hex = hex::encode(&digest[..8]);
        let name: Vec<u16> = format!("Local\\openmad-rs-{hash_hex}\0")
            .encode_utf16()
            .collect();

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
                    // Prefer scoping foreground permission to the running openmad-rs PID.
                    let title: Vec<u16> = "openmad-rs\0".encode_utf16().collect();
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

    pub fn claim(_data_dir: &std::path::Path, _show: bool) -> Option<Instance> {
        Some(Instance)
    }

    impl Instance {
        pub fn on_second_launch(self, _show: impl Fn() + Send + 'static) {}
    }
}

pub use imp::claim;
