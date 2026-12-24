#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod device;
mod devices;
mod features;
mod instance;
mod keycodes;
mod paths;
mod profile;
mod protocol;
mod sampler;
mod settings;
mod switcher;
#[cfg(test)]
mod tests;
mod tray;
mod ui;
mod version;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use crate::backup::{apply_restore, plan_restore, save_backup_to_dir};
use crate::device::{Mad68, OpenOptions};
use crate::paths::{
    backups_dir, led_gain_path, profile_dir, switcher_config_path, switcher_log_path,
    unlocked_boards_path,
};
use crate::profile::ensure_default_profile;
use crate::protocol::load_led_gain;
use crate::sampler::Sampler;
use crate::switcher::{reconcile_rules, Switcher};
use crate::tray::{TrayAction, TrayController};
use crate::ui::app::{load_window_icon, OpenMadApp};

#[derive(Parser, Debug)]
#[command(
    name = "MADlad",
    about = "Native Rust + egui driver for Madlions HE keyboards"
)]
struct Cli {
    /// Start hidden in the system tray
    #[arg(long)]
    minimized: bool,
    /// Disable system tray icon (closing window quits the app)
    #[arg(long)]
    no_tray: bool,
    /// Log profile switching decisions without writing to the keyboard
    #[arg(long)]
    dry_run: bool,
    /// Telemetry sampling interval in seconds
    #[arg(long, default_value_t = 0.03)]
    interval: f32,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Capture a full read-only onboard backup to backups/
    Backup,
    /// Diff or restore an onboard backup JSON file
    Restore {
        file: PathBuf,
        #[arg(long)]
        apply: bool,
        /// Allow restore even when the device or backup has no USB serial number
        #[arg(long)]
        force: bool,
    },
}

fn guard_cli_against_running_instance() -> Result<(), i32> {
    let data_dir = paths::data_dir();
    if instance::is_running(&data_dir) {
        eprintln!(
            "MADlad is already running and holds the keyboard HID connection.\n\
             Quit MADlad from the system tray (or close its window) first, then run this command again."
        );
        return Err(1);
    }
    Ok(())
}

fn run_backup_cli() -> i32 {
    if let Err(code) = guard_cli_against_running_instance() {
        return code;
    }
    devices::load_unlocked(&unlocked_boards_path());
    match Mad68::open(OpenOptions::default()) {
        Ok(kb) => match save_backup_to_dir(&kb, &backups_dir()) {
            Ok(path) => {
                println!("Wrote backup to {}", path.display());
                0
            }
            Err(e) => {
                eprintln!("Backup failed: {e}");
                1
            }
        },
        Err(e) => {
            eprintln!("Could not open keyboard: {e}");
            1
        }
    }
}

