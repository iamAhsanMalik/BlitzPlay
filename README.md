# VLC UI (`dioxus-ui` Multi-Platform Showcase)

A modern VLC Media Player Redesign built with **[dioxus-ui](https://github.com/iamAhsanMalik/dioxus-ui)** (Dioxus 0.8), inspired by Juxtopposed's *VLC Redesign (Community)* Figma design (CC BY 4.0).

## Core Principle: `dioxus-ui` First
Whenever a UI primitive or composite widget needed by `vlc-ui` is missing or incomplete in `dioxus-ui`, **we build and test it in `dioxus-ui` first**, then consume it here. See [`BENCHMARK.md`](./BENCHMARK.md) for the live component gap tracker and cross-platform performance log.

## Run Locally (Web, Desktop, Blitz)

```bash
# Web (WASM)
dx serve --platform web

# Desktop (WebView)
dx serve --platform desktop

# Native (Blitz renderer — zero JS engine)
dx serve --platform native
```

## Testing & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Playwright E2E tests live in `playwright/` and run automatically on GitHub Actions alongside Rust CI and GitHub Pages deployment (`https://iamahsanmalik.github.io/vlc-ui/`).
