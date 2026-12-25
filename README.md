<p align="center">
  <img src="assets/icon.png" width="112" alt="MADlad — Native Rust configurator for Madlions Hall-effect keyboards" />
</p>

<h1 align="center">MADlad — Native Rust Configurator for Madlions HE Keyboards</h1>

<p align="center">
  <strong>One fast native Windows driver and configurator for Madlions Hall-effect (magnetic switch) keyboards.</strong><br/>
  Tune 0.01 mm actuation &amp; Rapid Trigger, map 4 layers, configure SOCD/DKS/Mod-Tap, record onboard macros, and auto-switch profiles with zero browser overhead.
</p>

<p align="center">
  <a href="https://github.com/swiftxzs/MADlad/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/swiftxzs/MADlad?color=4f63e7" /></a>
  <a href="https://github.com/swiftxzs/MADlad/releases"><img alt="Total downloads" src="https://img.shields.io/github/downloads/swiftxzs/MADlad/total?color=0f766e" /></a>
  <a href="https://github.com/swiftxzs/MADlad/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/swiftxzs/MADlad/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="#get-started"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1674ca" /></a>
  <a href="#architecture--safety-model"><img alt="Rust + egui" src="https://img.shields.io/badge/Rust-egui%20native-087e82" /></a>
  <a href="LICENSE"><img alt="GPL-3.0 license" src="https://img.shields.io/badge/license-GPL--3.0-365469" /></a>
</p>

<p align="center">
  <a href="https://github.com/swiftxzs/MADlad/releases/latest"><strong>Download for Windows</strong></a> &nbsp;·&nbsp;
  <a href="#what-you-can-do">Features</a> &nbsp;·&nbsp;
  <a href="#showcase">Showcase</a> &nbsp;·&nbsp;
  <a href="#get-started">Get started</a> &nbsp;·&nbsp;
  <a href="#cli-reference">CLI</a> &nbsp;·&nbsp;
  <a href="#architecture--safety-model">Safety</a> &nbsp;·&nbsp;
  <a href="#documentation">Docs</a>
</p>

<p align="center">
  <img src="assets/madlad-demo.gif" alt="Animated showcase of MADlad: magnetic Hall-effect switch Rapid Trigger cross-section, 65% SOCD counter-strafing matrix with 1000 Hz live travel trace, and volatile RAM auto-switching with zero flash wear" />
</p>

**MADlad** is an open-source, local Windows configurator for **Madlions Hall-effect (magnetic switch) keyboards** built in **Rust + `egui`**. It runs in a single native window with **no browser, no local web server, no background telemetry, and no network access**.

