use crate::state::{format_time, use_player_state};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{Activity, X};

#[component]
pub fn PerfHud() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.perf_hud_open)() {
        return rsx! {};
    }

    let item_count = state.library.read().len();
    let bookmark_count = state.bookmarks.read().len();
    let theme = (state.theme_mode)().label();
    let accent = (state.accent_preset)().label();
    let dir = (state.layout_dir)().as_attr();
    let current = state.current_item();
    let pos = (state.position_secs)() as u32;
    let speed = (state.playback_speed)();
    let vol = (state.volume_pct)();
    let sub_delay = (state.subtitle_delay_ms)();
    let aud_delay = (state.audio_delay_ms)();

    let (backend, status_label, track_count) = if let Some(eng) = engine {
        let es = (eng.state)();
        (
            eng.backend_name(),
            format!("{:?}", es.status),
            es.tracks.len(),
        )
    } else {
        ("ui-only", "Idle".to_string(), 0)
    };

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
                span { class: "vlc-media-sub", "Runtime / Engine" }
                Badge { variant: BadgeVariant::Primary, "{target} · {backend}" }
                span { class: "vlc-media-sub", "Playback" }
                Badge { variant: BadgeVariant::Secondary, "{status_label} · {speed:.2}x · Vol {vol:.0}%" }
                span { class: "vlc-media-sub", "Position" }
                span { class: "vlc-bidi-ltr vlc-mono", "{format_time(pos)} / {format_time(current.duration_secs)}" }
                span { class: "vlc-media-sub", "Stream / Codec" }
                span { "{current.resolution} · {current.codec}" }
                span { class: "vlc-media-sub", "Sync / Tracks" }
                span { class: "vlc-bidi-ltr vlc-mono", "Sub {sub_delay:+}ms · Aud {aud_delay:+}ms · {track_count} tracks" }
                span { class: "vlc-media-sub", "Theme / Accent" }
                span { "{theme} · {accent} ({dir})" }
                span { class: "vlc-media-sub", "Library" }
                span { class: "vlc-bidi-ltr", "{item_count} items · {bookmark_count} bookmarks" }
            }
        }
    }
}
