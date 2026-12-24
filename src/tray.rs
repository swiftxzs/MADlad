use image::{imageops::FilterType, Rgba, RgbaImage};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::profile::{available_profiles, safe_profile_name, Profile};
use crate::sampler::Sampler;
use crate::switcher::{Switcher, SwitcherHealth, SwitcherStatus};
use crate::ui::state::AsyncEvent;

const EMBEDDED_ICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

#[derive(Debug, Clone)]
pub enum TrayAction {
    OpenWindow,
    ToggleAutoSwitch,
    ApplyProfile(String),
    ApplyActiveKeymap,
    ReloadConfig,
    Quit,
}

fn load_base_rgba(size: u32) -> RgbaImage {
    if let Ok(img) = image::load_from_memory(EMBEDDED_ICON_ICO) {
        return img.to_rgba8();
    }
    let mut img = RgbaImage::new(size, size);
    for p in img.pixels_mut() {
        *p = Rgba([56, 142, 60, 255]);
    }
    img
}

fn make_tray_icons() -> (Icon, Icon, Icon) {
    let size = 32u32;
    let base = load_base_rgba(size);
    let resized = image::imageops::resize(&base, size, size, FilterType::Lanczos3);

    let with_badge = |base: &RgbaImage, dot_color: Option<Rgba<u8>>| -> Icon {
        let mut rgba = base.clone();
        if let Some(dot_color) = dot_color {
            let cx = (size - 7) as i32;
            let cy = (size - 7) as i32;
            let r_outer = 6i32;
            let r_inner = 4i32;
            for y in 0..size as i32 {
                for x in 0..size as i32 {
                    let dx = x - cx;
                    let dy = y - cy;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= r_inner * r_inner {
                        rgba.put_pixel(x as u32, y as u32, dot_color);
                    } else if d2 <= r_outer * r_outer {
                        rgba.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 210]));
                    }
                }
            }
        }
        Icon::from_rgba(rgba.into_raw(), size, size).expect("valid tray icon rgba")
    };

    (
        with_badge(&resized, None),
        with_badge(&resized, Some(Rgba([245, 152, 32, 255]))),
        with_badge(&resized, Some(Rgba([198, 40, 40, 255]))),
    )
}

fn truncate_utf16(s: &str, max_units: usize) -> String {
    let mut out = String::new();
    let mut units = 0usize;
    for ch in s.chars() {
        let len = ch.len_utf16();
        if units + len > max_units {
            break;
        }
        out.push(ch);
        units += len;
    }
    out
}

pub struct TrayController {
    tray: TrayIcon,
    id_map: Arc<Mutex<HashMap<MenuId, TrayAction>>>,
    last_icon_health: Option<SwitcherHealth>,
    last_tooltip: String,
    last_menu_signature: String,
    cached_profiles: Vec<String>,
    cached_active_profile: Option<String>,
    cached_active_has_keymap: bool,
    last_disk_scan: Option<Instant>,
    active_icon: Icon,
    paused_icon: Icon,
    error_icon: Icon,
}