> [!IMPORTANT]
> **Safety notice:** Always take a backup before making changes (`MADlad backup` or **Device → Take backup**). MADlad is an unofficial community fork of [OpenMAD](https://github.com/axiren/OpenMAD) rewritten in Rust — not affiliated with or endorsed by Axiren or Madlions. Use at your own risk.

## What you can do

### Feature overview

| Area | Key Capabilities | Highlights |
| --- | --- | --- |
| **Magnetic Switch Tuning** | Global or per-key actuation (`0.01 mm` steps), live switch-travel gauge & trace graph, **Rapid Trigger** (independent press/release sensitivity), top/bottom dead zones, guided `CALIBRATE` confirmation gate, and controller flags (WASD swap, Mac Base, WinLock, 6KRO, false-touch prevention). | `0.01 mm` · `Rapid Trigger` · `Dead zones` |
| **Multi-Layer Remapping** | 4 layers (`Win Base`, `Win Fn`, `Mac Base`, `Mac Fn`), 100% categorized key picker, System/Expand/Macro/RGB keys, ISO & PCB revision layout fitting (`populated_mask` / `fit_layout`), one-click legacy `0x7800` RGB repair, and key-by-key onboard keymap diffing. | `4 layers` · `ISO-aware` · `Onboard diff` |
| **Advanced HE Bindings** | **Dynamic Key Stroke (DKS)** (4-action multi-point travel), **Mod-Tap (MT)** with hold timer, **Rappy Snappy (RS)** deeper-press priority, and layer-aware **SOCD (Snap Tap)** (`SOCD`, last-input, key-1/2 priority, neutral). | `DKS` · `Mod-Tap` · `Rappy Snappy` · `SOCD` |
| **Macros & RGB Lighting** | Onboard `M1`–`M16` live recorder + manual step editor (`tap`, `down`, `up`, `delay`, ASCII `text`) with EEPROM NUL/overflow safety; global & per-key RGB, live-preview R/G/B **LED gain calibration**, and optional non-RGB UI mode. | `M1–M16` · `Per-key RGB` · `LED gain` |
| **Profiles & Auto-Switch** | Named profiles with single/bundle JSON import/export, wildcard foreground `.exe` & window-title auto-switching, volatile RAM switching (`FlashOp::Normal` — zero flash wear), explicit vendor `Erase → Normal → Write` flash save, and automatic USB reconnect & sleep/wake restore. | `0 flash wear` · `Wildcard rules` · `Wake restore` |
| **Backup & Diagnostics** | Verified timestamped JSON backups (`backup_version`, SHA-256 keymap/macro checks, serial/PID validation), automatic pre-factory-reset emergency snapshots, and hardware diagnostic reports with pre-filled GitHub issue links. | `SHA-256 verify` · `Pre-reset snapshot` |

### Why people use MADlad

- **Flash-friendly auto-switching:** Foreground app switching writes only to volatile controller RAM (`FlashOp::Normal`) and never overwrites permanent keymap flash. Use **Save to keyboard** when you want Rapid Trigger and lighting committed to flash via the manufacturer's `Erase → Normal → Write` sequence.
- **Survives replug & sleep/wake:** Watches USB presence and monotonic sleep gaps (`> 15 s`) — even while auto-switching is paused — and automatically restores your last active volatile profile without touching flash.
- **Zero wasted CPU in the tray:** Live travel telemetry polls only when visible on a board tab, throttles when unfocused, and pauses completely when minimized or hidden in the system tray (optional close-to-tray mode).
- **Single-owner HID & strict write-locks:** Every HID read, preview, calibration, and write runs serially on one `Sampler` worker thread against strict opcode allowlists, preventing interleaved packets or accidental writes to unverified boards.

## Showcase

![MADlad Performance tab](assets/screenshot.png)

<details>
<summary><strong>Keyboard shortcuts (when no modal or text field has focus)</strong></summary>

| Shortcut | Scope | Action |
| --- | --- | --- |
| `Ctrl+A` | Performance / Lighting | Select all populated keys on the board |
| `Escape` | Any board tab | Clear key selection (or close active modal) |
| `Ctrl+S` | Performance / Lighting / Macros | Apply dirty travel settings, save lighting to board, or save current macro slot |

</details>

<details>
<summary><strong>Supported keyboards &amp; board verification</strong></summary>

Defined in [`src/devices.rs`](src/devices.rs) under USB VID `0x373B` (usage page `0xFF60`, usage `0x61`), including the corrected `NANO68` / `NANO68 Pro` models. Writing is enabled by default only on verified boards reporting protocol version `9`. Unverified or unlisted `0x373B` boards open read-only with matrix width inferred from their USB product string so you can generate a diagnostic report or explicitly unlock/lock them live under **Device** without restarting.

</details>

## Get started

### 1. Install on Windows

Download either the per-user **`.msi` installer** (`%LOCALAPPDATA%\Programs\MADlad`, no admin rights required) or the standalone portable **`MADlad.exe`** from the [latest release](https://github.com/swiftxzs/MADlad/releases/latest).

> [!TIP]
> **Before changing settings:** Run `MADlad.exe backup` or open **Device → Take backup** to save a verified onboard snapshot in `backups/`.

### 2. Build from source

Requires **Rust `1.88+`** (MSVC toolchain on Windows). Optional for `.msi` builds: WiX v5 (`dotnet tool install --global wix --version 5.0.2`).

```powershell
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Build the per-user `.msi` installer (`dist\MADlad-<version>-x64.msi`):

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

## CLI reference

```powershell
MADlad.exe [OPTIONS] [COMMAND]
```

| Flag / Command | Purpose |
| --- | --- |
| `--minimized` | Start hidden in the system tray (shows window if tray init fails) |
| `--no-tray` | Disable the system tray icon (closing the window always quits) |
| `--dry-run` | Evaluate and log auto-switch rules without writing to the keyboard |
| `--interval <SECONDS>` | Live telemetry sweep interval in seconds (default `0.03`, clamped `0.005..=60.0`) |
| `MADlad backup` | Capture a full read-only onboard backup JSON into `backups/` |
| `MADlad restore <FILE> [--apply] [--force]` | Diff a backup JSON against the board (`--apply` writes; `--force` skips missing serial check) |

> [!NOTE]
> Quit any running `MADlad` tray instance (and legacy Python OpenMAD) before running CLI `backup` or `restore` — MADlad enforces a single-instance named Windows event guard per data directory.

## Architecture & safety model

- **Single-owner HID worker (`Sampler`):** Serializes all telemetry, UI writes, tray actions, auto-switcher applies, calibration, and diagnostics on one thread to prevent concurrent `HidDevice` opens and packet interleaving.
- **Coalesced live previews:** Rapid slider drags (such as LED calibration) use a latest-wins slot rather than queuing unbounded HID packets.
- **Write-lock & typed confirmations:** Rejects unknown opcodes and `Cmd::Unhandled`; blocks writes on unverified boards unless unlocked; gates destructive actions (`EepromReset`, `BootloaderJump`, `CalibrationStart`) behind typed confirmations (`ERASE` / `CALIBRATE`) with automatic pre-reset backups.
- **Atomic data storage:** Profiles, settings, switcher config, onboard state, and backups write via sibling temp files + atomic rename. `switcher.log` rotates at `1 MiB`.

<details>
<summary><strong>Data directory layout (<code>%APPDATA%\OpenMAD</code>)</strong></summary>

Compatible with upstream OpenMAD profiles and backups. Override via `MADLAD_DATA_DIR` (or legacy `OPENMAD_DATA_DIR`), or open from **App (Preferences) → Open data folder**.

| Path | Purpose |
| --- | --- |
| `profiles/<name>.json` | Named keyboard profiles (actuation, RT, lighting, advanced keys, triggers, optional keymap) |
| `switcher.json` | Auto-switcher rules, default profile, debounce/dwell timings, enabled state |
| `switcher.log` | Auto-switch history (rotates to `switcher.log.old` at `1 MiB`) |
| `settings.json` | App preferences (`start_at_login`, `close_to_tray`, `hide_lighting`) |
| `onboard.json` | Last profile explicitly committed to keyboard flash |
| `led_gain.json` | Per-channel R/G/B LED calibration gains |
| `unlocked_boards.json` | Unverified PIDs explicitly unlocked by the user for writing |
| `backups/*.json` | Manual and automatic pre-factory-reset onboard snapshots |
| `reports/*.json` | Generated hardware diagnostic reports |

**Fonts:** Uses `Inter` and `JetBrains Mono` if installed or placed in `fonts\` beside `MADlad.exe`, falling back to `Segoe UI` and `Consolas`.

</details>

## Documentation

| I want to… | Open |
| --- | --- |
| Download the latest Windows `.msi` or portable `.exe` | [GitHub Releases](https://github.com/swiftxzs/MADlad/releases/latest) |
| Read the product brief &amp; design system tokens | [PRODUCT.md](PRODUCT.md) · [DESIGN.md](DESIGN.md) |
| Check supported USB PIDs & board definitions | [`src/devices.rs`](src/devices.rs) |
| Report a bug, request a board, or contribute | [Issues](https://github.com/swiftxzs/MADlad/issues/new/choose) · [CONTRIBUTING.md](CONTRIBUTING.md) |
| Inspect CI builds & test runs | [GitHub Actions](https://github.com/swiftxzs/MADlad/actions) |

## License and credits

[GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`).

Fork of [OpenMAD](https://github.com/axiren/OpenMAD) by Axiren, rewritten in Rust with a native `egui` desktop interface. Protocol definitions, HID packet layouts, and JSON profile/backup formats originate from OpenMAD. Unofficial community project — not affiliated with or endorsed by Axiren or Madlions.
