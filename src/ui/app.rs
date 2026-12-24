use egui::{Color32, RichText, Stroke};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use crate::backup::{apply_restore, emergency_backup, plan_restore, save_backup_to_dir};
use crate::devices;
use crate::features::{AdvancedKey, Dks, LightInfo, TapDance};
use crate::paths::{
    backups_dir, led_gain_path, profile_dir, reports_dir, settings_path, switcher_config_path,
    unlocked_boards_path,
};
use crate::profile::{
    available_profiles, default_profile, fit_key_colors, safe_profile_name, unique_profile_name,
    PerformanceSettings, Profile,
};
use crate::protocol::{
    effect_meta, get_led_gain, save_led_gain, set_led_gain, Cmd, BRIGHTNESS_MAX,
    DEFAULT_EFFECT_SPEED, DEFAULT_LED_CHANNEL_GAIN,
};
use crate::sampler::{
    build_and_save_diagnostic_report, clear_onboard, device_identity, keymap_overview,
    read_full_config, read_onboard, write_onboard, DeviceIdentity, FullConfig, KeymapOverview,
    OnboardState, Sampler, Snapshot,
};
use crate::settings::{set_start_at_login, AppSettings};
use crate::switcher::{
    list_windowed_processes, reconcile_rules, switcher_references, sync_rule_for, Switcher,
    SwitcherConfig,
};
use crate::tray::{self, TrayAction, TrayController, TrayService, WindowRequest};
use crate::ui::home::{draw_home, HomeAction};
use crate::ui::keyboard::{build_layout, populated_indices};
use crate::ui::modals::{draw_modal, ModalAction};
use crate::ui::picker::PickCategory;
use crate::ui::shell::page_title;
use crate::ui::state::{
    AdvEdit, AdvSlotPick, AdvSubtab, AppTriggerDraft, AsyncEvent, ConfirmPurpose, DeleteAdvKind,
    HudView, LightingDraft, MacroDraft, ModalState, PerfDraft, PerfSubtab, ProfileSummary, Screen,
    SharedViewRefs, Tab, TextPromptPurpose, TravelGaugeState, TypedConfirmPurpose,
};
use crate::ui::tabs::{
    advanced_key, app_trigger, keymap, lighting, macros, other_settings, performance, TabAction,
};
use crate::ui::theme::{
    apply_theme, heading, panel_frame, primary_btn, section_heading, ToastQueue, INK_2, WARN,
};

const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

pub struct OpenMadApp {
    pub profile_dir: PathBuf,
    pub sampler: Arc<Sampler>,
    pub switcher: Arc<Switcher>,
    pub has_tray: bool,
    pub window_rx: mpsc::Receiver<WindowRequest>,
    pub async_tx: mpsc::Sender<AsyncEvent>,
    pub async_rx: mpsc::Receiver<AsyncEvent>,
    #[allow(dead_code)]
    pub no_tray: bool,
    pub allow_exit: bool,
    pub quit_requested: Arc<AtomicBool>,

    pub screen: Screen,
    pub hud_view: HudView,
    pub tab: Tab,
    pub tab_before_macros: Tab,
    pub perf_subtab: PerfSubtab,
    pub adv_subtab: AdvSubtab,
    pub pick_cat: PickCategory,
    pub hide_lighting: bool,
    pub close_to_tray: bool,

    pub icon_tex: Option<egui::TextureHandle>,

    pub identity: DeviceIdentity,
    pub last_identity_check: Instant,
    pub config: Option<FullConfig>,
    pub snapshot: Arc<Snapshot>,
    pub onboard: OnboardState,
    pub km_overview: Option<KeymapOverview>,
    pub layout_guessed: bool,
    pub window_visible: bool,
    pub cal_before_gain: [f32; 3],

    pub profiles: Vec<ProfileSummary>,
    pub default_profile: String,
    pub editing_name: Option<String>,
    pub edit_doc: Option<Profile>,

    pub sel: BTreeSet<usize>,
    pub layer: usize,
    pub gauge: TravelGaugeState,
    pub gauge_key: Option<usize>,

    pub light_draft: LightingDraft,
    pub perf_draft: PerfDraft,
    pub app_trigger_draft: AppTriggerDraft,
    pub macro_draft: MacroDraft,
    pub adv_edit: Option<AdvEdit>,
    pub adv_slot: Option<AdvSlotPick>,

    pub diag_write_probe: bool,
    pub diag_busy: bool,

    pub modal: ModalState,
    pub toasts: ToastQueue,
}

