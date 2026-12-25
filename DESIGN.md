# MADlad — Design System (`DESIGN.md`)

## Visual Direction (Operate Mode)
**Matte Charcoal & Signal Gold** — crisp 1 px dark charcoal surfaces paired with electric signal gold (`#FFCC00`) for primary CTAs and selected keys, plus cyan/emerald live travel telemetry and monospace millimetre readouts.

## Palette & Contrast Floor
All text meets or exceeds **WCAG AA ≥ 4.5:1** contrast on its host surface; dark text (`ON_ACCENT`) sits on solid gold fills.

| Token | Hex | Role |
| --- | --- | --- |
| `BG` | `#121316` | Primary workspace ground |
| `SIDEBAR_BG` | `#16171B` | Compact 84 px icon+label navigation rail |
| `PANEL_BG` | `#1A1C21` | Primary cards (8 px radius, 1 px `BORDER`) |
| `NESTED_BG` | `#22252C` | Interactive control tracks & subpanels |
| `KEYCAP` / `KEYCAP_BEVEL` | `#24272F` / `#343844` | Interactive keyboard matrix keycaps |
| `INK` / `INK_2` / `INK_3` | `#F8FAFC` / `#C3CDDA` / `#94A3B8` | Primary, secondary, and muted text (≥ 5.6:1) |
| `ACCENT` / `ACCENT_DIM` | `#FFCC00` / `#4A3E10` | Primary actions, active keycap outline, active nav tint |
| `CYAN` / `GOOD` / `WARN` / `DANGER` | `#00D1FF` / `#22C55E` / `#FB923C` / `#F87171` | Live travel telemetry, ready, warning, destructive |

## Typography
- **Headings**: `Inter SemiBold` / `Space Grotesk SemiBold` / `Segoe UI Semibold` (`19` px page title, `15` px section).
- **Body**: `Inter Regular` / `Segoe UI` (`13.5` px body, `13` px button, `10.5` px rail labels).
- **Measurements**: `JetBrains Mono` / `Cascadia Mono` / `Consolas` (`12.5` px) strictly for millimetre travel, dead zones, VID:PID, and key metrics.

## Signature Move
**Interactive Hall-Effect Keyboard Matrix & Live Millimetre Switch-Travel Gauge** — multi-selectable keycaps showing per-key actuation & Rapid Trigger values alongside a real-time 0.0–3.5 mm travel meter with dead-zone hatching.

## Craft Constraints
- Zero one-sided stripe borders on navigation or cards; full rounded borders and subtle accent tints only.
- Single-owner HID `Sampler` thread with explicit typed confirmations (`ERASE` / `CALIBRATE`) for destructive flash actions.