fn run_restore_cli(file: PathBuf, apply: bool, force: bool) -> i32 {
    if let Err(code) = guard_cli_against_running_instance() {
        return code;
    }
    devices::load_unlocked(&unlocked_boards_path());
    let raw = match std::fs::read_to_string(&file) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Could not read {}: {e}", file.display());
            return 1;
        }
    };
    let json: serde_json::Value = match serde_json::from_str(raw.trim_start_matches('\u{feff}')) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Invalid JSON: {e}");
            return 1;
        }
    };
    let mut kb = match Mad68::open(OpenOptions {
        writes: apply,
        ..Default::default()
    }) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("Could not open keyboard: {e}");
            return 1;
        }
    };
    let serial = kb.info.serial_number.as_deref().filter(|s| !s.is_empty());
    let bk_serial = json
        .get("device")
        .and_then(|d| d.get("serial"))
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty());
    let serial_ok = match (serial, bk_serial) {
        (Some(a), Some(b)) => a == b,
        _ => force,
    };
    if !serial_ok {
        eprintln!(
            "Refusing restore: connected serial {:?} vs backup serial {:?} (pass --force if serial is absent)",
            serial, bk_serial
        );
        return 2;
    }
    let ch = match plan_restore(&kb, &json) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Restore plan failed: {e}");
            return 1;
        }
    };
    let total = ch.total();
    println!("Pending changes: {total}");
    if total == 0 {
        println!("Device already matches backup.");
        return 0;
    }
    if !apply {
        println!("Dry run: re-run with --apply to write.");
        return 0;
    }
    if let Err(e) = apply_restore(&mut kb, &ch) {
        eprintln!("Apply failed: {e}");
        return 1;
    }
    println!("Restore complete.");
    0
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();

    if let Some(cmd) = cli.command {
        // Release builds have no console of their own; borrow the caller's so
        // that backup/restore output is visible.
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
        let code = match cmd {
            Commands::Backup => run_backup_cli(),
            Commands::Restore { file, apply, force } => run_restore_cli(file, apply, force),
        };
        std::process::exit(code);
    }

    // Ensure the data directory exists before claiming the single-instance lock
    // so first-run and subsequent launches normalize to the exact same path.
    let data_dir = paths::data_dir();
    let _ = std::fs::create_dir_all(&data_dir);

    // Two copies would poll the keyboard and switch profiles against each other.
    // A background start (--minimized) does not pull the running one forward.
    let Some(instance) = instance::claim(&data_dir, !cli.minimized) else {
        return Ok(());
    };

    let pdir = profile_dir();
    let cfg_path = switcher_config_path();
    let log_path = switcher_log_path();

    devices::load_unlocked(&unlocked_boards_path());
    load_led_gain(&led_gain_path());
    ensure_default_profile(&pdir);
    reconcile_rules(&pdir, &cfg_path);

    let sampler = Arc::new(Sampler::new(pdir.clone(), cli.interval));
    sampler.start();

    let switcher = Arc::new(
        Switcher::new(pdir, cfg_path, log_path, cli.dry_run).with_sampler(Arc::clone(&sampler)),
    );
    let switcher_thread = {
        let sw = Arc::clone(&switcher);
        std::thread::Builder::new()
            .name("mad68-switcher".into())
            .spawn(move || {
                sw.startup_apply();
                while !sw.is_stopped() {
                    sw.poll_once();
                    let ms = sw.poll_interval_ms();
                    let mut slept = 0u64;
                    while slept < ms && !sw.is_stopped() {
                        let step = (ms - slept).min(100);
                        std::thread::sleep(Duration::from_millis(step));
                        slept += step;
                    }
                }
            })
            .expect("spawn switcher thread")
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1320.0, 840.0])
        .with_min_inner_size([1080.0, 680.0])
        .with_title("MADlad");
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    if cli.minimized && !cli.no_tray {
        viewport = viewport.with_visible(false);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let no_tray = cli.no_tray;
    let start_minimized = cli.minimized;
    let sampler_end = Arc::clone(&sampler);
    let switcher_end = Arc::clone(&switcher);

    let result = eframe::run_native(
        "MADlad",
        native_options,
        Box::new(move |cc| {
            let hwnd = tray::window_handle(cc);
            let ctx_show = cc.egui_ctx.clone();
            instance.on_second_launch(move || {
                // Un-hide natively first, so that egui starts running again.
                tray::show_window(hwnd);
                ctx_show.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx_show.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx_show.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx_show.request_repaint();
            });

            let (tray_tx, tray_rx) = mpsc::channel::<TrayAction>();
            let tray = if no_tray {
                None
            } else {
                let ctx_wake = cc.egui_ctx.clone();
                let wake = Arc::new(move || ctx_wake.request_repaint());
                TrayController::new(tray_tx, wake).ok()
            };
            // Never leave the app as an invisible zombie if --minimized was requested
            // but the tray icon failed to initialize.
            if start_minimized && tray.is_none() {
                tray::show_window(hwnd);
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Visible(true));
            }
            Ok(Box::new(OpenMadApp::new(
                cc,
                sampler,
                switcher,
                tray,
                tray_rx,
                no_tray,
                start_minimized,
            )))
        }),
    );

    switcher_end.stop();
    sampler_end.stop_and_join();
    let _ = switcher_thread.join();
    result
}
