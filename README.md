# BlitzPlay (`dioxus-ui` + Blitz Native Media Player)

A modern, cross-platform media player built with **[dioxus-ui](https://github.com/iamAhsanMalik/dioxus-ui)** (Dioxus 0.8) and rendered natively with **Blitz**, inspired by Juxtopposed's *VLC Redesign (Community)* Figma design (CC BY 4.0).

## Core Principle: `dioxus-ui` First
Whenever a UI primitive or composite widget needed by `BlitzPlay` is missing or incomplete in `dioxus-ui`, **we build and test it in `dioxus-ui` first**, then consume it here. See [`BENCHMARK.md`](./BENCHMARK.md) for the live component gap tracker and cross-platform performance log.

## Run Locally (Web, Desktop, Blitz)

```bash
# Web (WASM)
dx serve --platform web

# Desktop (WebView)
dx serve --platform desktop

# Native (Blitz renderer — zero JS engine)
dx serve --desktop --renderer native --features native
```

## Bundle Native Installers (`dx bundle` / `tauri-bundler`)

`Dioxus.toml` is configured with `[bundle]` to package Blitz native installers using Dioxus's built-in open-source bundler (`tauri-bundler`):

```bash
# Windows — NSIS installer (.exe) or MSI (.msi)
dx bundle --windows --renderer native --features native --profile production --package-types nsis
dx bundle --windows --renderer native --features native --profile production --package-types msi

# macOS — DMG disk image (.dmg) / .app
dx bundle --macos --renderer native --features native --profile production --package-types dmg

# Linux — AppImage (.AppImage) / Debian (.deb)
dx bundle --linux --renderer native --features native --profile production --package-types appimage --package-types deb
```

## Testing & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Playwright E2E tests live in `playwright/` and run automatically on GitHub Actions alongside Rust CI and GitHub Pages deployment (`https://iamahsanmalik.github.io/BlitzPlay/`).
