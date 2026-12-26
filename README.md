# BlitzPlay (`dioxus-ui` + Blitz Native Media Player)

A modern, cross-platform media player built with **[dioxus-ui](https://github.com/iamAhsanMalik/dioxus-ui)** (Dioxus 0.8) and rendered natively with **Blitz**, inspired by Juxtopposed's *VLC Redesign (Community)* Figma design (CC BY 4.0).

## Download BlitzPlay

[![Download Latest Releases](https://img.shields.io/badge/Download-GitHub%20Releases-ff8800?style=for-the-badge&logo=github)](https://github.com/iamAhsanMalik/BlitzPlay/releases)
[![Open Web Player](https://img.shields.io/badge/Launch-Web%20Player-1f6feb?style=for-the-badge&logo=googlechrome&logoColor=white)](https://iamahsanmalik.github.io/BlitzPlay/)

| Platform | Formats | Direct Link |
|----------|---------|-------------|
| **Windows (x64)** | `.exe` (NSIS), `.msi`, Portable `.zip` (with `libmpv`) | [Download for Windows](https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/nightly) |
| **macOS** | `.dmg` / `.app` (with `libmpv`) | [Download for macOS](https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/nightly) |
| **Linux (x64)** | `.AppImage`, `.deb` (with `libmpv`) | [Download for Linux](https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/nightly) |
| **Android** | `.apk` (ARM64) | [Download for Android](https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/nightly) |
| **Web (Browser)** | Instant WASM Web App | [Launch in Browser](https://iamahsanmalik.github.io/BlitzPlay/) |

> All builds are automatically published to the **[Releases](https://github.com/iamAhsanMalik/BlitzPlay/releases)** page whenever the Native Bundle workflow runs.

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
