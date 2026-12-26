use crate::state::{
    stop_playback_with_engine, toggle_play_current, use_player_state, NavSection, StageMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Activity, Captions, EyeOff, FolderOpen, Maximize2, Minimize2, Pause, Play, Radio, Settings,
    SlidersHorizontal, Sparkles, Square, Wrench, X,
};

#[component]
pub fn ConeMenu() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.cone_menu_open)() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "vlc-menu-clickaway",
            onclick: move |_| state.cone_menu_open.set(false),
        }
        div {
            class: "vlc-cone-menu",
            "data-testid": "vlc-cone-menu",
            role: "menu",
            onclick: move |evt| evt.stop_propagation(),

            // Native mobile bottom-sheet handle & header (hidden on desktop via CSS)
            div { class: "vlc-cone-sheet-chrome",
                div { class: "vlc-sheet-grabber-wrap",
                    div { class: "vlc-sheet-grabber" }
                }
                div { class: "vlc-mobile-sheet-head",
                    span { class: "vlc-mobile-sheet-title", "BlitzPlay Menu" }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Close menu",
                        onclick: move |_| state.cone_menu_open.set(false),
                        X { size: "16px" }
                    }
                }
            }

            div { class: "vlc-menu-group-label", "Media & Playback" }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.cone_menu_open.set(false);
                    state.navigate_to(NavSection::Folders);
                },
                FolderOpen { size: "15px" }
                span { class: "vlc-menu-text", "Open File / Folder..." }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+O" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.cone_menu_open.set(false);
                    state.navigate_to(NavSection::Network);
                },
                Radio { size: "15px" }
                span { class: "vlc-menu-text", "Open Network Stream..." }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+N" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    let was_playing = (state.is_playing)();
                    toggle_play_current(state, engine);
                    let now_playing = (state.is_playing)();
                    if now_playing != was_playing {
                        state.show_osd("Space", if now_playing { "Play" } else { "Pause" });
                    }
                    state.cone_menu_open.set(false);
                },
                if (state.is_playing)() { Pause { size: "15px" } } else { Play { size: "15px" } }
                span { class: "vlc-menu-text", if (state.is_playing)() { "Pause" } else { "Play" } }
                span { class: "vlc-menu-kbd vlc-mono", "Space" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    stop_playback_with_engine(state, engine);
                    state.show_osd("S", "Stopped");
                    state.cone_menu_open.set(false);
                },
                Square { size: "15px" }
                span { class: "vlc-menu-text", "Stop" }
                span { class: "vlc-menu-kbd vlc-mono", "S" }
            }

            div { class: "vlc-menu-divider" }
            div { class: "vlc-menu-group-label", "Audio, Video & Subtitles" }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.eq_open.set(true);
                    state.subtitles_open.set(false);
                    state.cone_menu_open.set(false);
                },
                SlidersHorizontal { size: "15px" }
                span { class: "vlc-menu-text", "Equalizer & Video Effects" }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+E" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.subtitles_open.set(true);
                    state.eq_open.set(false);
                    state.cone_menu_open.set(false);
                },
                Captions { size: "15px" }
                span { class: "vlc-menu-text", "Subtitles & Audio Tracks" }
                span { class: "vlc-menu-kbd vlc-mono", "V" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    let next = if (state.stage_mode)() == StageMode::Fullscreen {
                        StageMode::Embedded
                    } else {
                        StageMode::Fullscreen
                    };
                    state.stage_mode.set(next);
                    state.show_osd("F", if next == StageMode::Fullscreen { "Fullscreen" } else { "Windowed" });
                    state.cone_menu_open.set(false);
                },
                Maximize2 { size: "15px" }
                span { class: "vlc-menu-text", "Toggle Fullscreen" }
                span { class: "vlc-menu-kbd vlc-mono", "F" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    let next_mini = !(state.mini_player)();
                    state.mini_player.set(next_mini);
                    state.stage_mode.set(if next_mini {
                        StageMode::MiniPlayer
                    } else {
                        StageMode::Embedded
                    });
                    state.show_osd("Ctrl+H", if next_mini { "Mini Player" } else { "Standard View" });
                    state.cone_menu_open.set(false);
                },
                Minimize2 { size: "15px" }
                span { class: "vlc-menu-text", "Mini Player Mode" }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+H" }
            }

            div { class: "vlc-menu-divider" }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.customize_open.set(true);
                    state.cone_menu_open.set(false);
                },
                Wrench { size: "15px" }
                span { class: "vlc-menu-text", "Customize Player..." }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.hide_ui.toggle();
                    state.show_osd("Ctrl+\\", if (state.hide_ui)() { "UI Hidden" } else { "UI Visible" });
                    state.cone_menu_open.set(false);
                },
                EyeOff { size: "15px" }
                span { class: "vlc-menu-text", if (state.hide_ui)() { "Show Interface" } else { "Hide Interface" } }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+\\" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.navigate_to(NavSection::Settings);
                    state.cone_menu_open.set(false);
                },
                Settings { size: "15px" }
                span { class: "vlc-menu-text", "Settings" }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+P" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.perf_hud_open.toggle();
                    state.cone_menu_open.set(false);
                },
                Activity { size: "15px" }
                span { class: "vlc-menu-text", "Performance & Telemetry HUD" }
                span { class: "vlc-menu-kbd vlc-mono", "Ctrl+Shift+B" }
            }
            button {
                class: "vlc-menu-row",
                r#type: "button",
                onclick: move |_| {
                    state.onboarding_open.set(true);
                    state.cone_menu_open.set(false);
                },
                Sparkles { size: "15px" }
                span { class: "vlc-menu-text", "Welcome Setup Wizard" }
            }
        }
    }
}