impl TrayController {
    pub fn new(
        action_tx: std::sync::mpsc::Sender<TrayAction>,
        wake_ui: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        let (active_icon, paused_icon, error_icon) = make_tray_icons();

        let menu = Menu::new();
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("MADlad")
            .with_icon(active_icon.clone())
            .build()
            .map_err(|e| format!("tray init failed: {e}"))?;

        let id_map: Arc<Mutex<HashMap<MenuId, TrayAction>>> = Arc::new(Mutex::new(HashMap::new()));

        let map_clone = Arc::clone(&id_map);
        let tx_menu = action_tx.clone();
        let wake_menu = Arc::clone(&wake_ui);
        MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
            let act = map_clone
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&ev.id)
                .cloned();
            if let Some(a) = act {
                let _ = tx_menu.send(a);
                wake_menu();
            }
        }));

        let tx_click = action_tx;
        let wake_click = wake_ui;
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| match ev {
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
            | TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                let _ = tx_click.send(TrayAction::OpenWindow);
                wake_click();
            }
            _ => {}
        }));

        Ok(Self {
            tray,
            id_map,
            last_icon_health: None,
            last_tooltip: String::new(),
            last_menu_signature: String::new(),
            cached_profiles: Vec::new(),
            cached_active_profile: None,
            cached_active_has_keymap: false,
            last_disk_scan: None,
            active_icon,
            paused_icon,
            error_icon,
        })
    }

    pub fn invalidate_cache(&mut self) {
        self.last_disk_scan = None;
    }

    pub fn sync(&mut self, status: &SwitcherStatus, profile_dir: &Path) {
        let now = Instant::now();
        let active_changed = self.cached_active_profile != status.active_profile;
        let disk_stale = self
            .last_disk_scan
            .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(2));
        if disk_stale || active_changed {
            self.cached_profiles = available_profiles(profile_dir);
            self.cached_active_profile = status.active_profile.clone();
            self.cached_active_has_keymap = status
                .active_profile
                .as_deref()
                .and_then(|name| safe_profile_name(name).ok())
                .and_then(|safe| Profile::load(&profile_dir.join(format!("{safe}.json"))).ok())
                .is_some_and(|p| p.keymap_hex.is_some());
            self.last_disk_scan = Some(now);
        }
        let profiles = &self.cached_profiles;
        let active_has_keymap = self.cached_active_has_keymap;

        if self.last_icon_health.as_ref() != Some(&status.health) {
            self.last_icon_health = Some(status.health.clone());
            let icon = match status.health {
                SwitcherHealth::Active => &self.active_icon,
                SwitcherHealth::Paused => &self.paused_icon,
                SwitcherHealth::Error => &self.error_icon,
            };
            let _ = self.tray.set_icon(Some(icon.clone()));
        }

        let fg_exe = status
            .current_app
            .as_ref()
            .map(|a| a.exe.as_str())
            .unwrap_or("");
        let mut parts = vec![format!(
            "MADlad - {}",
            status.active_profile.as_deref().unwrap_or("?")
        )];
        if !fg_exe.is_empty() {
            parts.push(format!("fg: {fg_exe}"));
        }
        if !status.enabled {
            parts.push("auto-switch paused".into());
        }
        if !status.last_note.is_empty() {
            parts.push(status.last_note.clone());
        }
        let tip = truncate_utf16(&parts.join("\n"), 127);
        if tip != self.last_tooltip {
            self.last_tooltip = tip.clone();
            let _ = self.tray.set_tooltip(Some(tip));
        }

        // Only rebuild the Win32 menu when actual menu entries change — never on
        // every Alt-Tab foreground window change.
        let menu_sig = format!(
            "{}|{:?}|{}|{}",
            status.enabled,
            status.active_profile,
            profiles.join(","),
            active_has_keymap
        );
        if menu_sig == self.last_menu_signature {
            return;
        }
        self.last_menu_signature = menu_sig;

        let menu = Menu::new();
        let mut new_map = HashMap::new();

        let active_lbl = format!(
            "Active: {}",
            status.active_profile.as_deref().unwrap_or("none")
        );
        let _ = menu.append(&MenuItem::new(active_lbl, false, None));
        let _ = menu.append(&PredefinedMenuItem::separator());

        let auto_item = CheckMenuItem::new("Auto-switch", true, status.enabled, None);
        new_map.insert(auto_item.id().clone(), TrayAction::ToggleAutoSwitch);
        let _ = menu.append(&auto_item);
        let _ = menu.append(&PredefinedMenuItem::separator());

        for name in profiles {
            let checked = status.active_profile.as_deref() == Some(name.as_str());
            let item = CheckMenuItem::new(format!("Apply '{name}'"), true, checked, None);
            new_map.insert(item.id().clone(), TrayAction::ApplyProfile(name.clone()));
            let _ = menu.append(&item);
        }

        if active_has_keymap {
            let _ = menu.append(&PredefinedMenuItem::separator());
            let km_item = MenuItem::new("Apply this profile's key bindings", true, None);
            new_map.insert(km_item.id().clone(), TrayAction::ApplyActiveKeymap);
            let _ = menu.append(&km_item);
        }

        let _ = menu.append(&PredefinedMenuItem::separator());
        let open_item = MenuItem::new("Open", true, None);
        new_map.insert(open_item.id().clone(), TrayAction::OpenWindow);
        let _ = menu.append(&open_item);

        let reload_item = MenuItem::new("Re-read config", true, None);
        new_map.insert(reload_item.id().clone(), TrayAction::ReloadConfig);
        let _ = menu.append(&reload_item);

        let quit_item = MenuItem::new("Quit", true, None);
        new_map.insert(quit_item.id().clone(), TrayAction::Quit);
        let _ = menu.append(&quit_item);

        *self.id_map.lock().unwrap_or_else(|e| e.into_inner()) = new_map;
        self.tray.set_menu(Some(Box::new(menu)));
    }
}

/// What the tray needs the window to do.
pub enum WindowRequest {
    Show,
}

/// Everything behind the tray menu.
///
/// This must not run from the egui update loop: Windows sends a hidden window
/// no paint messages, so `update` stops the moment the app is closed to the
/// tray. A thread timer on the same thread keeps firing regardless.
pub struct TrayService {
    pub controller: TrayController,
    pub actions: Receiver<TrayAction>,
    pub window: Sender<WindowRequest>,
    pub events: Sender<AsyncEvent>,
    pub sampler: Arc<Sampler>,
    pub switcher: Arc<Switcher>,
    pub quit_requested: Arc<AtomicBool>,
    pub profile_dir: PathBuf,
    pub hwnd: isize,
    pub ctx: egui::Context,
}

thread_local! {
    static SERVICE: RefCell<Option<TrayService>> = const { RefCell::new(None) };
}

static TIMER_ID: AtomicUsize = AtomicUsize::new(0);

