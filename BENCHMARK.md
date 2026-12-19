# Cross-Platform Benchmark & `dioxus-ui` Gap Tracker

Track real-world startup speed, memory usage, frame pacing, CSS compatibility, and missing `dioxus-ui` components across **Web**, **Desktop**, and **Blitz (Native)**.

## Target Matrix

| Metric | Web (WASM) | Desktop (WebView) | Blitz (Native) |
| --- | --- | --- | --- |
| Cold startup (ms) | _pending_ | _pending_ | _pending_ |
| Idle RAM (MB) | _pending_ | _pending_ | _pending_ |
| Active seek / EQ drag FPS | _pending_ | _pending_ | _pending_ |
| Release binary / bundle size | _pending_ | _pending_ | _pending_ |
| `backdrop-filter` support | Supported | Supported | Verify fallback |
| Pure-Rust zero-`eval` interactions | Verified | Verified | Verified |

## Missing / Upstream `dioxus-ui` Component Log

| Feature in `vlc-ui` | Status | Upstream `dioxus-ui` Action |
| --- | --- | --- |
| Seek bar + 0–200% volume slider | Using `dioxus_components::slider::Slider` | Check vertical orientation + hover preview tooltip |
| Right drawer (Queue / Chapters / Bookmarks) | Using `dioxus_components::tabs::Tabs` | Wire `DragAndDropList` for queue reorder in Phase 4 |
| 10-band Equalizer sliders | Using `dioxus_components::slider::Slider` + `Switch` | Verify compact vertical slider ergonomics in `dioxus-ui` |
| Waveform audio scrubber | Planned (Phase 3) | Evaluate adding a dedicated `Waveform` / canvas scrubber in `dioxus-ui` |
| Subtitle sync timeline | Planned (Phase 3) | Evaluate `Timeline` / range scrubber extension in `dioxus-ui` |
