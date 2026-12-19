use crate::state::{format_time, use_player_state, MediaKind, NavSection};
use dioxus::prelude::*;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::switch::Switch;

#[component]
pub fn MainStage() -> Element {
    let mut state = use_player_state();
    let section = (state.active_section)();
    let items = state.library.read().clone();

    let filtered: Vec<(usize, _)> = items
        .into_iter()
        .enumerate()
        .filter(|(_, item)| match section {
            NavSection::Videos => item.kind == MediaKind::Video,
            NavSection::Music => item.kind == MediaKind::Audio,
            _ => true,
        })
        .collect();

    rsx! {
        main { class: "vlc-stage",
            div { class: "vlc-stage-header",
                h1 { class: "vlc-stage-title", "{section.label()}" }
                Badge { variant: BadgeVariant::Secondary, "Web · Desktop · Blitz" }
            }

            if section == NavSection::Settings {
                div { style: "display: flex; flex-direction: column; gap: 14px; max-width: 480px;",
                    div { class: "vlc-eq-row",
                        span { "Dark Theme" }
                        Switch {
                            checked: (state.dark_mode)(),
                            aria_label: "Dark Theme",
                            on_checked_change: move |val| state.dark_mode.set(val),
                        }
                    }
                    div { class: "vlc-eq-row",
                        span { "10-Band Audio Equalizer" }
                        Switch {
                            checked: (state.eq_enabled)(),
                            aria_label: "10-Band Audio Equalizer",
                            on_checked_change: move |val| state.eq_enabled.set(val),
                        }
                    }
                }
            } else {
                div { class: "vlc-media-grid",
                    for (idx, item) in filtered {
                        button {
                            key: "{item.id}",
                            class: "vlc-media-card",
                            r#type: "button",
                            onclick: move |_| {
                                state.active_index.set(idx);
                                state.position_secs.set(0.0);
                                state.is_playing.set(true);
                            },
                            div { class: "vlc-media-thumb",
                                Badge { variant: BadgeVariant::Primary, "{item.resolution}" }
                                span { style: "font-size: 0.72rem; color: #e4e4ec;",
                                    "{format_time(item.duration_secs)}"
                                }
                            }
                            div { class: "vlc-media-meta",
                                span { class: "vlc-media-title", "{item.title}" }
                                span { class: "vlc-media-sub", "{item.subtitle}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
