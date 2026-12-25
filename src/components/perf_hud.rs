use crate::state::use_player_state;
use dioxus::prelude::*;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{Activity, X};

#[component]
pub fn PerfHud() -> Element {
    let mut state = use_player_state();
    if !(state.perf_hud_open)() {
        return rsx! {};
    }

    let item_count = state.library.read().len();
    let bookmark_count = state.bookmarks.read().len();
    let theme = (state.theme_mode)().label();
    let accent = (state.accent_preset)().label();
    let dir = (state.layout_dir)().as_attr();
    let current = state.current_item();

    let target = if cfg!(feature = "native") {
        "Native"
    } else if cfg!(feature = "desktop") {
        "Desktop"
    } else {
        "Web"
    };

    rsx! {
        aside {
            class: "vlc-perf-hud",
            "data-testid": "perf-benchmark-hud",
            aria_label: "Performance HUD",
            div { class: "vlc-eq-row",
                div { style: "display: flex; align-items: center; gap: 6px;",
                    Activity { size: "14px" }
                    strong { "Playback & Performance" }
                }
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Close Performance HUD",
                    onclick: move |_| state.perf_hud_open.set(false),
                    X { size: "14px" }
                }
            }
            div { class: "vlc-hud-grid",
                span { class: "vlc-media-sub", "Runtime" }
                Badge { variant: BadgeVariant::Primary, "{target}" }
                span { class: "vlc-media-sub", "Active Stream" }
                Badge { variant: BadgeVariant::Secondary, "{current.resolution}" }
                span { class: "vlc-media-sub", "Codec" }
                span { "{current.codec}" }
                span { class: "vlc-media-sub", "Theme / Accent" }
                span { "{theme} · {accent} ({dir})" }
                span { class: "vlc-media-sub", "Library" }
                span { class: "vlc-bidi-ltr", "{item_count} items · {bookmark_count} bookmarks" }
            }
        }
    }
}
