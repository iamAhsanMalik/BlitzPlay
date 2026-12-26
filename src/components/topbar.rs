use crate::components::icons::VlcConeSvg;
use crate::state::use_player_state;
use crate::theme::ThemeMode;
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Activity, Download, FolderOpen, Languages, Minus, Monitor, Moon, PanelLeft, Search, Square,
    Sun, X,
};

#[component]
pub fn TopBar() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let current = state.current_item();
    let theme_mode = (state.theme_mode)();
    let dir = (state.layout_dir)();
    let collapsed = (state.sidebar_collapsed)();

    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let native_win = dioxus::native::use_window();
    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let win_drag = native_win.clone();
    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let win_dbl = native_win.clone();
    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let win_min = native_win.clone();
    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let win_max = native_win.clone();

    rsx! {
        header {
            class: "vlc-topbar vlc-win-titlebar",
            "data-testid": "vlc-topbar",
            onmousedown: move |_| {
                #[cfg(feature = "desktop")]
                {
                    dioxus::desktop::window().drag();
                }
                #[cfg(all(feature = "native", not(feature = "desktop"), not(any(target_os = "android", target_os = "ios"))))]
                {
                    let _ = win_drag.drag_window();
                }
            },
            ondoubleclick: move |_| {
                #[cfg(feature = "desktop")]
                {
                    dioxus::desktop::window().toggle_maximized();
                }
                #[cfg(all(feature = "native", not(feature = "desktop"), not(any(target_os = "android", target_os = "ios"))))]
                {
                    win_dbl.set_maximized(!win_dbl.is_maximized());
                }
            },

            div { class: "vlc-topbar-nav",
                button {
                    class: if (state.cone_menu_open)() { "vlc-cone-btn vlc-cone-btn-active" } else { "vlc-cone-btn" },
                    r#type: "button",
                    "data-testid": "vlc-cone-menu-btn",
                    aria_label: "Open BlitzPlay Main Menu",
                    title: "BlitzPlay Menu",
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| {
                        state.cone_menu_open.toggle();
                        state.context_menu_open.set(false);
                    },
                    VlcConeSvg { size: 18 }
                }
                button {
                    class: if collapsed { "vlc-icon-btn vlc-icon-btn-active vlc-topbar-sidebar-btn" } else { "vlc-icon-btn vlc-topbar-sidebar-btn" },
                    r#type: "button",
                    "data-testid": "topbar-sidebar-toggle",
                    aria_label: if collapsed { "Expand sidebar" } else { "Collapse sidebar" },
                    title: if collapsed { "Expand sidebar" } else { "Collapse sidebar" },
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| state.sidebar_collapsed.toggle(),
                    PanelLeft { size: "15px" }
                }
                span { class: "vlc-topbar-filename", "{current.title} · {current.resolution}" }
                {
                    let eng_status = engine.map(|e| (e.state)().status);
                    let top_loading = (state.stream_loading_status)().or_else(|| match eng_status {
                        Some(dioxus_blitzplay::core::PlaybackStatus::Buffering) => {
                            Some("Buffering...".to_string())
                        }
                        Some(dioxus_blitzplay::core::PlaybackStatus::Loading) => {
                            Some("Loading...".to_string())
                        }
                        _ => None,
                    });
                    if let Some(msg) = top_loading {
                        rsx! {
                            button {
                                class: "vlc-topbar-loading-badge",
                                r#type: "button",
                                "data-testid": "topbar-loading-badge",
                                title: "Stream loading in background — click to open stage",
                                onmousedown: move |evt| evt.stop_propagation(),
                                onclick: move |_| {
                                    state.stage_visible.set(true);
                                    if (state.stage_mode)() == crate::state::StageMode::Library {
                                        state.stage_mode.set(crate::state::StageMode::Embedded);
                                    }
                                },
                                span { class: "vlc-spinner-sm" }
                                span { "{msg}" }
                            }
                        }
                    } else {
                        rsx! {}
                    }
                }
            }

            div { class: "vlc-topbar-center",
                button {
                    class: "vlc-search-pill",
                    r#type: "button",
                    "data-testid": "global-search-trigger",
                    aria_label: "Search library and commands",
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| state.command_open.toggle(),
                    Search { size: "13px" }
                    span { class: "vlc-search-placeholder", "Search library, streams, commands..." }
                    kbd { class: "vlc-search-kbd", "Ctrl K" }
                }
            }

            div { class: "vlc-topbar-actions",
                button {
                    class: "vlc-icon-btn vlc-topbar-pref-btn",
                    r#type: "button",
                    "data-testid": "rtl-toggle",
                    aria_label: "Toggle layout direction",
                    title: if dir.as_attr() == "rtl" { "Layout: RTL (click for LTR)" } else { "Layout: LTR (click for RTL)" },
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| {
                        let next = (state.layout_dir)().toggle();
                        state.layout_dir.set(next);
                    },
                    Languages { size: "14px" }
                }
                button {
                    class: "vlc-icon-btn vlc-topbar-pref-btn",
                    r#type: "button",
                    "data-testid": "theme-cycle-btn",
                    aria_label: "Switch color theme",
                    title: "Theme: {theme_mode.label()} (click to switch)",
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| {
                        let next = (state.theme_mode)().next();
                        state.theme_mode.set(next);
                    },
                    match theme_mode {
                        ThemeMode::Dark => rsx! { Moon { size: "14px" } },
                        ThemeMode::Light => rsx! { Sun { size: "14px" } },
                        ThemeMode::System => rsx! { Monitor { size: "14px" } },
                    }
                }
                button {
                    class: if (state.perf_hud_open)() { "vlc-icon-btn vlc-icon-btn-active vlc-topbar-pref-btn" } else { "vlc-icon-btn vlc-topbar-pref-btn" },
                    r#type: "button",
                    "data-testid": "topbar-perf-hud",
                    aria_label: "Toggle Performance HUD",
                    title: "Playback & Performance HUD",
                    onmousedown: move |evt| evt.stop_propagation(),
                    onclick: move |_| state.perf_hud_open.toggle(),
                    Activity { size: "14px" }
                }
                {
                    match (state.update_state)() {
                        crate::updater::UpdateCheckState::Available(info) => {
                            let tip = format!("Download {} ({})", info.version_label, info.tag_name);
                            rsx! {
                                button {
                                    class: "vlc-update-pill",
                                    r#type: "button",
                                    "data-testid": "topbar-update-player",
                                    title: "{tip}",
                                    onmousedown: move |evt| evt.stop_propagation(),
                                    onclick: move |_| crate::state::trigger_update_download(state, info.clone()),
                                    Download { size: "13px" }
                                    span { "Update Player" }
                                }
                            }
                        }
                        crate::updater::UpdateCheckState::Downloading(prog) => {
                            let downloaded_bytes = prog.downloaded_bytes;
                            let total_bytes = prog.total_bytes;
                            let percent = prog.percent;
                            let dl_mb = downloaded_bytes as f64 / (1024.0 * 1024.0);
                            let label = if total_bytes > 0 {
                                let tot = total_bytes;
                                let tot_mb = tot as f64 / (1024.0 * 1024.0);
                                format!("Updating {percent}% ({dl_mb:.1}/{tot_mb:.1} MB)")
                            } else if downloaded_bytes > 0 {
                                format!("Updating {dl_mb:.1} MB...")
                            } else {
                                "Starting update...".to_string()
                            };
                            rsx! {
                                span {
                                    class: "vlc-update-pill vlc-update-pill-busy",
                                    "data-testid": "topbar-update-player-busy",
                                    Download { size: "13px" }
                                    span { "{label}" }
                                    span { class: "vlc-update-pill-track",
                                        span {
                                            class: "vlc-update-pill-fill",
                                            style: "width: {percent}%;",
                                        }
                                    }
                                }
                            }
                        }
                        _ => rsx! {},
                    }
                }
                {
                    #[cfg(all(feature = "native", not(feature = "desktop")))]
                    {
                        rsx! {
                            button {
                                class: "vlc-quick-open-btn",
                                r#type: "button",
                                "data-testid": "topbar-quick-open",
                                title: "Open local video, audio, or subtitle files",
                                onmousedown: move |evt| evt.stop_propagation(),
                                onclick: move |_| open_native_media_dialog(state, engine),
                                FolderOpen { size: "13px" }
                                span { class: "vlc-open-label", "Open" }
                            }
                        }
                    }
                    #[cfg(not(all(feature = "native", not(feature = "desktop"))))]
                    {
                        rsx! {
                            label {
                                class: "vlc-quick-open-btn",
                                "data-testid": "topbar-quick-open",
                                title: "Open local video, audio, or subtitle files",
                                onmousedown: move |evt| evt.stop_propagation(),
                                input {
                                    class: "vlc-sr-only-input",
                                    r#type: "file",
                                    multiple: true,
                                    accept: "video/*,audio/*,.mkv,.mp4,.webm,.mov,.avi,.mp3,.flac,.wav,.ogg,.srt,.vtt,.ass",
                                    onchange: move |evt| {
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            crate::web_media::ingest_web_files(evt.files(), state, engine);
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        {
                                            let paths: Vec<std::path::PathBuf> = evt
                                                .files()
                                                .into_iter()
                                                .map(|f| f.path())
                                                .collect();
                                            crate::state::open_and_play_paths(state, engine, paths);
                                        }
                                    },
                                }
                                FolderOpen { size: "13px" }
                                span { class: "vlc-open-label", "Open" }
                            }
                        }
                    }
                }

                // Native caption controls (always visible on Desktop & Blitz Native, even when narrow)
                div { class: "vlc-win-controls",
                    button {
                        class: "vlc-win-btn",
                        r#type: "button",
                        aria_label: "Minimize window",
                        title: "Minimize",
                        onmousedown: move |evt| evt.stop_propagation(),
                        onclick: move |_| {
                            #[cfg(feature = "desktop")]
                            {
                                dioxus::desktop::window().set_minimized(true);
                            }
                            #[cfg(all(feature = "native", not(feature = "desktop"), not(any(target_os = "android", target_os = "ios"))))]
                            {
                                win_min.set_minimized(true);
                            }
                            #[cfg(not(any(feature = "desktop", feature = "native")))]
                            {
                                state.mini_player.toggle();
                            }
                        },
                        Minus { size: "13px" }
                    }
                    button {
                        class: "vlc-win-btn",
                        r#type: "button",
                        aria_label: "Maximize or restore window",
                        title: "Maximize / Restore",
                        onmousedown: move |evt| evt.stop_propagation(),
                        onclick: move |_| {
                            #[cfg(feature = "desktop")]
                            {
                                dioxus::desktop::window().toggle_maximized();
                            }
                            #[cfg(all(feature = "native", not(feature = "desktop"), not(any(target_os = "android", target_os = "ios"))))]
                            {
                                win_max.set_maximized(!win_max.is_maximized());
                            }
                            #[cfg(not(any(feature = "desktop", feature = "native")))]
                            {
                                crate::state::toggle_fullscreen(state);
                            }
                        },
                        Square { size: "11px" }
                    }
                    button {
                        class: "vlc-win-btn vlc-win-close",
                        r#type: "button",
                        aria_label: "Close window",
                        title: "Close",
                        onmousedown: move |evt| evt.stop_propagation(),
                        onclick: move |_| -> () {
                            #[cfg(feature = "desktop")]
                            {
                                dioxus::desktop::window().close();
                            }
                            #[cfg(all(feature = "native", not(feature = "desktop")))]
                            {
                                if let Some(eng) = engine {
                                    eng.stop();
                                }
                                std::process::exit(0);
                            }
                            #[cfg(not(any(feature = "desktop", feature = "native")))]
                            {
                                state.is_playing.set(false);
                                state.show_osd("BlitzPlay", "Playback stopped");
                            }
                        },
                        X { size: "14px" }
                    }
                }
            }
        }
    }
}

