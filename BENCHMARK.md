# `BlitzPlay` Benchmark & `dioxus-ui` Component Gap Tracker

This document tracks **multi-platform parity (Web, Desktop, Blitz Native)** and every component missing from [`iamAhsanMalik/dioxus-ui`](https://github.com/iamAhsanMalik/dioxus-ui) discovered while implementing Juxtopposed's **VLC Redesign (Community)** (CC BY 4.0).

## 1. Platform & Architecture Rules

| Check | Status | Notes |
| --- | --- | --- |
| Dioxus version | `0.8.0-alpha.4` | Pinned to `d2a18ae3dc7a4cf51ed684e074e38590a46334ee` |
| Rust toolchain | `1.98.1` | Cutting-edge alignment with `dioxus-ui` CI |
| `document::eval` calls | **0** | Pure Rust + declarative RSX attributes across all 11 PRs |
| Blitz CSS safety | **Pass** | Zero `:has()`, zero `color-mix()`, zero `position: sticky`, zero `overflow: auto`, solid RGBA popover fallbacks |
| Keyboard & RTL | **Pass** | `Ctrl+K` Command Palette, `Ctrl+Shift+B` Perf HUD, `Escape` panel dismiss, `PageUp`/`PageDown` TV channel switch, `dir="rtl"` mirroring with `.vlc-bidi-ltr` timecodes |

## 2. `dioxus-ui` Components Used in `BlitzPlay`

- `dioxus_components::THEME` (base stylesheet)
- `Badge` (`BadgeVariant::Primary`, `BadgeVariant::Secondary`)
- `Command` (`Command`, `CommandInput`, `CommandList`, `CommandGroup`, `CommandItem`, `CommandEmpty`)
- `DataGrid` (`DataGrid`, `GridColumn`)
- `Kbd`, `KbdGroup`
- `Progress`
- `Settings` (`Settings`, `SettingsSearch`, `SettingsSidebar`, `SettingsNavItem`, `SettingsContent`, `SettingsSection`, `SettingsGroup`, `SettingsItem`, `SettingsItemTitle`, `SettingsItemDescription`, `SettingsItemControl`)
- `Slider`
- `Switch`
- `Tabs` (`Tabs`, `TabList`, `TabTrigger`, `TabContent`)

## 3. Upstream `dioxus-ui` Component Gaps to Build Next

Per our **`dioxus-ui`-first rule**, the following reusable primitives were prototyped in `BlitzPlay` and should be upstreamed into `iamAhsanMalik/dioxus-ui`:

1. **`VerticalSlider` / Bipolar Center-Zero EQ Slider** — `dioxus-ui`'s `Slider` is horizontal-only; a Blitz-safe vertical slider with center-zero fill (`-20 dB..+20 dB`) is needed for audio mixers and equalizers.
2. **`DirectionProvider` (RTL)** — Declarative `dir="rtl"` context provider that mirrors arrow-key roving order and directional icons without `document::eval`.
3. **`AccentSwatchGrid`** — Accessible radio-grid preset picker for multi-accent themes (complementing free-form color pickers).
4. **`FloatingPanel` (Non-Anchor Popover)** — Non-blocking viewport-anchored floating panel that works on Blitz (where CSS Anchor Positioning `anchor()` is not yet supported).
5. **`WaveformScrubber`** — Pure-Rust 2-layer compound-SVG audio scrubber (4 DOM nodes, 1 style update per tick) for media apps.
6. **`TimelineGrid` (EPG / Gantt)** — Windowed horizontal time-axis grid with absolute integer pixel slots and a live current-time marker.
