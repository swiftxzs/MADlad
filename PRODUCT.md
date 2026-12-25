# MADlad — Product Context

## Purpose
MADlad is an open-source, native Rust + `egui` Windows configurator for **Madlions Hall-effect (magnetic switch) keyboards** (fork of OpenMAD rewritten in Rust). It runs in a single local window with zero browser, zero local web server, and zero telemetry.

## Surface Mode
**Operate** — users open MADlad to tune 0.01 mm magnetic actuation, Rapid Trigger, dead zones, 4-layer keymaps, DKS/Mod-Tap/Rappy Snappy/SOCD, onboard macros (`M1`–`M16`), per-key RGB, and foreground-app volatile RAM auto-switching safely.

## Platform
`windows-native` (Rust `eframe` / `egui` + single-owner HID `Sampler` thread + optional system tray).

## Users
1. **Competitive FPS / Rhythm Player** — tunes 0.01 mm actuation & Rapid Trigger per key (e.g., WASD), inspects live switch-travel graphs, configures SOCD/Rappy Snappy, and auto-switches profiles in volatile RAM with zero flash wear.
2. **Keyboard Enthusiast** — remaps 4 layers (Win/Mac Base & Fn), records onboard macros, calibrates per-channel R/G/B LED gains, and maintains SHA-256 verified onboard backups.

## Primary Actions
- **Performance**: Select keys on the interactive keyboard matrix → tune actuation, Rapid Trigger press/release, dead zones, calibration, and controller flags.
- **Remap & Advanced**: Assign 4-layer keycodes, DKS, Mod-Tap, Rappy Snappy, and SOCD pairs.
- **Lighting & Macros**: Tune global/per-key RGB + LED gain calibration; record/edit onboard `M1`–`M16` macros.
- **App Link & Device**: Configure `.exe`/window-title auto-switch rules, take verified backups, and run hardware diagnostics.
