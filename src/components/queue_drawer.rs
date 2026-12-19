use crate::state::{format_time, use_player_state};
use dioxus::prelude::*;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};

#[component]
pub fn QueueDrawer() -> Element {
    let mut state = use_player_state();
    if !(state.queue_open)() {
        return rsx! {};
    }

    let items = state.library.read().clone();
    let active_idx = (state.active_index)();

    rsx! {
        aside { class: "vlc-drawer", aria_label: "Playback queue and chapters",
            Tabs {
                default_value: "queue".to_string(),
                horizontal: true,
                width: "100%",
                TabList {
                    TabTrigger { value: "queue".to_string(), index: 0usize, "Queue" }
                    TabTrigger { value: "chapters".to_string(), index: 1usize, "Chapters" }
                    TabTrigger { value: "bookmarks".to_string(), index: 2usize, "Bookmarks" }
                }
                TabContent { index: 0usize, value: "queue".to_string(),
                    div { style: "display: flex; flex-direction: column; gap: 8px; margin-top: 12px;",
                        for (idx, item) in items.into_iter().enumerate() {
                            button {
                                key: "{item.id}",
                                class: if idx == active_idx { "vlc-queue-item vlc-queue-item-active" } else { "vlc-queue-item" },
                                r#type: "button",
                                onclick: move |_| {
                                    state.active_index.set(idx);
                                    state.position_secs.set(0.0);
                                    state.is_playing.set(true);
                                },
                                span { style: "font-size: 0.82rem; font-weight: 500;", "{item.title}" }
                                span { style: "font-size: 0.72rem; opacity: 0.75;", "{format_time(item.duration_secs)}" }
                            }
                        }
                    }
                }
                TabContent { index: 1usize, value: "chapters".to_string(),
                    p { style: "font-size: 0.82rem; color: var(--vlc-text-muted); margin-top: 12px;",
                        "00:00 Opening · 04:12 Market · 09:45 Dragon Cave"
                    }
                }
                TabContent { index: 2usize, value: "bookmarks".to_string(),
                    p { style: "font-size: 0.82rem; color: var(--vlc-text-muted); margin-top: 12px;",
                        "No bookmarks saved yet."
                    }
                }
            }
        }
    }
}