impl OpenMadApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        sampler: Arc<Sampler>,
        switcher: Arc<Switcher>,
        tray: Option<TrayController>,
        tray_rx: mpsc::Receiver<TrayAction>,
        no_tray: bool,
        start_minimized: bool,
    ) -> Self {
        apply_theme(&cc.egui_ctx);

        let ctx_for_sampler = cc.egui_ctx.clone();
        sampler.set_repaint_callback(move || ctx_for_sampler.request_repaint());
        sampler.set_window(tray::window_handle(cc));

        let icon_tex = load_texture(&cc.egui_ctx, "openmad_icon", EMBEDDED_ICON_PNG);

        let (async_tx, async_rx) = mpsc::channel();
        let pdir = profile_dir();
        let identity = device_identity();
        let screen = if identity.present && !start_minimized {
            Screen::Hud
        } else {
            Screen::Home
        };

        let (window_tx, window_rx) = mpsc::channel();

        let mut app = Self {
            profile_dir: pdir,
            sampler,
            switcher,
            has_tray: false,
            window_rx,
            async_tx,
            async_rx,
            no_tray,
            allow_exit: no_tray,
            quit_requested: Arc::new(AtomicBool::new(false)),
            screen,
            hud_view: HudView::Equipment,
            tab: Tab::ChangeKeySetting,
            tab_before_macros: Tab::ChangeKeySetting,
            perf_subtab: PerfSubtab::Travel,
            adv_subtab: AdvSubtab::Rs,
            pick_cat: PickCategory::KeyboardKey,
            hide_lighting: false,
            close_to_tray: false,
            icon_tex,
            identity,
            last_identity_check: Instant::now(),
            config: None,
            snapshot: Arc::new(Snapshot::default()),
            onboard: read_onboard(),
            km_overview: None,
            layout_guessed: false,
            window_visible: !start_minimized || no_tray || tray.is_none(),
            cal_before_gain: get_led_gain(),
            profiles: Vec::new(),
            default_profile: String::new(),
            editing_name: None,
            edit_doc: None,
            sel: BTreeSet::new(),
            layer: 0,
            gauge: TravelGaugeState::default(),
            gauge_key: None,
            light_draft: LightingDraft::default(),
            perf_draft: PerfDraft::default(),
            app_trigger_draft: AppTriggerDraft::default(),
            macro_draft: MacroDraft::default(),
            adv_edit: None,
            adv_slot: None,
            diag_write_probe: false,
            diag_busy: false,
            modal: ModalState::None,
            toasts: ToastQueue::default(),
        };

        if let Some(controller) = tray {
            app.has_tray = tray::start_service(TrayService {
                controller,
                actions: tray_rx,
                window: window_tx,
                events: app.async_tx.clone(),
                sampler: Arc::clone(&app.sampler),
                switcher: Arc::clone(&app.switcher),
                quit_requested: Arc::clone(&app.quit_requested),
                profile_dir: app.profile_dir.clone(),
                hwnd: tray::window_handle(cc),
                ctx: cc.egui_ctx.clone(),
            });
        }

        let saved = AppSettings::load(&settings_path());
        app.set_hide_lighting(saved.hide_lighting);
        app.close_to_tray = saved.close_to_tray;
        app.refresh_profiles();
        if let Some(first) = app.profiles.first().map(|p| p.name.clone()) {
            app.open_profile(&first, false);
        }
        app.reload_config();
        app.refresh_processes();

        if start_minimized && app.has_tray {
            app.window_visible = false;
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        } else if start_minimized && !app.has_tray {
            // Guard against a zombie hidden window if tray::start_service failed.
            app.window_visible = true;
            tray::show_window(tray::window_handle(cc));
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }

        app
    }

    /// Applies the preference, leaving any lighting view that is now hidden.
    fn set_hide_lighting(&mut self, hide: bool) {
        self.hide_lighting = hide;
        if !hide {
            return;
        }
        if self.pick_cat == PickCategory::LightEffect {
            self.pick_cat = PickCategory::KeyboardKey;
        }
        // The start-up tab is Remap, so only an open lighting page needs moving.
        if self.tab == Tab::LightingSetting {
            self.tab = Tab::Performance;
            self.sel.clear();
        }
        if self.tab_before_macros == Tab::LightingSetting {
            self.tab_before_macros = Tab::Performance;
        }
    }

    fn refresh_profiles(&mut self) {
        let names = available_profiles(&self.profile_dir);
        self.profiles = names
            .into_iter()
            .map(|name| {
                let has_keymap = Profile::load(&self.profile_dir.join(format!("{name}.json")))
                    .ok()
                    .and_then(|p| p.keymap_hex)
                    .is_some();
                ProfileSummary { name, has_keymap }
            })
            .collect();
        self.default_profile = SwitcherConfig::load(&switcher_config_path())
            .map(|c| c.default_profile)
            .unwrap_or_default();
        self.onboard = read_onboard();
    }

    pub(crate) fn refresh_processes(&mut self) {
        let tx = self.async_tx.clone();
        std::thread::spawn(move || {
            let procs = list_windowed_processes();
            let _ = tx.send(AsyncEvent::ProcessesLoaded(procs));
        });
    }

    fn reload_config(&mut self) {
        let tx = self.async_tx.clone();
        self.sampler.submit_async(
            |kb| {
                kb.set_allow_unverified(devices::is_unlocked(kb.spec.product_id));
                read_full_config(kb)
            },
            move |res| {
                let _ = tx.send(AsyncEvent::ConfigLoaded(res));
            },
        );
    }

    fn refresh_keymap_overview(&mut self) {
        let pdir = self.profile_dir.clone();
        let name = self.editing_name.clone().unwrap_or_default();
        let tx = self.async_tx.clone();
        self.sampler.submit_async(
            move |kb| keymap_overview(&pdir, kb, &name),
            move |res| {
                let _ = tx.send(AsyncEvent::KeymapOverview(res));
            },
        );
    }

    pub(crate) fn open_profile(&mut self, name: &str, apply_to_device: bool) {
        let path = self.profile_dir.join(format!("{name}.json"));
        let Ok(prof) = Profile::load(&path) else {
            self.toasts
                .push(format!("could not open profile '{name}'"), true);
            return;
        };
        self.editing_name = Some(name.to_string());
        self.edit_doc = Some(prof.clone());
        self.sel.clear();
        self.layer = 0;
        self.gauge_key = None;
        self.sampler.set_focus(None);
        self.adv_edit = None;
        self.adv_slot = None;

        let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
        self.light_draft.sync_from_profile(&prof);
        self.perf_draft.sync_from_profile(&prof, None, cols);
        self.app_trigger_draft.sync_from_profile(&prof);

        if apply_to_device {
            self.sampler.clear_preview();
            let p_clone = prof.clone();
            let name_s = name.to_string();
            let sampler_ref = Arc::clone(&self.sampler);
            let switcher_ref = Arc::clone(&self.switcher);
            let tx = self.async_tx.clone();
            self.sampler.submit_async(
                move |kb| {
                    let plan = p_clone.plan(kb, false)?;
                    let n = plan.execute(kb, false)?;
                    sampler_ref.set_active_profile(Some(name_s.clone()));
                    switcher_ref.set_active_profile_hint(Some(name_s));
                    Ok(n)
                },
                move |res| {
                    if let Err(e) = res {
                        let _ = tx.send(AsyncEvent::Toast(e, true));
                    } else {
                        let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                    }
                },
            );
        } else {
            self.refresh_keymap_overview();
        }
    }

    fn save_and_apply_profile<F>(&mut self, mutator: F, apply: bool, toast_msg: Option<&str>)
    where
        F: FnOnce(&mut Profile, usize),
    {
        let Some(ref name) = self.editing_name.clone() else {
            return;
        };
        let path = self.profile_dir.join(format!("{name}.json"));
        let Ok(mut prof) = Profile::load(&path) else {
            self.toasts.push("Could not load profile from disk", true);
            return;
        };
        let total_keys = self.config.as_ref().map(|c| c.total_keys).unwrap_or(75);
        mutator(&mut prof, total_keys);

        if let Err(e) = prof.save(&path) {
            self.toasts
                .push(format!("Failed to save profile: {e}"), true);
            return;
        }
        sync_rule_for(&self.profile_dir, &switcher_config_path(), name, &prof);
        self.switcher.reload_rules_preserve_enabled();
        self.edit_doc = Some(prof.clone());

        if !apply {
            if let Some(msg) = toast_msg {
                self.toasts.push(msg, false);
            }
        }

        if apply {
            self.sampler.clear_preview();
            let done = toast_msg.map(str::to_owned);
            let saved_to = name.clone();
            let name_s = name.clone();
            let sampler_ref = Arc::clone(&self.sampler);
            let switcher_ref = Arc::clone(&self.switcher);
            let tx = self.async_tx.clone();
            self.sampler.submit_async(
                move |kb| {
                    let plan = prof.plan(kb, false)?;
                    let n = plan.execute(kb, false)?;
                    sampler_ref.set_active_profile(Some(name_s.clone()));
                    switcher_ref.set_active_profile_hint(Some(name_s));
                    Ok(n)
                },
                move |res| {
                    if let Err(e) = res {
                        let msg = format!(
                            "Saved to profile {saved_to}, but not sent to the keyboard. {e}"
                        );
                        let _ = tx.send(AsyncEvent::Toast(msg, true));
                    } else {
                        if let Some(msg) = done {
                            let _ = tx.send(AsyncEvent::Toast(msg, false));
                        }
                        let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                    }
                },
            );
        } else {
            self.refresh_profiles();
        }
    }

    /// The tray does its own work (see `tray::TrayService`); it only asks the
    /// window for the things that need one.
    fn handle_window_requests(&mut self, ctx: &egui::Context) {
        while let Ok(req) = self.window_rx.try_recv() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            match req {
                WindowRequest::Show => {
                    self.window_visible = true;
                    self.refresh_profiles();
                }
            }
        }
    }

    fn handle_async_events(&mut self, _ctx: &egui::Context) {
        while let Ok(ev) = self.async_rx.try_recv() {
            match ev {
                AsyncEvent::ConfigLoaded(Ok(cfg)) => {
                    let (_, guessed) = build_layout(cfg.rows, cfg.cols, &cfg.populated);
                    self.layout_guessed = guessed;
                    let cols = cfg.cols;
                    if !self.perf_draft.dirty && !self.perf_draft.switches_dirty {
                        if let Some(ref prof) = self.edit_doc {
                            self.perf_draft.sync_from_profile(
                                prof,
                                self.sel.iter().next().copied(),
                                cols,
                            );
                        }
                    }
                    if !self.macro_draft.dirty && !cfg.macros.is_empty() {
                        self.macro_draft.steps = cfg
                            .macros
                            .get(self.macro_draft.selected_slot)
                            .cloned()
                            .unwrap_or_default();
                    }
                    self.config = Some(cfg);
                    self.refresh_keymap_overview();
                }
                AsyncEvent::ConfigLoaded(Err(e)) => {
                    if self.screen == Screen::Hud {
                        self.toasts
                            .push(format!("Could not read the keyboard: {e}"), true);
                    }
                }
                AsyncEvent::KeymapOverview(Ok(ov)) => {
                    self.km_overview = Some(ov);
                }
                AsyncEvent::KeymapOverview(Err(_)) => {}
                AsyncEvent::DiagReportReady(res) => {
                    self.diag_busy = false;
                    match res {
                        Ok(rep) => self.modal = ModalState::DiagReport(rep),
                        Err(e) => self.toasts.push(format!("Report failed: {e}"), true),
                    }
                }
                AsyncEvent::BackupFinished(res) => match res {
                    Ok(path) => {
                        self.toasts
                            .push(format!("Backup saved to {}", path.display()), false);
                    }
                    Err(e) => self.toasts.push(format!("Backup failed: {e}"), true),
                },
                AsyncEvent::RestorePlanned(res) => match res {
                    Ok((path, json, lines, pending)) => {
                        self.modal = ModalState::RestorePreview {
                            path,
                            backup_json: json,
                            summary_lines: lines,
                            pending_count: pending,
                        };
                    }
                    Err(e) => self.toasts.push(format!("Restore plan failed: {e}"), true),
                },
                AsyncEvent::RestoreApplied(res) => match res {
                    Ok(msg) => {
                        self.toasts.push(msg, false);
                        self.modal = ModalState::None;
                        self.onboard = read_onboard();
                        self.sampler.refresh_keymap();
                        self.reload_config();
                    }
                    Err(e) => self.toasts.push(format!("Restore failed: {e}"), true),
                },
                AsyncEvent::ProcessesLoaded(procs) => {
                    self.app_trigger_draft.running_procs = procs;
                }
                AsyncEvent::ExePicked(fname) => {
                    let idx = self
                        .app_trigger_draft
                        .focused_row
                        .min(self.app_trigger_draft.rows.len().saturating_sub(1));
                    if let Some(row) = self.app_trigger_draft.rows.get_mut(idx) {
                        row.exe = fname;
                    }
                }
                AsyncEvent::ImportPicked(src) => {
                    self.import_profiles_from_path(&src);
                }
                AsyncEvent::RestorePicked(path) => {
                    self.plan_restore_from_path(path);
                }
                AsyncEvent::Toast(msg, bad) => {
                    self.toasts.push(msg, bad);
                }
                AsyncEvent::MacroSlotSaved(saved_idx) => {
                    if self.macro_draft.selected_slot == saved_idx {
                        self.macro_draft.dirty = false;
                    }
                }
                AsyncEvent::RefreshProfilesAndConfig => {
                    self.refresh_profiles();
                    if let Some(ref name) = self.editing_name {
                        let path = self.profile_dir.join(format!("{name}.json"));
                        if let Ok(prof) = Profile::load(&path) {
                            self.edit_doc = Some(prof);
                        }
                    }
                    self.reload_config();
                }
            }
        }
    }

    fn process_tab_actions(&mut self, actions: Vec<TabAction>) {
        for act in actions {
            match act {
                TabAction::Toast(msg, bad) => self.toasts.push(msg, bad),
                TabAction::FocusKey(pos) => {
                    self.sampler.set_focus(pos);
                }
                TabAction::SetKeycode {
                    layer,
                    row,
                    col,
                    keycode,
                } => {
                    let pdir = self.profile_dir.clone();
                    let prof_name = self.editing_name.clone();
                    let sampler_ref = Arc::clone(&self.sampler);
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| {
                            let before_hex = kb.read_keymap().ok().map(hex::encode);
                            kb.write_keycode(layer as u8, row as u8, col as u8, keycode)?;
                            sampler_ref.refresh_keymap();
                            // Keep a profile's saved keymap in sync only if it already owned
                            // a keymap that matched the board before this edit.
                            if let (Some(ref name), Some(ref before)) = (prof_name, before_hex) {
                                let p = pdir.join(format!("{name}.json"));
                                if let Ok(mut prof) = Profile::load(&p) {
                                    if prof.keymap_hex.as_deref() == Some(before.as_str()) {
                                        if let Ok(km) = kb.read_keymap() {
                                            prof.keymap_hex = Some(hex::encode(km));
                                            let _ = prof.save(&p);
                                        }
                                    }
                                }
                            }
                            Ok(())
                        },
                        move |res| match res {
                            Ok(()) => {
                                let _ = tx.send(AsyncEvent::Toast("Key reassigned".into(), false));
                                let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
                TabAction::ApplyProfileKeymap(name) => {
                    let p = self.profile_dir.join(format!("{name}.json"));
                    if let Ok(prof) = Profile::load(&p) {
                        let sampler_ref = Arc::clone(&self.sampler);
                        let tx = self.async_tx.clone();
                        self.sampler.submit_async(
                            move |kb| {
                                let pkts = prof.apply_keymap(kb)?;
                                if pkts > 0 {
                                    sampler_ref.refresh_keymap();
                                }
                                Ok(pkts)
                            },
                            move |res| match res {
                                Ok(pkts) => {
                                    let msg = if pkts > 0 {
                                        "Key bindings applied"
                                    } else {
                                        "Key bindings already match"
                                    };
                                    let _ = tx.send(AsyncEvent::Toast(msg.into(), false));
                                    let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                                }
                                Err(e) => {
                                    let _ = tx.send(AsyncEvent::Toast(e, true));
                                }
                            },
                        );
                    }
                }
                TabAction::CaptureProfileKeymap(name) => {
                    let p = self.profile_dir.join(format!("{name}.json"));
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| {
                            let mut prof = Profile::load(&p)?;
                            prof.keymap_hex = Some(hex::encode(kb.read_keymap()?));
                            prof.save(&p)?;
                            Ok(())
                        },
                        move |res| match res {
                            Ok(()) => {
                                let _ = tx.send(AsyncEvent::Toast(
                                    format!("Saved onboard keymap to {name}"),
                                    false,
                                ));
                                let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
                TabAction::RepairLegacyRgb => {
                    let pdir = self.profile_dir.clone();
                    let sampler_ref = Arc::clone(&self.sampler);
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| {
                            let have = kb.read_keymap()?;
                            let (fixed, offsets) = crate::keycodes::fix_legacy_rgb(&have);
                            let rows = kb.matrix_rows();
                            let cols = kb.matrix_cols();
                            let keys_per_layer = rows * cols;
                            for &off in &offsets {
                                let slot = off / 2;
                                let layer = slot / keys_per_layer;
                                let rem = slot % keys_per_layer;
                                let row = rem / cols;
                                let col = rem % cols;
                                let kc = u16::from_be_bytes([fixed[off], fixed[off + 1]]);
                                kb.write_keycode(layer as u8, row as u8, col as u8, kc)?;
                            }
                            if !offsets.is_empty() {
                                sampler_ref.refresh_keymap();
                            }

                            let mut repaired_profiles = Vec::new();
                            for pname in available_profiles(&pdir) {
                                let path = pdir.join(format!("{pname}.json"));
                                let Ok(mut prof) = Profile::load(&path) else {
                                    continue;
                                };
                                let Some(ref stored) = prof.keymap_hex else {
                                    continue;
                                };
                                let Ok(bytes) = hex::decode(stored) else {
                                    continue;
                                };
                                let (new_km, changed) = crate::keycodes::fix_legacy_rgb(&bytes);
                                if !changed.is_empty() {
                                    prof.keymap_hex = Some(hex::encode(&new_km));
                                    if prof.save(&path).is_ok() {
                                        repaired_profiles.push(pname);
                                    }
                                }
                            }
                            Ok((offsets.len(), repaired_profiles))
                        },
                        move |res| match res {
                            Ok((keys_fixed, profs)) => {
                                let msg = if profs.is_empty() {
                                    format!(
                                        "Repaired {keys_fixed} RGB key{} on the board",
                                        if keys_fixed == 1 { "" } else { "s" }
                                    )
                                } else {
                                    format!(
                                        "Repaired {keys_fixed} RGB key{} on the board and {} profile{}",
                                        if keys_fixed == 1 { "" } else { "s" },
                                        profs.len(),
                                        if profs.len() == 1 { "" } else { "s" }
                                    )
                                };
                                let _ = tx.send(AsyncEvent::Toast(msg, false));
                                let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
                TabAction::PatchLight(li) => {
                    let msg = format!("Effect {} applied", li.effect);
                    self.save_and_apply_profile(
                        move |prof, _| {
                            prof.light = Some(li);
                        },
                        true,
                        Some(&msg),
                    );
                }
                TabAction::ApplyKeyColors { keys, rgb, light } => {
                    let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
                    let rows = self.config.as_ref().map(|c| c.rows).unwrap_or(5);
                    let count = keys.len();
                    let msg = format!("Colored {count} key(s)");
                    self.save_and_apply_profile(
                        move |prof, _| {
                            let mut fitted = fit_key_colors(
                                prof.key_colors.as_deref().unwrap_or(&[]),
                                rows,
                                cols,
                            );
                            for idx in keys {
                                if idx < fitted.len() {
                                    fitted[idx] = rgb;
                                }
                            }
                            prof.key_colors = Some(fitted);
                            prof.light = Some(light);
                        },
                        true,
                        Some(&msg),
                    );
                }
                TabAction::SaveLightingFlash => {
                    // Flush any dirty color draft edits before saving lighting to flash.
                    let use_col = effect_meta(self.light_draft.effect)
                        .map(|m| m.uses_color)
                        .unwrap_or(true);
                    if self.light_draft.dirty && use_col && self.editing_name.is_some() {
                        self.light_draft.dirty = false;
                        let li = LightInfo {
                            effect: self.light_draft.effect,
                            speed: if self.light_draft.speed >= 1 {
                                self.light_draft.speed
                            } else {
                                DEFAULT_EFFECT_SPEED
                            },
                            r: self.light_draft.r,
                            g: self.light_draft.g,
                            b: self.light_draft.b,
                            brightness: self.light_draft.brightness.min(BRIGHTNESS_MAX),
                        };
                        if self.light_draft.effect == 1 {
                            let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
                            let rows = self.config.as_ref().map(|c| c.rows).unwrap_or(5);
                            let pop = self
                                .config
                                .as_ref()
                                .map(|c| c.populated.as_slice())
                                .unwrap_or(&[]);
                            let keys: Vec<usize> = if self.sel.is_empty() {
                                let (layout, _) = build_layout(rows, cols, pop);
                                populated_indices(&layout, cols, pop).into_iter().collect()
                            } else {
                                self.sel.iter().copied().collect()
                            };
                            let rgb = [self.light_draft.r, self.light_draft.g, self.light_draft.b];
                            self.save_and_apply_profile(
                                move |prof, _| {
                                    let mut fitted = fit_key_colors(
                                        prof.key_colors.as_deref().unwrap_or(&[]),
                                        rows,
                                        cols,
                                    );
                                    for idx in keys {
                                        if idx < fitted.len() {
                                            fitted[idx] = rgb;
                                        }
                                    }
                                    prof.key_colors = Some(fitted);
                                    prof.light = Some(li);
                                },
                                true,
                                None,
                            );
                        } else {
                            self.save_and_apply_profile(
                                move |prof, _| {
                                    prof.light = Some(li);
                                },
                                true,
                                None,
                            );
                        }
                    }
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        |kb| kb.save_lighting(),
                        move |res| match res {
                            Ok(()) => {
                                let _ = tx.send(AsyncEvent::Toast(
                                    "Lighting saved to keyboard flash".into(),
                                    false,
                                ));
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
                TabAction::OpenColorCalibration => {
                    let before = self
                        .edit_doc
                        .as_ref()
                        .and_then(|p| p.light.clone())
                        .unwrap_or_default();
                    let cur_gain = get_led_gain();
                    self.cal_before_gain = cur_gain;
                    self.modal = ModalState::ColorCalibration {
                        before_light: before,
                        test_color: [255, 0, 0],
                        gain: cur_gain,
                        note: String::new(),
                    };
                }
                TabAction::ApplyActuationAndRt {
                    keys,
                    act_mm,
                    rt_enabled,
                    rt_press_mm,
                    rt_release_mm,
                } => {
                    let msg = format!("Applied to {} key(s)", keys.len());
                    self.save_and_apply_profile(
                        move |prof, _| {
                            for (r, c) in keys {
                                let k = crate::profile::key_str(r, c);
                                prof.actuation.overrides_mm.insert(k.clone(), act_mm);
                                prof.rapid_trigger.overrides.insert(
                                    k,
                                    crate::profile::RapidTriggerSpec {
                                        enabled: rt_enabled,
                                        press_mm: rt_press_mm,
                                        release_mm: rt_release_mm,
                                    },
                                );
                            }
                        },
                        true,
                        Some(&msg),
                    );
                }
                TabAction::OpenDeadZoneModal => {
                    let perf = self
                        .edit_doc
                        .as_ref()
                        .and_then(|p| p.performance.as_ref())
                        .cloned()
                        .unwrap_or_default();
                    let board_db = self.config.as_ref().and_then(|c| c.dead_band.as_ref());
                    self.modal = ModalState::DeadZone {
                        top_mm: perf
                            .dead_band_top
                            .or_else(|| board_db.map(|b| b.top_mm))
                            .unwrap_or(0.0),
                        bottom_mm: perf
                            .dead_band_bottom
                            .or_else(|| board_db.map(|b| b.bottom_mm))
                            .unwrap_or(0.0),
                    };
                }
                TabAction::RequestCalibrationStart => {
                    self.modal = ModalState::TypedConfirm {
                        title: "Start calibration".into(),
                        body: "Calibration can degrade the board if interrupted.".into(),
                        expected: "CALIBRATE".into(),
                        input: String::new(),
                        ok_label: "Start calibration".into(),
                        purpose: TypedConfirmPurpose::CalibrateStart,
                    };
                }
                TabAction::CalibrationFinish => {
                    let samp = Arc::clone(&self.sampler);
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| {
                            kb.with_dangerous_override(|kb| {
                                kb.vendor_set(crate::protocol::Vendor::CalibrationFinish, &[])
                            })?;
                            kb.invalidate_populated_cache();
                            samp.refresh_calibration();
                            Ok(())
                        },
                        move |res| match res {
                            Ok(()) => {
                                let _ = tx
                                    .send(AsyncEvent::Toast("calibration finished".into(), false));
                                let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
                TabAction::PatchPerformance(perf) => {
                    self.save_and_apply_profile(
                        move |prof, _| {
                            prof.performance = Some(perf);
                        },
                        true,
                        Some("performance applied"),
                    );
                }
                TabAction::SaveAdvancedKey(ak) => {
                    self.save_and_apply_profile(
                        move |prof, _| {
                            let list = prof.advanced_keys.get_or_insert_with(Vec::new);
                            if let Some(existing) = list.iter_mut().find(|x| x.index == ak.index) {
                                *existing = ak;
                            } else {
                                list.push(ak);
                                list.sort_by_key(|x| x.index);
                            }
                        },
                        true,
                        Some("advanced key saved"),
                    );
                }
                TabAction::DeleteAdvancedKey(idx) => {
                    self.modal = ModalState::AskConfirm {
                        title: "Delete advanced key binding?".into(),
                        body: format!("Remove RS/SOCD binding #{idx} from this profile?"),
                        ok_label: "Delete".into(),
                        danger: true,
                        purpose: ConfirmPurpose::DeleteAdvBinding(DeleteAdvKind::AdvancedKey(idx)),
                    };
                }
                TabAction::SaveTapDance(td) => {
                    self.save_and_apply_profile(
                        move |prof, _| {
                            let list = prof.tap_dance.get_or_insert_with(Vec::new);
                            if let Some(existing) = list.iter_mut().find(|x| x.index == td.index) {
                                *existing = td;
                            } else {
                                list.push(td);
                                list.sort_by_key(|x| x.index);
                            }
                        },
                        true,
                        Some("Mod-Tap saved"),
                    );
                }
                TabAction::DeleteTapDance(idx) => {
                    self.modal = ModalState::AskConfirm {
                        title: "Delete Mod-Tap binding?".into(),
                        body: format!("Remove Mod-Tap binding #{idx} from this profile?"),
                        ok_label: "Delete".into(),
                        danger: true,
                        purpose: ConfirmPurpose::DeleteAdvBinding(DeleteAdvKind::TapDance(idx)),
                    };
                }
                TabAction::SaveDks(dks) => {
                    self.save_and_apply_profile(
                        move |prof, _| {
                            let list = prof.dks.get_or_insert_with(Vec::new);
                            if let Some(existing) = list.iter_mut().find(|x| x.index == dks.index) {
                                *existing = dks;
                            } else {
                                list.push(dks);
                                list.sort_by_key(|x| x.index);
                            }
                        },
                        true,
                        Some("DKS saved"),
                    );
                }
                TabAction::DeleteDks(idx) => {
                    self.modal = ModalState::AskConfirm {
                        title: "Delete DKS binding?".into(),
                        body: format!("Remove DKS binding #{idx} from this profile?"),
                        ok_label: "Delete".into(),
                        danger: true,
                        purpose: ConfirmPurpose::DeleteAdvBinding(DeleteAdvKind::Dks(idx)),
                    };
                }
                TabAction::SetDefaultProfile { name, make_default } => {
                    let cfg_path = switcher_config_path();
                    let mut cfg = SwitcherConfig::load(&cfg_path).unwrap_or_default();
                    if make_default {
                        cfg.default_profile = name.clone();
                        let p = self.profile_dir.join(format!("{name}.json"));
                        if let Ok(mut prof) = Profile::load(&p) {
                            prof.set_triggers(Vec::new());
                            let _ = prof.save(&p);
                            self.edit_doc = Some(prof.clone());
                            self.app_trigger_draft.sync_from_profile(&prof);
                        }
                        cfg.rules.retain(|r| r.profile != name);
                    } else if cfg.default_profile == name {
                        cfg.default_profile.clear();
                    }
                    let _ = cfg.save(&cfg_path);
                    self.switcher.reload_rules_preserve_enabled();
                    self.refresh_profiles();
                    self.toasts.push(
                        if make_default {
                            format!("{name} is now the default profile")
                        } else {
                            format!("{name} is no longer the default")
                        },
                        false,
                    );
                }
                TabAction::SaveTriggers(rules) => {
                    self.save_and_apply_profile(
                        move |prof, _| {
                            prof.set_triggers(rules);
                        },
                        false,
                        None,
                    );
                }
                TabAction::RefreshProcesses => {
                    self.refresh_processes();
                }
                TabAction::BrowseExe => {
                    let tx = self.async_tx.clone();
                    std::thread::spawn(move || {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Pick the game or app executable")
                            .add_filter("Executables", &["exe"])
                            .add_filter("All files", &["*"])
                            .pick_file()
                        {
                            if let Some(fname) = path.file_name().and_then(|s| s.to_str()) {
                                let _ = tx.send(AsyncEvent::ExePicked(fname.to_string()));
                            }
                        }
                    });
                }
                TabAction::GenerateDiagReport { write_probe } => {
                    self.diag_busy = true;
                    let rdir = reports_dir();
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| build_and_save_diagnostic_report(kb, &rdir, write_probe),
                        move |res| {
                            let _ = tx.send(AsyncEvent::DiagReportReady(res));
                        },
                    );
                }
                TabAction::ToggleBoardUnlock(enable) => {
                    if !enable {
                        if let Some(ref cfg) = self.config {
                            let pid = cfg.product_id;
                            devices::unlock(pid, false);
                            let _ = devices::save_unlocked(&unlocked_boards_path());
                            self.toasts.push("This board is read-only again", false);
                            self.reload_config();
                        }
                    } else {
                        self.modal = ModalState::TypedConfirm {
                            title: "Enable writing on an unconfirmed board?".into(),
                            body: "This driver's packet offsets were confirmed on a different model. Reading is always safe. Writing may put values in the wrong place, which a factory reset can undo. Send a board report first if you have not already.".into(),
                            expected: "I UNDERSTAND".into(),
                            input: String::new(),
                            ok_label: "Enable writing".into(),
                            purpose: TypedConfirmPurpose::UnlockBoard,
                        };
                    }
                }
                TabAction::ExportProfile(name) => {
                    self.export_single_profile(&name);
                }
                TabAction::TakeBackup => {
                    let bdir = backups_dir();
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| save_backup_to_dir(kb, &bdir),
                        move |res| {
                            let _ = tx.send(AsyncEvent::BackupFinished(res));
                        },
                    );
                }
                TabAction::RestoreFromBackupFile => {
                    let tx = self.async_tx.clone();
                    std::thread::spawn(move || {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Pick a backup JSON file to inspect / restore")
                            .add_filter("Backup JSON", &["json"])
                            .pick_file()
                        {
                            let _ = tx.send(AsyncEvent::RestorePicked(path));
                        }
                    });
                }
                TabAction::RequestFactoryReset => {
                    self.modal = ModalState::TypedConfirm {
                        title: "Restore factory settings?".into(),
                        body: "This wipes the keyboard's onboard settings. A snapshot is saved to backups/ first.".into(),
                        expected: "ERASE".into(),
                        input: String::new(),
                        ok_label: "Erase & reset".into(),
                        purpose: TypedConfirmPurpose::FactoryReset,
                    };
                }
                TabAction::SaveMacroSlot { index, steps } => {
                    let tx = self.async_tx.clone();
                    self.sampler.submit_async(
                        move |kb| kb.write_macro_slot(index, steps),
                        move |res| match res {
                            Ok(()) => {
                                let _ = tx.send(AsyncEvent::MacroSlotSaved(index));
                                let _ = tx.send(AsyncEvent::Toast(
                                    format!("M{} written to the keyboard", index + 1),
                                    false,
                                ));
                                let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                            }
                            Err(e) => {
                                let _ = tx.send(AsyncEvent::Toast(e, true));
                            }
                        },
                    );
                }
            }
        }
    }

    fn process_modal_action(&mut self, act: ModalAction) {
        match act {
            ModalAction::None => {}
            ModalAction::Close => self.modal = ModalState::None,
            ModalAction::SaveSettings {
                start_at_login,
                hide_lighting,
                close_to_tray,
            } => {
                self.set_hide_lighting(hide_lighting);
                self.close_to_tray = close_to_tray;
                let actual_login = set_start_at_login(start_at_login);
                let st = AppSettings {
                    start_at_login: actual_login,
                    hide_lighting,
                    close_to_tray,
                };
                let _ = st.save(&settings_path());
                if let ModalState::Settings {
                    start_at_login: ref mut s,
                    ..
                } = self.modal
                {
                    *s = actual_login;
                }
                self.toasts.push("settings saved", false);
            }
            ModalAction::ExportAllProfiles => {
                self.export_all_profiles();
            }
            ModalAction::ImportProfiles => {
                self.import_profiles();
            }
            ModalAction::CalPush { gain, preview } => {
                set_led_gain(gain);
                self.sampler.submit_latest_preview(move |kb| {
                    kb.write_light_info(&LightInfo {
                        effect: 1,
                        speed: 0,
                        r: preview[0],
                        g: preview[1],
                        b: preview[2],
                        brightness: BRIGHTNESS_MAX,
                    })?;
                    let total = kb.total_keys();
                    kb.write_all_key_colors(&vec![preview; total])?;
                    Ok(())
                });
            }
            ModalAction::CalSave(gain) => {
                set_led_gain(gain);
                self.cal_before_gain = gain;
                match save_led_gain(&led_gain_path(), gain) {
                    Ok(()) => self.toasts.push("calibration saved", false),
                    Err(e) => self
                        .toasts
                        .push(format!("failed to save calibration: {e}"), true),
                }
            }
            ModalAction::CalReset => {
                set_led_gain(DEFAULT_LED_CHANNEL_GAIN);
                let preview = match &self.modal {
                    ModalState::ColorCalibration { test_color, .. } => *test_color,
                    _ => [255, 255, 255],
                };
                self.sampler.submit_latest_preview(move |kb| {
                    kb.write_light_info(&LightInfo {
                        effect: 1,
                        speed: 0,
                        r: preview[0],
                        g: preview[1],
                        b: preview[2],
                        brightness: BRIGHTNESS_MAX,
                    })?;
                    let total = kb.total_keys();
                    kb.write_all_key_colors(&vec![preview; total])?;
                    Ok(())
                });
                self.toasts.push("calibration reset to default", false);
            }
            ModalAction::CalClose(before) => {
                self.modal = ModalState::None;
                // Discard any pending slider preview before restoring lighting so
                // a queued preview cannot overwrite the restored colors.
                self.sampler.clear_preview();
                // Restore the saved gain (discarding unsaved slider drags) and restore
                // the keyboard's live lighting without mutating the profile on disk.
                set_led_gain(self.cal_before_gain);
                let saved_colors = self.edit_doc.as_ref().and_then(|p| p.key_colors.clone());
                self.sampler.submit_async(
                    move |kb| {
                        kb.write_light_info(&before)?;
                        if let Some(cols) = saved_colors {
                            let fitted = fit_key_colors(&cols, kb.matrix_rows(), kb.matrix_cols());
                            kb.write_all_key_colors(&fitted)?;
                        }
                        Ok(())
                    },
                    |_| {},
                );
            }
            ModalAction::SaveDeadZone { top_mm, bottom_mm } => {
                self.modal = ModalState::None;
                self.save_and_apply_profile(
                    move |prof, _| {
                        let p = prof
                            .performance
                            .get_or_insert_with(PerformanceSettings::default);
                        p.dead_band_top = Some(top_mm);
                        p.dead_band_bottom = Some(bottom_mm);
                    },
                    true,
                    Some("Dead zone applied"),
                );
            }
            ModalAction::PromptSubmit { purpose, value } => {
                self.modal = ModalState::None;
                match purpose {
                    TextPromptPurpose::NewProfile => match safe_profile_name(&value) {
                        Ok(name) => {
                            let dest = self.profile_dir.join(format!("{name}.json"));
                            if dest.exists() {
                                self.toasts
                                    .push(format!("Profile '{name}' already exists"), true);
                            } else {
                                let prof = default_profile(&name);
                                match prof.save(&dest) {
                                    Ok(()) => {
                                        self.toasts.push(format!("Created {name}"), false);
                                        self.refresh_profiles();
                                        self.open_profile(&name, true);
                                    }
                                    Err(e) => self.toasts.push(format!("Create failed: {e}"), true),
                                }
                            }
                        }
                        Err(e) => self.toasts.push(e, true),
                    },
                    TextPromptPurpose::RenameProfile(old) => match safe_profile_name(&value) {
                        Ok(new_name) if new_name != old => {
                            let src = self.profile_dir.join(format!("{old}.json"));
                            let dst = self.profile_dir.join(format!("{new_name}.json"));
                            let case_only = new_name.eq_ignore_ascii_case(&old);
                            if !case_only && dst.exists() {
                                self.toasts
                                    .push(format!("Profile '{new_name}' already exists"), true);
                            } else {
                                match Profile::load(&src) {
                                    Ok(mut prof) => {
                                        prof.name = new_name.clone();
                                        let save_res = if case_only {
                                            // Two-step rename handles case-only renames on
                                            // case-insensitive filesystems (NTFS) safely.
                                            let tmp = self.profile_dir.join(format!(
                                                ".rename-{}-{}.tmp",
                                                std::process::id(),
                                                old
                                            ));
                                            prof.save(&tmp).and_then(|()| {
                                                std::fs::remove_file(&src)
                                                    .map_err(|e| e.to_string())?;
                                                std::fs::rename(&tmp, &dst)
                                                    .map_err(|e| e.to_string())
                                            })
                                        } else {
                                            prof.save(&dst).map(|()| {
                                                let _ = std::fs::remove_file(&src);
                                            })
                                        };
                                        match save_res {
                                            Ok(()) => {
                                                // Keep switcher.json, onboard.json, switcher,
                                                // and sampler active profile state in sync.
                                                let cfg_path = switcher_config_path();
                                                if let Ok(mut cfg) = SwitcherConfig::load(&cfg_path)
                                                {
                                                    let mut changed = false;
                                                    if cfg.default_profile == old {
                                                        cfg.default_profile = new_name.clone();
                                                        changed = true;
                                                    }
                                                    for r in &mut cfg.rules {
                                                        if r.profile == old {
                                                            r.profile = new_name.clone();
                                                            changed = true;
                                                        }
                                                    }
                                                    if changed {
                                                        let _ = cfg.save(&cfg_path);
                                                        self.switcher
                                                            .reload_rules_preserve_enabled();
                                                    }
                                                }
                                                if self.onboard.profile.as_deref() == Some(&old) {
                                                    self.onboard = write_onboard(&new_name);
                                                }
                                                if self.switcher.status().active_profile.as_deref()
                                                    == Some(&old)
                                                {
                                                    self.switcher.set_active_profile_hint(Some(
                                                        new_name.clone(),
                                                    ));
                                                }
                                                if self.snapshot.active_profile.as_deref()
                                                    == Some(&old)
                                                {
                                                    self.sampler
                                                        .set_active_profile(Some(new_name.clone()));
                                                }
                                                if self.editing_name.as_deref() == Some(&old) {
                                                    self.editing_name = Some(new_name.clone());
                                                    self.edit_doc = Some(prof);
                                                }
                                                self.refresh_profiles();
                                                self.toasts
                                                    .push(format!("Renamed to {new_name}"), false);
                                            }
                                            Err(e) => self
                                                .toasts
                                                .push(format!("Rename failed: {e}"), true),
                                        }
                                    }
                                    Err(e) => self.toasts.push(format!("Rename failed: {e}"), true),
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(e) => self.toasts.push(e, true),
                    },
                    TextPromptPurpose::DuplicateProfile(old) => match safe_profile_name(&value) {
                        Ok(new_name) => {
                            let src = self.profile_dir.join(format!("{old}.json"));
                            let dst = self.profile_dir.join(format!("{new_name}.json"));
                            if dst.exists() {
                                self.toasts
                                    .push(format!("profile '{new_name}' already exists"), true);
                            } else {
                                match Profile::load(&src) {
                                    Ok(mut prof) => {
                                        prof.name = new_name.clone();
                                        prof.set_triggers(Vec::new());
                                        match prof.save(&dst) {
                                            Ok(()) => {
                                                self.refresh_profiles();
                                                self.toasts
                                                    .push(format!("created {new_name}"), false);
                                            }
                                            Err(e) => self
                                                .toasts
                                                .push(format!("duplicate failed: {e}"), true),
                                        }
                                    }
                                    Err(e) => {
                                        self.toasts.push(format!("duplicate failed: {e}"), true)
                                    }
                                }
                            }
                        }
                        Err(e) => self.toasts.push(e, true),
                    },
                }
            }
            ModalAction::ConfirmAccept(purpose) => {
                self.modal = ModalState::None;
                match purpose {
                    ConfirmPurpose::DeleteProfile(name) => {
                        let dest = self.profile_dir.join(format!("{name}.json"));
                        let cfg_path = switcher_config_path();
                        let refs = switcher_references(&cfg_path, &name);
                        match std::fs::remove_file(&dest) {
                            Ok(()) => {
                                if let Ok(mut cfg) = SwitcherConfig::load(&cfg_path) {
                                    let mut changed = false;
                                    if cfg.default_profile == name {
                                        cfg.default_profile.clear();
                                        changed = true;
                                    }
                                    let before_len = cfg.rules.len();
                                    cfg.rules.retain(|r| r.profile != name);
                                    if cfg.rules.len() != before_len {
                                        changed = true;
                                    }
                                    if changed {
                                        let _ = cfg.save(&cfg_path);
                                        self.switcher.reload_rules_preserve_enabled();
                                    }
                                }
                                let _ = reconcile_rules(&self.profile_dir, &cfg_path);
                                self.switcher.reload_rules_preserve_enabled();
                                if self.switcher.status().active_profile.as_deref() == Some(&name) {
                                    self.switcher.set_active_profile_hint(None);
                                }
                                if self.snapshot.active_profile.as_deref() == Some(&name) {
                                    self.sampler.set_active_profile(None);
                                }
                                if self.editing_name.as_deref() == Some(&name) {
                                    self.editing_name = None;
                                    self.edit_doc = None;
                                }
                                self.refresh_profiles();
                                let msg = if refs.is_empty() {
                                    format!("Deleted {name}")
                                } else {
                                    format!(
                                        "Deleted {name} (cleared references: {})",
                                        refs.join(", ")
                                    )
                                };
                                self.toasts.push(msg, false);
                            }
                            Err(e) => self.toasts.push(format!("Delete failed: {e}"), true),
                        }
                    }
                    ConfirmPurpose::SaveOnboard(name) => {
                        let p = self.profile_dir.join(format!("{name}.json"));
                        if let Ok(prof) = Profile::load(&p) {
                            self.sampler.clear_preview();
                            let samp = Arc::clone(&self.sampler);
                            let sw = Arc::clone(&self.switcher);
                            let tx = self.async_tx.clone();
                            self.toasts.push("Writing to keyboard flash...", false);
                            self.sampler.submit_async(
                                move |kb| {
                                    let plan = prof.plan(kb, true)?;
                                    let wrote_km = plan.keymap.is_some();
                                    plan.execute(kb, true)?;
                                    if wrote_km {
                                        samp.refresh_keymap();
                                    }
                                    samp.set_active_profile(Some(name.clone()));
                                    sw.set_active_profile_hint(Some(name.clone()));
                                    write_onboard(&name);
                                    Ok(name)
                                },
                                move |res| match res {
                                    Ok(n) => {
                                        let _ = tx.send(AsyncEvent::Toast(
                                            format!("{n} saved to keyboard flash"),
                                            false,
                                        ));
                                        let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                                    }
                                    Err(e) => {
                                        let _ = tx.send(AsyncEvent::Toast(e, true));
                                    }
                                },
                            );
                        }
                    }
                    ConfirmPurpose::DeleteAdvBinding(kind) => match kind {
                        DeleteAdvKind::AdvancedKey(idx) => {
                            self.save_and_apply_profile(
                                move |prof, _| {
                                    let empty = AdvancedKey::empty(idx);
                                    let list = prof.advanced_keys.get_or_insert_with(Vec::new);
                                    if let Some(existing) = list.iter_mut().find(|x| x.index == idx)
                                    {
                                        *existing = empty;
                                    } else {
                                        list.push(empty);
                                    }
                                },
                                true,
                                Some("binding deleted"),
                            );
                        }
                        DeleteAdvKind::TapDance(idx) => {
                            self.save_and_apply_profile(
                                move |prof, _| {
                                    let empty = TapDance::empty(idx);
                                    let list = prof.tap_dance.get_or_insert_with(Vec::new);
                                    if let Some(existing) = list.iter_mut().find(|x| x.index == idx)
                                    {
                                        *existing = empty;
                                    } else {
                                        list.push(empty);
                                    }
                                },
                                true,
                                Some("binding deleted"),
                            );
                        }
                        DeleteAdvKind::Dks(idx) => {
                            self.save_and_apply_profile(
                                move |prof, _| {
                                    let empty = Dks::empty(idx);
                                    let list = prof.dks.get_or_insert_with(Vec::new);
                                    if let Some(existing) = list.iter_mut().find(|x| x.index == idx)
                                    {
                                        *existing = empty;
                                    } else {
                                        list.push(empty);
                                    }
                                },
                                true,
                                Some("binding deleted"),
                            );
                        }
                    },
                }
            }
            ModalAction::TypedConfirmAccept(purpose) => {
                self.modal = ModalState::None;
                match purpose {
                    TypedConfirmPurpose::CalibrateStart => {
                        let samp = Arc::clone(&self.sampler);
                        let tx = self.async_tx.clone();
                        self.sampler.submit_async(
                            move |kb| {
                                kb.with_dangerous_override(|kb| {
                                    kb.vendor_set(crate::protocol::Vendor::CalibrationStart, &[])
                                })?;
                                samp.refresh_calibration();
                                Ok(())
                            },
                            move |res| match res {
                                Ok(()) => {
                                    let _ = tx.send(AsyncEvent::Toast(
                                        "calibration started - press every key fully, then Finish"
                                            .into(),
                                        false,
                                    ));
                                }
                                Err(e) => {
                                    let _ = tx.send(AsyncEvent::Toast(e, true));
                                }
                            },
                        );
                    }
                    TypedConfirmPurpose::UnlockBoard => {
                        let pid = self
                            .config
                            .as_ref()
                            .map(|c| c.product_id)
                            .unwrap_or(self.identity.product_id);
                        if pid != 0 {
                            devices::unlock(pid, true);
                            let _ = devices::save_unlocked(&unlocked_boards_path());
                            self.toasts.push("Writing enabled on this board", false);
                            self.reload_config();
                        }
                    }
                    TypedConfirmPurpose::FactoryReset => {
                        self.sampler.clear_preview();
                        let bdir = backups_dir();
                        let samp = Arc::clone(&self.sampler);
                        let sw = Arc::clone(&self.switcher);
                        let tx = self.async_tx.clone();
                        self.sampler.submit_async(
                            move |kb| {
                                let backup = emergency_backup(kb, &bdir)?;
                                kb.with_dangerous_override(|kb| kb.cmd(Cmd::EepromReset, &[]))?;
                                kb.invalidate_populated_cache();
                                samp.refresh_keymap();
                                samp.refresh_calibration();
                                samp.set_active_profile(None);
                                sw.set_active_profile_hint(None);
                                clear_onboard();
                                Ok(backup)
                            },
                            move |res| match res {
                                Ok(path) => {
                                    let _ = tx.send(AsyncEvent::Toast(
                                        format!(
                                            "Factory reset done — snapshot saved to {}",
                                            path.display()
                                        ),
                                        false,
                                    ));
                                    let _ = tx.send(AsyncEvent::RefreshProfilesAndConfig);
                                }
                                Err(e) => {
                                    let _ = tx.send(AsyncEvent::Toast(e, true));
                                }
                            },
                        );
                    }
                }
            }
            ModalAction::ApplyBackupRestore(_path, json) => {
                self.sampler.clear_preview();
                let samp = Arc::clone(&self.sampler);
                let sw = Arc::clone(&self.switcher);
                let tx = self.async_tx.clone();
                self.sampler.submit_async(
                    move |kb| {
                        let ch = plan_restore(kb, &json)?;
                        apply_restore(kb, &ch)?;
                        if ch.keymap.is_some() {
                            samp.refresh_keymap();
                        }
                        samp.refresh_calibration();
                        samp.set_active_profile(None);
                        sw.set_active_profile_hint(None);
                        clear_onboard();
                        Ok("Backup restored and saved to keyboard flash".to_string())
                    },
                    move |res| {
                        let _ = tx.send(AsyncEvent::RestoreApplied(res));
                    },
                );
            }
        }
    }

    fn plan_restore_from_path(&mut self, path: PathBuf) {
        let meta_ok = std::fs::metadata(&path)
            .map(|m| m.len() <= 16 * 1024 * 1024)
            .unwrap_or(false);
        if !meta_ok {
            self.toasts
                .push("backup file is unreadable or exceeds 16 MiB limit", true);
            return;
        }
        let raw = match std::fs::read_to_string(&path) {
            Ok(r) => r,
            Err(e) => {
                self.toasts
                    .push(format!("could not read backup: {e}"), true);
                return;
            }
        };
        let stripped = raw.trim_start_matches('\u{feff}');
        let json = match serde_json::from_str::<serde_json::Value>(stripped) {
            Ok(v) => v,
            Err(e) => {
                self.toasts.push(format!("invalid JSON: {e}"), true);
                return;
            }
        };
        let tx = self.async_tx.clone();
        self.sampler.submit_async(
            move |kb| {
                let serial = kb
                    .info
                    .serial_number
                    .as_deref()
                    .filter(|s| !s.is_empty());
                let bk_serial = json
                    .get("device")
                    .and_then(|d| d.get("serial"))
                    .and_then(|s| s.as_str())
                    .filter(|s| !s.is_empty());
                if let (Some(a), Some(b)) = (serial, bk_serial) {
                    if a != b {
                        return Err(format!(
                            "connected device serial {a:?} does not match backup serial {b:?}"
                        ));
                    }
                } else if serial != bk_serial {
                    return Err(format!(
                        "connected device serial {serial:?} does not match backup serial {bk_serial:?}"
                    ));
                } else if let Some(bk_pid) = json
                    .get("device")
                    .and_then(|d| d.get("product_id"))
                    .and_then(|v| v.as_u64())
                {
                    if bk_pid != kb.info.product_id as u64 {
                        return Err(format!(
                            "backup product_id {bk_pid:#06x} does not match connected board {:#06x}",
                            kb.info.product_id
                        ));
                    }
                }
                let ch = plan_restore(kb, &json)?;
                let total = ch.total();
                let mut lines = Vec::new();
                lines.push(format!(
                    "Keymap: {}",
                    if ch.keymap.is_some() {
                        "differs (will write)"
                    } else {
                        "matches"
                    }
                ));
                lines.push(format!(
                    "Macros: {}",
                    if ch.macros.is_some() {
                        "differs (will write)"
                    } else {
                        "matches"
                    }
                ));
                lines.push(format!("Actuation keys to write: {}", ch.actuation.len()));
                lines.push(format!(
                    "Rapid trigger keys to write: {}",
                    ch.rapid_trigger.len()
                ));
                lines.push(format!(
                    "Advanced keys to write: {}",
                    ch.advanced_keys.len()
                ));
                lines.push(format!("DKS entries to write: {}", ch.dks.len()));
                lines.push(format!(
                    "Global lighting: {}",
                    if ch.light_info.is_some() {
                        "differs (will write)"
                    } else {
                        "matches"
                    }
                ));
                lines.push(format!(
                    "Per-key colors: {}",
                    if ch.key_colors.is_some() {
                        "differs (will write)"
                    } else {
                        "matches"
                    }
                ));
                let mut scalar_diffs = Vec::new();
                if ch.dead_band.is_some() {
                    scalar_diffs.push("dead zone");
                }
                if ch.feature_flags.is_some() {
                    scalar_diffs.push("feature flags");
                }
                if ch.game_mode.is_some() {
                    scalar_diffs.push("game mode");
                }
                if ch.bottom_optimize.is_some() {
                    scalar_diffs.push("bottom optimize");
                }
                if ch.box_light.is_some() {
                    scalar_diffs.push("box light");
                }
                lines.push(format!(
                    "Device settings: {}",
                    if scalar_diffs.is_empty() {
                        "match".to_string()
                    } else {
                        format!("will write {}", scalar_diffs.join(", "))
                    }
                ));
                Ok((path, json, lines, total))
            },
            move |res| {
                let _ = tx.send(AsyncEvent::RestorePlanned(res));
            },
        );
    }

    fn export_single_profile(&mut self, name: &str) {
        let src = self.profile_dir.join(format!("{name}.json"));
        let Ok(raw) = std::fs::read_to_string(&src) else {
            self.toasts.push("could not read profile", true);
            return;
        };
        let name = name.to_string();
        let tx = self.async_tx.clone();
        std::thread::spawn(move || {
            if let Some(dest) = rfd::FileDialog::new()
                .set_title("Export profile")
                .set_file_name(format!("{name}.json"))
                .add_filter("Profile files", &["json"])
                .save_file()
            {
                let msg = match std::fs::write(&dest, raw) {
                    Ok(()) => (format!("exported {name}"), false),
                    Err(e) => (format!("export failed: {e}"), true),
                };
                let _ = tx.send(AsyncEvent::Toast(msg.0, msg.1));
            }
        });
    }

    fn export_all_profiles(&mut self) {
        let mut profiles_json = Vec::new();
        for p in &self.profiles {
            let path = self.profile_dir.join(format!("{}.json", p.name));
            if let Ok(raw) = std::fs::read_to_string(&path) {
                let stripped = raw.trim_start_matches('\u{feff}');
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(stripped) {
                    profiles_json.push(v);
                }
            }
        }
        let count = self.profiles.len();
        let bundle = serde_json::json!({
            "kind": "madlad-profile-bundle",
            "exported": chrono::Local::now().to_rfc3339(),
            "profiles": profiles_json,
        });
        let tx = self.async_tx.clone();
        std::thread::spawn(move || {
            if let Some(dest) = rfd::FileDialog::new()
                .set_title("Export all profiles")
                .set_file_name("MADlad-profiles.json")
                .add_filter("Profile files", &["json"])
                .save_file()
            {
                if let Ok(text) = serde_json::to_string_pretty(&bundle) {
                    let msg = match std::fs::write(&dest, text) {
                        Ok(()) => (format!("Exported {count} profile(s)"), false),
                        Err(e) => (format!("Export failed: {e}"), true),
                    };
                    let _ = tx.send(AsyncEvent::Toast(msg.0, msg.1));
                }
            }
        });
    }

    pub(crate) fn import_profiles(&mut self) {
        let tx = self.async_tx.clone();
        std::thread::spawn(move || {
            if let Some(src) = rfd::FileDialog::new()
                .set_title("Import profile")
                .add_filter("Profile files", &["json"])
                .add_filter("All files", &["*"])
                .pick_file()
            {
                let _ = tx.send(AsyncEvent::ImportPicked(src));
            }
        });
    }

    fn import_profiles_from_path(&mut self, src: &std::path::Path) {
        let meta_ok = std::fs::metadata(src)
            .map(|m| m.len() <= 16 * 1024 * 1024)
            .unwrap_or(false);
        if !meta_ok {
            self.toasts
                .push("File is unreadable or exceeds 16 MiB limit", true);
            return;
        }
        let Ok(raw) = std::fs::read_to_string(src) else {
            self.toasts.push("Could not read file", true);
            return;
        };
        let stripped = raw.trim_start_matches('\u{feff}');
        let Ok(val) = serde_json::from_str::<serde_json::Value>(stripped) else {
            self.toasts.push("Invalid JSON file", true);
            return;
        };
        let bundle_kind = val.get("kind").and_then(|k| k.as_str());
        let docs: Vec<serde_json::Value> = if matches!(
            bundle_kind,
            Some("madlad-profile-bundle" | "mad68-profile-bundle")
        ) {
            val.get("profiles")
                .and_then(|p| p.as_array())
                .cloned()
                .unwrap_or_default()
        } else {
            vec![val]
        };

        let mut imported = Vec::new();
        let mut skipped = Vec::new();
        for doc in docs {
            let raw_name = doc.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let Ok(base_name) = safe_profile_name(raw_name) else {
                skipped.push(raw_name.chars().take(40).collect::<String>());
                continue;
            };
            let Ok(mut prof) = serde_json::from_value::<Profile>(doc) else {
                skipped.push(base_name);
                continue;
            };
            let name = unique_profile_name(&self.profile_dir, &base_name);
            prof.name = name.clone();
            let dest = self.profile_dir.join(format!("{name}.json"));
            prof.triggers = None;
            prof.trigger_exe = None;
            prof.trigger_title = None;
            if prof.save(&dest).is_ok() {
                imported.push(name);
            } else {
                skipped.push(name);
            }
        }

        if !skipped.is_empty() {
            self.toasts
                .push(format!("skipped: {}", skipped.join(", ")), true);
        }
        if let Some(first) = imported.first().cloned() {
            self.toasts
                .push(format!("imported {}", imported.join(", ")), false);
            self.refresh_profiles();
            self.open_profile(&first, true);
        }
        let _ = reconcile_rules(&self.profile_dir, &switcher_config_path());
    }
}

impl eframe::App for OpenMadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.snapshot = self.sampler.snapshot();
        self.handle_window_requests(ctx);
        self.handle_async_events(ctx);

        // Closing the window quits, unless the user chose to keep running in the tray.
        if ctx.input(|i| i.viewport().close_requested()) {
            let force_exit = self.allow_exit || self.quit_requested.load(Ordering::Relaxed);
            if !force_exit && self.close_to_tray && self.has_tray {
                self.window_visible = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                // Take the icon down now so it does not linger in the tray.
                tray::hide_icon();
                self.switcher.stop();
                self.sampler.stop();
            }
        }

        // Only pages that draw the board with live travel need it sampled.
        self.sampler.set_live_view(
            self.window_visible
                && self.screen == Screen::Hud
                && self.hud_view == HudView::Equipment
                && !matches!(self.tab, Tab::AppTrigger | Tab::OtherSettings),
        );

        // Periodic device identity refresh on Home screen (only while visible).
        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if self.screen == Screen::Home && self.window_visible && !is_minimized {
            ctx.request_repaint_after(Duration::from_secs(3));
            if self.last_identity_check.elapsed() >= Duration::from_secs(3) {
                self.identity = device_identity();
                self.last_identity_check = Instant::now();
            }
        }

        if self.screen == Screen::Home {
            egui::CentralPanel::default().show(ctx, |ui| match draw_home(ui, &self.identity) {
                HomeAction::OpenConfigurator => {
                    self.screen = Screen::Hud;
                    self.reload_config();
                }
                HomeAction::Rescan => {
                    self.identity = device_identity();
                    self.toasts.push("Re-scanned HID devices", false);
                }
                HomeAction::None => {}
            });
        } else {
            self.draw_hud_shell(ctx);
        }

        let modal_act = draw_modal(ctx, &mut self.modal);
        self.process_modal_action(modal_act);

        self.toasts.show(ctx);
    }
}

impl OpenMadApp {
    fn draw_hud_shell(&mut self, ctx: &egui::Context) {
        let mut tab_actions: Vec<TabAction> = Vec::new();

        self.draw_nav_rail(ctx);
        self.draw_profile_bar(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Protocol/layout warning banner
            let proto_mismatch = self
                .config
                .as_ref()
                .is_some_and(|c| !c.protocol_version_known);
            if proto_mismatch || self.layout_guessed {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(251, 146, 60, 28))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(251, 146, 60, 90)))
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        if proto_mismatch {
                            let ver = self.config.as_ref().map(|c| c.protocol_version).unwrap_or(0);
                            ui.label(
                                RichText::new(format!(
                                    "Warning: This keyboard reports protocol version {ver}, different from the version this driver was built and tested against. Back up first."
                                ))
                                .color(WARN)
                                .size(12.5),
                            );
                        }
                        if self.layout_guessed {
                            let rows = self.config.as_ref().map(|c| c.rows).unwrap_or(5);
                            let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
                            ui.label(
                                RichText::new(format!(
                                    "Warning: Physical key arrangement is unknown here, showing a {rows} x {cols} grid. Sending a board report from the Device tab helps add your layout."
                                ))
                                .color(WARN)
                                .size(12.5),
                            );
                        }
                    });
                ui.add_space(6.0);
            }

            ui.add_space(4.0);
            ui.label(heading(page_title(self.hud_view, self.tab), 20.0));
            ui.add_space(2.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(8.0);
                let mut shared = SharedViewRefs {
                    config: self.config.as_ref(),
                    snapshot: &self.snapshot,
                    onboard: &self.onboard,
                    edit_doc: self.edit_doc.as_ref(),
                    editing_name: self.editing_name.as_deref(),
                    default_profile: &self.default_profile,
                    sel: &mut self.sel,
                    layer: &mut self.layer,
                    show_lighting: !self.hide_lighting,
                };

                if self.hud_view == HudView::Macros {
                    macros::draw(ui, &mut shared, &mut self.macro_draft, &mut tab_actions);
                } else if self.tab == Tab::OtherSettings {
                    // Keep Device tools (Backup, Restore, Diagnostics, Unlock, Factory Reset)
                    // accessible even when no profile exists or is selected.
                    other_settings::draw(
                        ui,
                        &mut shared,
                        &mut self.diag_write_probe,
                        self.diag_busy,
                        &mut tab_actions,
                    );
                } else if self.editing_name.is_none() || self.edit_doc.is_none() {
                    panel_frame().show(ui, |ui| {
                        ui.set_max_width(480.0);
                        section_heading(ui, "No profile selected");
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Select a profile from the bar above, or create a new one to edit keymaps, lighting, and switch travel.",
                            )
                            .color(INK_2)
                            .size(13.0),
                        );
                        ui.add_space(12.0);
                        if primary_btn(ui, "Create profile").clicked() {
                            self.modal = ModalState::AskText {
                                title: "New profile".into(),
                                label: "Name".into(),
                                value: String::new(),
                                ok_label: "Create".into(),
                                purpose: TextPromptPurpose::NewProfile,
                            };
                        }
                    });
                } else {
                    match self.tab {
                        Tab::ChangeKeySetting => keymap::draw(
                            ui,
                            &mut shared,
                            self.km_overview.as_ref(),
                            &mut self.pick_cat,
                            &mut tab_actions,
                        ),
                        Tab::LightingSetting => lighting::draw(
                            ui,
                            &mut shared,
                            &mut self.light_draft,
                            &mut tab_actions,
                        ),
                        Tab::Performance => performance::draw(
                            ui,
                            &mut shared,
                            &mut self.perf_subtab,
                            &mut self.perf_draft,
                            &mut self.gauge,
                            &mut self.gauge_key,
                            &mut tab_actions,
                        ),
                        Tab::AdvancedKey => advanced_key::draw(
                            ui,
                            &mut shared,
                            &mut self.adv_subtab,
                            &mut self.adv_edit,
                            &mut self.adv_slot,
                            &mut tab_actions,
                        ),
                        Tab::AppTrigger => app_trigger::draw(
                            ui,
                            &mut shared,
                            &mut self.app_trigger_draft,
                            &mut tab_actions,
                        ),
                        Tab::OtherSettings => unreachable!("handled above"),
                    }
                }
                ui.add_space(24.0);
            });
        });

        // Keyboard shortcuts when no modal is open, no text input has focus, and
        // macro recording is not capturing keystrokes.
        if matches!(self.modal, ModalState::None)
            && !ctx.wants_keyboard_input()
            && !self.macro_draft.recording
        {
            let (esc, ctrl_a, ctrl_s) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Escape),
                    i.modifiers.command && i.key_pressed(egui::Key::A),
                    i.modifiers.command && i.key_pressed(egui::Key::S),
                )
            });
            if esc && !self.sel.is_empty() {
                self.sel.clear();
            }
            if ctrl_a
                && self.hud_view == HudView::Equipment
                && matches!(self.tab, Tab::Performance | Tab::LightingSetting)
            {
                let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
                let rows = self.config.as_ref().map(|c| c.rows).unwrap_or(5);
                let pop = self
                    .config
                    .as_ref()
                    .map(|c| c.populated.as_slice())
                    .unwrap_or(&[]);
                let (layout, _) = build_layout(rows, cols, pop);
                self.sel = populated_indices(&layout, cols, pop);
            }
            if ctrl_s {
                if self.hud_view == HudView::Macros {
                    tab_actions.push(TabAction::SaveMacroSlot {
                        index: self.macro_draft.selected_slot,
                        steps: self.macro_draft.steps.clone(),
                    });
                } else if self.tab == Tab::LightingSetting && self.editing_name.is_some() {
                    tab_actions.push(TabAction::SaveLightingFlash);
                } else if self.tab == Tab::Performance && self.editing_name.is_some() {
                    if self.perf_subtab == PerfSubtab::Travel && self.perf_draft.dirty {
                        let cols = self.config.as_ref().map(|c| c.cols).unwrap_or(15);
                        let rows = self.config.as_ref().map(|c| c.rows).unwrap_or(5);
                        let pop = self
                            .config
                            .as_ref()
                            .map(|c| c.populated.as_slice())
                            .unwrap_or(&[]);
                        let indices: Vec<usize> = if self.sel.is_empty() {
                            let (layout, _) = build_layout(rows, cols, pop);
                            populated_indices(&layout, cols, pop).into_iter().collect()
                        } else {
                            self.sel.iter().copied().collect()
                        };
                        let keys = indices.into_iter().map(|i| (i / cols, i % cols)).collect();
                        self.perf_draft.dirty = false;
                        tab_actions.push(TabAction::ApplyActuationAndRt {
                            keys,
                            act_mm: self.perf_draft.act_mm,
                            rt_enabled: self.perf_draft.rt_enabled,
                            rt_press_mm: self.perf_draft.rt_press_mm,
                            rt_release_mm: self.perf_draft.rt_release_mm,
                        });
                    } else if self.perf_subtab == PerfSubtab::Performance
                        && self.perf_draft.switches_dirty
                    {
                        self.perf_draft.switches_dirty = false;
                        let cur = self
                            .edit_doc
                            .as_ref()
                            .and_then(|p| p.performance.clone())
                            .unwrap_or_default();
                        tab_actions.push(TabAction::PatchPerformance(PerformanceSettings {
                            wasd_switch: Some(u8::from(self.perf_draft.wasd_switch)),
                            mac_switch: Some(u8::from(self.perf_draft.mac_switch)),
                            win_lock: Some(u8::from(self.perf_draft.win_lock)),
                            nkro_switch: Some(u8::from(self.perf_draft.nkro_switch)),
                            bottom_optimize: Some(u8::from(self.perf_draft.bottom_optimize)),
                            rgb_area: Some(u8::from(self.perf_draft.rgb_area)),
                            game_mode: Some(self.perf_draft.game_mode),
                            dead_band_top: cur.dead_band_top,
                            dead_band_bottom: cur.dead_band_bottom,
                        }));
                    }
                }
            }
        }

        self.process_tab_actions(tab_actions);
    }
}

fn load_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

pub fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(EMBEDDED_ICON_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}
