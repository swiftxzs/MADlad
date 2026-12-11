# openmad-rs

A configurator for Madlions HE magnetic-switch keyboards, in native Rust and egui.
One window, no local web server, no browser.

> **This is a fork of [OpenMAD](https://github.com/acciaw/OpenMAD) by Acciaw.** It is
> a rewrite of the original Python app in Rust, with a redesigned interface. The
> protocol work and the profile format come from OpenMAD. This is an unofficial
> project, not affiliated with or endorsed by Acciaw or Madlions.

## Features

- Per-key actuation, Rapid Trigger and dead zones
- Key remapping, macros and advanced keys
- Lighting control, which can be hidden
- Profiles, with automatic switching per application
- Tray support, off by default for the close button

Windows only has been tried.

> **Use at your own risk.** Reading has been checked on a MAD68 HE (0x1057,
> protocol 9). **Writing to a keyboard has not been tested.** Run `backup` first.

## Build and run

    cargo build --release
    target\release\openmad-rs.exe

Options: `--minimized`, `--no-tray`, `--dry-run` (log profile switches without
writing). Commands: `backup`, `restore <file> [--apply]`.

Quit the original OpenMAD first: two apps switching profiles on one keyboard
will overwrite each other.

## Installer

    powershell -ExecutionPolicy Bypass -File installer\build.ps1

writes `dist\openmad-rs-<version>-x64.msi`. It installs for the current user only,
into `%LOCALAPPDATA%\Programs\openmad-rs`, with a Start menu shortcut. Needs the
WiX v5 .NET tool to build. The MSI is not code-signed.

## Closing the window

Closing the window quits the app. To keep it running in the tray so profile
switching continues, tick **App > Keep running in the tray when I close the window**.

## Resource use

Key travel is read continuously only while the window is in front, slowly when it
is visible behind another app, and not at all when it is minimised, in the tray,
or on a page that does not show it.

## Look

The interface follows Wootility's design language. It uses Inter and JetBrains
Mono if they are installed or placed in a `fonts` folder next to the exe
(`Inter-Regular.ttf`, `Inter-SemiBold.ttf`, `JetBrainsMono-Regular.ttf`), and
Segoe UI and Consolas otherwise.

Keyboards without RGB: tick "Hide RGB lighting" under App (bottom left). It only
hides the controls; profiles keep their lighting settings.

## Data

Profiles and settings live in `%APPDATA%\OpenMAD`, in the same format as the
original, so nothing is lost by the rename. When started from this source
folder, they live in the folder itself. `OPENMAD_DATA_DIR` overrides both.

## Differences from the original

- No update check and no network access: upstream releases are the Python app, so
  an update from there would replace this one. Install a new MSI to update.
- If the firmware reports no switch positions at all, the standard 65% / 60%
  layout is assumed.

## Supported keyboards

The boards in [`src/devices.rs`](src/devices.rs) (vendor id 0x373B). Most of the
table was filled from the device list of Madlions' web configurator and has not
been tried on the hardware, although the app allows writing to all of them.
Writing stays locked if the firmware reports a protocol version other than 9.
A board that is not listed opens read-only.

## License

[GNU General Public License v3.0](LICENSE), the same as OpenMAD.

Original work: OpenMAD, copyright its authors. This version was modified in
December 2026: ported to Rust and egui, interface redesigned, update check removed,
and keyboard table extended.