/// Invisible 8-direction edge & corner resize handles for frameless Desktop & Blitz Native windows.
#[component]
pub fn WindowResizeHandles() -> Element {
    #[cfg(any(
        not(any(feature = "desktop", feature = "native")),
        target_os = "android",
        target_os = "ios"
    ))]
    {
        rsx! {}
    }

    #[cfg(all(
        any(feature = "desktop", feature = "native"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    {
        #[cfg(feature = "desktop")]
        use dioxus::desktop::tao::window::ResizeDirection;
        #[cfg(all(feature = "native", not(feature = "desktop")))]
        use dioxus::native::winit::window::ResizeDirection;

        #[cfg(all(feature = "native", not(feature = "desktop")))]
        let native_win = dioxus::native::use_window();

        let handles: [(&str, ResizeDirection); 8] = [
            ("vlc-resize-n", ResizeDirection::North),
            ("vlc-resize-s", ResizeDirection::South),
            ("vlc-resize-w", ResizeDirection::West),
            ("vlc-resize-e", ResizeDirection::East),
            ("vlc-resize-nw", ResizeDirection::NorthWest),
            ("vlc-resize-ne", ResizeDirection::NorthEast),
            ("vlc-resize-sw", ResizeDirection::SouthWest),
            ("vlc-resize-se", ResizeDirection::SouthEast),
        ];

        rsx! {
            for (cls, dir) in handles {
                {
                    #[cfg(all(feature = "native", not(feature = "desktop")))]
                    let win = native_win.clone();
                    rsx! {
                        div {
                            key: "{cls}",
                            class: "vlc-resize-handle {cls}",
                            onmousedown: move |evt| {
                                evt.stop_propagation();
                                #[cfg(feature = "desktop")]
                                {
                                    let _ = dioxus::desktop::window().window.drag_resize_window(dir);
                                }
                                #[cfg(all(feature = "native", not(feature = "desktop")))]
                                {
                                    let _ = win.drag_resize_window(dir);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// Opens a non-blocking native file picker on Blitz (`native` feature), avoiding
/// Blitz's `<input type="file">` main-thread crash on Windows/macOS/Linux.
#[cfg(all(feature = "native", not(feature = "desktop")))]
pub fn open_native_media_dialog(
    mut state: crate::state::PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = &mut state;
        spawn(async move {
            let dialog = rfd::AsyncFileDialog::new()
                .set_title("Open Media Files — BlitzPlay")
                .add_filter(
                    "Media & Subtitles",
                    &[
                        "mp4", "mkv", "webm", "mov", "avi", "m4v", "ts", "mp3", "flac", "wav",
                        "ogg", "opus", "m4a", "aac", "wma", "srt", "vtt", "ass", "ssa", "m3u",
                        "m3u8",
                    ],
                );
            if let Some(handles) = dialog.pick_files().await {
                let paths: Vec<std::path::PathBuf> = handles
                    .into_iter()
                    .map(|h| h.path().to_path_buf())
                    .collect();
                crate::state::open_and_play_paths(state, engine, paths);
            }
        });
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = engine;
        state.show_osd("Open Media", "Use the system media library on mobile");
    }
}

/// Opens a subtitle-only native file picker on Blitz (`native` feature).
#[cfg(all(feature = "native", not(feature = "desktop")))]
pub fn open_native_subtitle_dialog(
    mut state: crate::state::PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = &mut state;
        spawn(async move {
            let dialog = rfd::AsyncFileDialog::new()
                .set_title("Load Subtitle File — BlitzPlay")
                .add_filter("Subtitles", &["srt", "vtt", "ass", "ssa"]);
            if let Some(handles) = dialog.pick_files().await {
                let paths: Vec<std::path::PathBuf> = handles
                    .into_iter()
                    .map(|h| h.path().to_path_buf())
                    .collect();
                crate::state::open_and_play_paths(state, engine, paths);
            }
        });
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = engine;
        state.show_osd("Subtitles", "Subtitle file picker is desktop-only");
    }
}
