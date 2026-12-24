# MADlad

Native Rust + `egui` local driver and configurator for Madlions Hall-effect (magnetic switch) keyboards on Windows. One native window, no browser, no local web server, no background telemetry, and no network access.

- **Repository:** https://github.com/swiftxzs/MADlad
- **Releases (EXE & MSI):** https://github.com/swiftxzs/MADlad/releases

![MADlad Performance tab](assets/screenshot.png)

> **Attribution:** Fork of [OpenMAD](https://github.com/axiren/OpenMAD) by Axiren, rewritten in Rust with a native desktop interface. Protocol definitions, HID packet layouts, and the JSON profile/backup formats originate from OpenMAD. This is an unofficial community project, not affiliated with or endorsed by Axiren or Madlions.
>
> **Safety notice:** Back up your keyboard before making changes (`MADlad backup` or **Device → Take backup**). Use at your own risk.

---

## Features

### Performance & Magnetic Switch Tuning
- **Per-key actuation point**: Set global or per-key actuation depth in `0.01 mm` steps with a live switch-travel gauge and scrolling trace graph.
- **Rapid Trigger (RT)**: Per-key toggle with independent press (re-trigger) and release (reset) sensitivity in `0.01 mm` steps.
- **Dead zones**: Configurable top (press) and bottom (lift/reset) dead-band margins in millimeters.
- **Switch calibration**: Guided start/finish calibration behind a typed confirmation gate (`CALIBRATE`) with live calibrated-key count (`calibrated / total`).
- **Controller flags**: Swap WASD/arrow keys, Mac Base mode, Windows key lock, 6-key rollover (6KRO) toggle, false-touch prevention (bottom-out optimization), RGB area flag, and numeric game mode.

### Multi-Layer Key Remapping
- **4 layers**: `Win Base`, `Win Fn`, `Mac Base`, and `Mac Fn` (consistent across Remap and Advanced Keys), with descriptive hover tooltips on every keycap and explicit ISO (`ISO #`, `ISO \`) and keypad (`Num 0`–`Num 9`, `Num Enter`, etc.) labels.
- **Categorized key picker**: Full 100% keyboard layout picker, System/media keys, **Expand** tab (transparent, Win/Mac Fn layers, mouse movement/buttons/wheel, macOS Mission Control & Launchpad, and controller toggles like Swap WASD / WinLock / 6KRO), Macro slots (`M1`–`M16`), and Light Effect keys (`0x7820`–`0x782A`, plus NANO68 side-light controls, hidden automatically when RGB lighting is disabled).
- **One-click legacy RGB repair**: Detects and flags dead `0x7800`–`0x780A` RGB keycodes written by older versions and repairs both the board and all saved profiles in one click.
- **ISO & revision layout fitting**: Merges partial switch calibration with keymap slots (`populated_mask`) and adapts the 60%/65% board view to ISO keys (`ISO \`, `ISO #`) and minor PCB revisions (`fit_layout`) without falling back to a raw grid.
- **Onboard keymap awareness**: Detects whether the active profile's saved keymap matches the keyboard, diffs mismatches key-by-key, and lets you explicitly **Apply to board** or **Capture from board**. Automatic profile switching never overwrites permanent keymap flash.

### Advanced Keys (Hall-Effect Bindings)
- **Dynamic Key Stroke (DKS)**: 4-action multi-point travel bindings per slot with per-stage press/hold/release toggles.
- **Mod-Tap (MT)**: Independent tap and hold keycodes with configurable hold threshold timer (`ms`).
- **Rappy Snappy (RS)**: Compares two bound keys and prioritizes the deeper-pressed switch, with configurable actuation level and quick-trigger toggle.
- **SOCD (Snap Tap)**: Opposing-key resolution modes (`SOCD`, last-input priority, key-1/key-2 priority, neutral) with layer-aware binding and confirmation before deleting bindings.

### Onboard Macros (`M1`–`M16`)
- **Live keystroke recorder**: Captures key down/up events and inter-key delays (`ms`) directly in the app (pauses automatically when typing in text fields or switching tabs).
- **Manual step editor**: Add, inspect, and remove `tap`, `down`, `up`, `delay` (clamped safely to `65024 ms`), and ASCII `text` steps.
- **EEPROM safety**: Rejects `0x00` keycodes and out-of-range delays that would inject a NUL macro terminator, and fails safely instead of truncating tail slots on buffer overflow.

### RGB Lighting & LED Calibration
- **Global lighting effects**: Full controller effect list (static, animated, and custom), brightness (`0..=210`), speed, swatches, hex input, RGB sliders, and 2D HSV picker.
- **Per-key RGB**: Select individual keys or the entire board under `1. Customization` to paint per-key colors and save to onboard memory.
- **LED channel calibration**: Live-preview R/G/B gain calibration modal to correct unbalanced switch LEDs, stored locally in `led_gain.json`.
- **Non-RGB mode**: Enable **App (Preferences) → Hide RGB lighting** to hide lighting tabs and pickers without erasing lighting data from saved profiles.

### Named Profiles & Automatic App Switching
- **Profile management**: Create, rename (including case-only renames on Windows), duplicate, delete, export (single or all-profile bundle as `MADlad-profiles.json`), and import JSON profiles (with `safe_profile_name`-compliant duplicate naming). Imported profiles automatically strip app-trigger rules so they never hijack another profile's app binding.
- **Automatic foreground switching**: Bind any profile to one or more executables (supports `*` and `?` wildcards, case-insensitive) and/or window title substrings, or designate a fallback **Default** profile.
- **Flash-friendly switching & vendor flash-save sequence**: Profile switches write to volatile controller RAM (`FlashOp::Normal`) by default, avoiding unnecessary flash wear. **Save to keyboard** commits the full live actuation, Rapid Trigger, and lighting state using the manufacturer's `Erase` → `Normal` → `Write` bulk sequence (with settle pauses), so Rapid Trigger and lighting always survive unplugging.
- **Automatic reconnect & sleep/wake restore**: Watches USB presence and monotonic sleep gaps (`> 15 s`) — even when auto-switching is paused — and automatically restores the last applied volatile profile (actuation, Rapid Trigger, and lighting only; zero flash writes) after a replug or wake from sleep.
- **Onboard state tracking**: Tracks which profile is currently committed to flash (`onboard.json`) and keeps `switcher.json` synchronized on profile rename or delete.

### Backup, Restore & Board Diagnostics
- **Full onboard backup**: Captures keymap, macros, bulk actuation/Rapid Trigger tables, advanced keys, DKS, lighting, and controller scalars into timestamped JSON files under `backups/`.
- **Safe restore**: Verifies `backup_version`, `keymap.sha256`, `macros.sha256`, USB serial / product ID, matrix bounds, key-color lengths, and travel ranges before previewing diffs (with LED gain-quantization tolerance) and committing restored settings to onboard flash.
- **Automatic emergency backup**: Factory reset (`ERASE` typed confirmation) automatically saves a restorable pre-reset snapshot to `backups/` before sending `EepromReset`.
- **Board diagnostics**: Generates a JSON hardware report under `reports/` (with an optional volatile single-key write probe) and builds a pre-filled GitHub issue URL for adding or verifying new board models.

### System Tray & Resource Management
- **Optional tray mode**: Closing the window quits by default; enable **App (Preferences) → Keep running in the tray when I close the window** to keep auto-switching active in the background.
- **Tray menu**: Shows active profile, foreground app, auto-switch pause/resume toggle, quick profile switcher, apply-active-keymap shortcut, config reload, and clean quit (drains/joins worker threads before exiting).
- **Adaptive polling**: Live key travel polls only when the window is visible and on a board tab, throttles when unfocused, and pauses completely when minimized, hidden in the tray, or on non-board tabs.
- **Single-instance guard**: Enforces one running copy per data folder via a canonicalized SHA-256 named Windows event; launching a second copy brings the existing window to the front.

---

## Keyboard Shortcuts

When no modal or text field has focus:

| Shortcut | Scope | Action |
|---|---|---|
| `Ctrl+A` | Performance / Lighting | Select all populated keys on the board |
| `Escape` | Any board tab | Clear key selection (or close active modal) |
| `Ctrl+S` | Performance / Lighting / Macros | Apply dirty travel settings, save lighting to board, or save current macro slot |

---

## CLI Reference

```powershell
MADlad.exe [OPTIONS] [COMMAND]
```

### Options
- `--minimized` — Start hidden in the system tray (forces window visible if tray initialization fails).
- `--no-tray` — Disable the system tray icon (closing the window always quits).
- `--dry-run` — Evaluate and log auto-switch rules without writing to the keyboard.
- `--interval <SECONDS>` — Live telemetry sweep interval in seconds (default `0.03`, clamped to `0.005..=60.0`).

### Subcommands
- `MADlad backup` — Capture a full read-only onboard backup JSON into `backups/`.
- `MADlad restore <FILE> [--apply] [--force]` — Diff a backup JSON against the connected keyboard. Pass `--apply` to write changes; pass `--force` only if the device or backup lacks a USB serial number.

> Quit any running `MADlad` tray instance (and the original Python OpenMAD) before running CLI `backup` or `restore`—MADlad checks its single-instance guard so two processes cannot send competing HID packets to the same keyboard.

---

## Architecture & Safety Model

- **Single-owner HID worker (`Sampler`)**: All live telemetry, UI writes, tray actions, auto-switcher applies, calibration, and diagnostics execute serially on one HID thread — preventing concurrent `HidDevice` opens and packet interleaving.
- **Coalesced live previews**: Rapid slider drags (such as LED calibration) use a latest-wins preview slot instead of queueing unbounded HID writes.
- **Write-lock policy**: Commands are checked against `Cmd` / `Vendor` / `VialPrefix` allowlists. Unknown opcodes and `Cmd::Unhandled` are rejected; writes are blocked on unlisted boards or unconfirmed protocol versions unless explicitly unlocked under **Device**; destructive commands (`EepromReset`, `BootloaderJump`, `CalibrationStart`) require typed confirmation.
- **Atomic storage**: Profiles, settings, switcher config, onboard state, and backups are written via sibling temp files + atomic rename. `switcher.log` rotates automatically at `1 MiB`.

---

## Data Directory

All user data lives in `%APPDATA%\OpenMAD` (compatible with upstream OpenMAD profiles and backups). Override with `MADLAD_DATA_DIR` (or legacy `OPENMAD_DATA_DIR`), or click **App (Preferences) → Open data folder**. Debug builds launched from a source checkout use the checkout directory.

| Path | Purpose |
|---|---|
| `profiles/<name>.json` | Named keyboard profiles (actuation, RT, lighting, advanced keys, triggers, optional keymap) |
| `switcher.json` | Auto-switcher rules, default profile, debounce/dwell timings, enabled state |
| `switcher.log` | Auto-switch history (rotates to `switcher.log.old` at `1 MiB`) |
| `settings.json` | App preferences (`start_at_login`, `close_to_tray`, `hide_lighting`) |
| `onboard.json` | Last profile explicitly committed to keyboard flash |
| `led_gain.json` | Per-channel R/G/B LED calibration gains |
| `unlocked_boards.json` | Unverified PIDs explicitly unlocked by the user for writing |
| `backups/*.json` | Manual and automatic pre-factory-reset onboard snapshots |
| `reports/*.json` | Generated hardware diagnostic reports |

---

## Build, Test & Installer

### Requirements
- Rust `1.88+` stable toolchain (MSVC target on Windows)
- Optional for MSI builds: WiX v5 (`dotnet tool install --global wix --version 5.0.2`)

### Build & Test

```powershell
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

### Build MSI Installer

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

Outputs `dist\MADlad-<version>-x64.msi`:
- Per-user install into `%LOCALAPPDATA%\Programs\MADlad` (no admin rights required)
- Bundles `MADlad.exe`, `README.md`, and `version.ini`
- Creates a Start Menu shortcut, closes any running tray instance before upgrade/uninstall, and removes the `HKCU\...\Run\MADlad` startup entry on uninstall
- The MSI is unsigned

### Fonts
Uses `Inter` and `JetBrains Mono` if installed on the system or placed in a `fonts\` folder next to `MADlad.exe` (`Inter-Regular.ttf`, `Inter-SemiBold.ttf`, `JetBrainsMono-Regular.ttf`), falling back to `Segoe UI` and `Consolas`.

---

## Supported Keyboards

Defined in [`src/devices.rs`](src/devices.rs) under USB VID `0x373B` (usage page `0xFF60`, usage `0x61`), including the corrected `NANO68` / `NANO68 Pro` models. Writing is allowed by default only on verified boards reporting protocol version `9`. Unverified or unlisted `0x373B` boards open read-only with matrix width inferred from their USB product string so you can run a diagnostic board report or explicitly unlock/lock them live under **Device** without restarting.

---

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and checks.

---

## License

[GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`).
