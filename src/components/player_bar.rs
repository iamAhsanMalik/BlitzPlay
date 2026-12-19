use crate::state::{format_time, use_player_state, PlaybackEngine};
use dioxus::prelude::*;
use dioxus_components::slider::Slider;
use dioxus_icons::lucide::{
    Film, ListVideo, Minimize2, Pause, Play, SkipBack, SkipForward, SlidersHorizontal, Volume2,
};

#[component]
pub fn PlayerBar() -> Element {
    let mut state = use_player_state();
    let current = state.current_item();
    let playing = (state.is_playing)();
    let pos = (state.position_secs)();
    let vol = (state.volume_pct)();
    let total_items = state.library.read().len();

    rsx! {
        footer { class: "vlc-player-bar", aria_label: "Playback controls",
            div { class: "vlc-now-playing",
                div { class: "vlc-cover-chip",
                    Film { size: "18px" }
                }
                div { style: "display: flex; flex-direction: column; min-width: 0;",
                    span { style: "font-size: 0.86rem; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                        "{current.title}"
                    }
                    span { style: "font-size: 0.74rem; color: var(--vlc-text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                        "{current.subtitle}"
                    }
                }
            }

            div { class: "vlc-transport",
                div { class: "vlc-transport-btns",
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Previous track",
                        onclick: move |_| {
                            let cur = (state.active_index)();
                            let prev = if cur == 0 { total_items.saturating_sub(1) } else { cur - 1 };
                            state.active_index.set(prev);
                            state.position_secs.set(0.0);
                        },
                        SkipBack { size: "16px" }
                    }
                    button {
                        class: "vlc-play-btn",
                        r#type: "button",
                        aria_label: if playing { "Pause" } else { "Play" },
                        onclick: move |_| state.toggle_play(),
                        if playing {
                            Pause { size: "16px" }
                        } else {
                            Play { size: "16px" }
                        }
                    }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Next track",
                        onclick: move |_| {
                            let next = ((state.active_index)() + 1) % total_items.max(1);
                            state.active_index.set(next);
                            state.position_secs.set(0.0);
                        },
                        SkipForward { size: "16px" }
                    }
                }
                div { class: "vlc-seek-row",
                    span { "{format_time(pos as u32)}" }
                    div { style: "flex: 1;",
                        Slider {
                            label: "Seek position",
                            horizontal: true,
                            min: 0.0,
                            max: f64::from(current.duration_secs),
                            step: 1.0,
                            default_value: pos,
                            on_value_change: move |val: f64| state.seek(val),
                        }
                    }
                    span { "{format_time(current.duration_secs)}" }
                }
            }

            div { class: "vlc-right-controls",
                Volume2 { size: "15px" }
                div { style: "width: 96px;",
                    Slider {
                        label: "Volume",
                        horizontal: true,
                        min: 0.0,
                        max: 200.0,
                        step: 5.0,
                        default_value: vol,
                        on_value_change: move |val: f64| state.set_volume(val),
                    }
                }
                span { style: "font-size: 0.72rem; color: var(--vlc-text-muted); width: 34px; text-align: right;",
                    "{vol:.0}%"
                }
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Playback speed",
                    style: "width: auto; padding: 0 8px; font-size: 0.72rem; font-weight: 600;",
                    onclick: move |_| {
                        let next = match ((state.playback_speed)() * 100.0) as u32 {
                            50 => 1.0,
                            100 => 1.25,
                            125 => 1.5,
                            150 => 2.0,
                            _ => 0.5,
                        };
                        state.playback_speed.set(next);
                    },
                    "{(state.playback_speed)():.2}x"
                }
                button {
                    class: if (state.mini_player)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Mini player",
                    onclick: move |_| state.mini_player.toggle(),
                    Minimize2 { size: "15px" }
                }
                button {
                    class: if (state.eq_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Equalizer",
                    onclick: move |_| state.eq_open.toggle(),
                    SlidersHorizontal { size: "16px" }
                }
                button {
                    class: if (state.queue_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Toggle Queue",
                    onclick: move |_| state.queue_open.toggle(),
                    ListVideo { size: "16px" }
                }
            }
        }
    }
}