impl TrayService {
    fn tick(&mut self) {
        while let Ok(act) = self.actions.try_recv() {
            self.handle(act);
        }
        let status = self.switcher.status();
        self.controller.sync(&status, &self.profile_dir);
    }

    fn show(&self, request: WindowRequest) {
        // Un-hide natively first, so that egui starts running again.
        show_window(self.hwnd);
        let _ = self.window.send(request);
        self.ctx.request_repaint();
    }

    fn handle(&mut self, act: TrayAction) {
        match act {
            TrayAction::OpenWindow => self.show(WindowRequest::Show),
            TrayAction::ToggleAutoSwitch => {
                let enabled = self.switcher.status().enabled;
                self.switcher.set_enabled(!enabled);
            }
            TrayAction::ApplyProfile(name) => {
                if self.switcher.status().enabled {
                    self.switcher.set_enabled(false);
                }
                let switcher = Arc::clone(&self.switcher);
                let sampler = Arc::clone(&self.sampler);
                std::thread::spawn(move || {
                    let ev = switcher.apply_profile(&name, true);
                    if ev.ok {
                        sampler.set_active_profile(Some(name));
                    }
                });
            }
            TrayAction::ApplyActiveKeymap => {
                let Some(name) = self.switcher.status().active_profile else {
                    return;
                };
                let Ok(safe) = safe_profile_name(&name) else {
                    return;
                };
                let path = self.profile_dir.join(format!("{safe}.json"));
                let Ok(prof) = Profile::load(&path) else {
                    return;
                };
                let events = self.events.clone();
                let sampler_ref = Arc::clone(&self.sampler);
                self.sampler.submit_async(
                    move |kb| prof.apply_keymap(kb),
                    move |res| {
                        if matches!(res, Ok(n) if n > 0) {
                            sampler_ref.refresh_keymap();
                        }
                        let _ = events.send(match res {
                            Ok(n) if n > 0 => AsyncEvent::Toast(
                                format!("key bindings applied from '{safe}'"),
                                false,
                            ),
                            Ok(_) => AsyncEvent::Toast(
                                format!("'{safe}' key bindings already active"),
                                false,
                            ),
                            Err(e) => AsyncEvent::Toast(e, true),
                        });
                    },
                );
            }
            TrayAction::ReloadConfig => {
                self.switcher.reload_config();
                self.controller.invalidate_cache();
            }
            TrayAction::Quit => {
                // Tear down the tray icon and request clean eframe shutdown so
                // main() joins both the sampler and switcher threads cleanly.
                kill_timer();
                let _ = self.controller.tray.set_visible(false);
                self.quit_requested.store(true, Ordering::Relaxed);
                self.switcher.stop();
                self.sampler.stop();
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                self.ctx.request_repaint();
                post_close_window(self.hwnd);
            }
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn on_timer(
    _hwnd: windows_sys::Win32::Foundation::HWND,
    _msg: u32,
    _id: usize,
    _time: u32,
) {
    let _ = std::panic::catch_unwind(|| {
        SERVICE.with(|s| {
            // A native file dialog pumps messages too, so this can be re-entered.
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(service) = slot.as_mut() {
                    service.tick();
                }
            }
        });
    });
}

fn kill_timer() {
    #[cfg(windows)]
    {
        let id = TIMER_ID.swap(0, Ordering::Relaxed);
        if id != 0 {
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::KillTimer(std::ptr::null_mut(), id);
            }
        }
    }
}

/// Start servicing the tray. False if the timer could not be created, in which
/// case closing the window must quit rather than hide.
pub fn start_service(service: TrayService) -> bool {
    SERVICE.with(|s| *s.borrow_mut() = Some(service));
    #[cfg(windows)]
    unsafe {
        let id = windows_sys::Win32::UI::WindowsAndMessaging::SetTimer(
            std::ptr::null_mut(),
            0,
            250,
            Some(on_timer),
        );
        TIMER_ID.store(id, Ordering::Relaxed);
        id != 0
    }
    #[cfg(not(windows))]
    false
}

/// Removes the tray icon, for when the app is closing for good.
pub fn hide_icon() {
    kill_timer();
    SERVICE.with(|s| {
        if let Ok(slot) = s.try_borrow() {
            if let Some(service) = slot.as_ref() {
                let _ = service.controller.tray.set_visible(false);
            }
        }
    });
}

pub fn window_handle(cc: &eframe::CreationContext<'_>) -> isize {
    match cc.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

pub fn show_window(hwnd: isize) {
    #[cfg(windows)]
    if hwnd != 0 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsIconic, SetForegroundWindow, ShowWindowAsync, SW_RESTORE, SW_SHOW,
        };
        unsafe {
            let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
            ShowWindowAsync(
                hwnd,
                if IsIconic(hwnd) != 0 {
                    SW_RESTORE
                } else {
                    SW_SHOW
                },
            );
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn post_close_window(hwnd: isize) {
    #[cfg(windows)]
    if hwnd != 0 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        unsafe {
            let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
    let _ = hwnd;
}
