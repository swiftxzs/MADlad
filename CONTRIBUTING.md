# Contributing to MADlad

Bug reports, fixes and documentation improvements are welcome.

## Reporting a problem

[Open an issue](../../issues/new/choose). Include the MADlad version, Windows version and keyboard model. For an unlisted keyboard, attach the diagnostic report the app generates.

## Setting up

You need Windows and the stable [Rust](https://rustup.rs) toolchain (MSVC).

```powershell
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Sending a change

1. Fork the repository and create a branch from `main`.
2. Keep each pull request to one change. For anything large, open an issue first.
3. Run the commands above. GitHub Actions also checks every pull request.
4. Describe what you changed and how you tested it.

## Project notes

- Back up your keyboard with `MADlad backup` before testing writes.
- Supported boards are listed in `src/devices.rs`. Attach a diagnostic report when adding or verifying one.
- Keep the write-lock policy intact. Unknown commands must stay blocked.
- MADlad is licensed under GPL-3.0-only, and contributions use the same license.
