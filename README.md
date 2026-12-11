# openmad-rs

Native Rust + egui configurator and local driver for Madlions Hall-effect keyboards on Windows. No browser, no local web server, no network access.

> Fork of [OpenMAD](https://github.com/acciaw/OpenMAD) by Acciaw, rewritten in Rust. Protocol definitions and profile format originate from OpenMAD. Unofficial project, not affiliated with or endorsed by Acciaw or Madlions.
>
> **Use at your own risk.** Back up your keyboard first (`openmad-rs backup` or **Device → Take backup**).

## Features

- Per-key actuation, Rapid Trigger, dead zones, and live switch-travel graph
- Multi-layer key remapping, onboard macros (M1–M16), and advanced keys (DKS, Mod-Tap, Rappy Snappy, SOCD)
- Global and per-key RGB lighting with LED channel calibration (can be hidden for non-RGB boards)
- Named profiles with automatic per-application switching (volatile RAM writes by default; explicit flash save)
- Optional system-tray background mode and per-user Windows MSI installer

## Build & Run

```powershell
cargo build --release
target\release\openmad-rs.exe
```

### CLI Options & Commands

- `--minimized` — start hidden in the system tray
- `--no-tray` — disable the tray icon (closing the window quits)
- `--dry-run` — log auto-switch decisions without writing to the keyboard
- `--interval <secs>` — live telemetry polling interval (default `0.03`, clamped to `0.005..=60.0`)
- `backup` — write a full read-only onboard backup JSON to `backups/`
- `restore <file> [--apply] [--force]` — diff or restore a backup JSON (`--force` allows restore when no USB serial is present)

Quit the original Python OpenMAD before running `openmad-rs` so both apps do not write to the keyboard concurrently.

## Installer

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

Outputs `dist\openmad-rs-<version>-x64.msi` (requires the WiX v5 .NET tool). Installs per-user into `%LOCALAPPDATA%\Programs\openmad-rs` with a Start Menu shortcut and cleans up the `Run` startup registry entry on uninstall. The MSI is unsigned.

## Tray & Resource Use

Closing the window exits by default. To keep auto-switching active in the tray, enable **App (Preferences) → Keep running in the tray when I close the window**.

- Live key travel polls only while the window is visible and on a board tab.
- Polling slows down when unfocused and pauses completely when minimized, hidden in the tray, or on non-board tabs.
- All HID access is serialized through a single worker thread.

## Appearance & Data

- Uses `Inter` and `JetBrains Mono` if installed or placed in a `fonts\` folder next to the executable; falls back to `Segoe UI` and `Consolas`.
- Non-RGB keyboards: enable **App (Preferences) → Hide RGB lighting**. Profiles retain their lighting fields.
- Data directory: `%APPDATA%\OpenMAD` (compatible with upstream OpenMAD profiles and backups). Override with `OPENMAD_DATA_DIR`. Debug builds launched from a source checkout use the checkout directory.

## Supported Keyboards

Defined in [`src/devices.rs`](src/devices.rs) (VID `0x373B`). Writing is locked if a board is unlisted or reports a protocol version other than `9`, unless explicitly unlocked under **Device**.

## License

[GNU General Public License v3.0](LICENSE).
