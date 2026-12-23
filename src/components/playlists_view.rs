use crate::state::{format_time, use_player_state, PlaylistEntry};
use dioxus::prelude::*;
use dioxus_icons::lucide::{ListMusic, Play, Plus, Shuffle, Trash2};

#[component]
pub fn PlaylistsView() -> Element {
    let mut state = use_player_state();
    let mut selected_pl = use_signal(|| 0usize);
    let mut creating = use_signal(|| false);
    let mut new_name = use_signal(String::new);

    let playlists = state.playlists.read().clone();
    let library = state.library.read().clone();
    let active_idx = (selected_pl)().min(playlists.len().saturating_sub(1));

    rsx! {
        div { class: "vlc-lib-view", "data-testid": "playlists-view",
            div { class: "vlc-lib-toolbar",
                span { class: "vlc-lib-count vlc-mono", "{playlists.len()} playlists" }
                button {
                    class: "vlc-btn-secondary",
                    r#type: "button",
                    "data-testid": "new-playlist-btn",
                    onclick: move |_| creating.toggle(),
                    Plus { size: "13px" }
                    span { "New playlist" }
                }
            }

            if (creating)() {
                div { class: "vlc-pl-creator",
                    input {
                        class: "vlc-set-text-input",
                        r#type: "text",
                        placeholder: "Playlist title (e.g., Weekend Watchlist)",
                        value: "{new_name}",
                        oninput: move |evt| new_name.set(evt.value()),
                    }
                    button {
                        class: "vlc-btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            let name = (new_name)().trim().to_string();
                            if !name.is_empty() {
                                let id = name.to_lowercase().replace(' ', "-");
                                state.playlists.write().push(PlaylistEntry {
                                    id,
                                    name,
                                    description: "Custom user playlist".to_string(),
                                    item_ids: vec!["sintel", "big-buck-bunny"],
                                });
                                let new_len = state.playlists.read().len();
                                selected_pl.set(new_len.saturating_sub(1));
                                new_name.set(String::new());
                                creating.set(false);
                            }
                        },
                        "Create"
                    }
                }
            }

            div { class: "vlc-pl-layout",
                div { class: "vlc-pl-grid",
                    for (idx, pl) in playlists.iter().cloned().enumerate() {
                        div {
                            key: "pl-{pl.id}",
                            class: if idx == active_idx { "vlc-pl-card vlc-pl-card-active" } else { "vlc-pl-card" },
                            onclick: move |_| selected_pl.set(idx),
                            div { class: "vlc-pl-card-head",
                                ListMusic { size: "16px" }
                                span { class: "vlc-pl-title", "{pl.name}" }
                                span { class: "vlc-mono vlc-pl-badge", "{pl.item_ids.len()}" }
                            }
                            p { class: "vlc-pl-desc", "{pl.description}" }
                            div { class: "vlc-pl-card-actions",
                                button {
                                    class: "vlc-chip-btn",
                                    r#type: "button",
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        if let Some(first_id) = pl.item_ids.first() {
                                            if let Some(lib_idx) = state.library.read().iter().position(|m| m.id == *first_id) {
                                                state.active_index.set(lib_idx);
                                                state.position_secs.set(0.0);
                                                state.is_playing.set(true);
                                                state.stage_visible.set(true);
                                            }
                                        }
                                    },
                                    Play { size: "12px" }
                                    span { "Play" }
                                }
                                button {
                                    class: "vlc-chip-btn",
                                    r#type: "button",
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        state.queue_shuffle.set(true);
                                        state.queue_open.set(true);
                                    },
                                    Shuffle { size: "12px" }
                                    span { "Shuffle" }
                                }
                                if playlists.len() > 1 {
                                    button {
                                        class: "vlc-icon-btn",
                                        r#type: "button",
                                        aria_label: "Delete playlist",
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            state.playlists.write().remove(idx);
                                            selected_pl.set(0);
                                        },
                                        Trash2 { size: "13px" }
                                    }
                                }
                            }
                        }
                    }
                }

                if let Some(active_pl) = playlists.get(active_idx) {
                    div { class: "vlc-pl-detail",
                        h3 { class: "vlc-pl-detail-title", "{active_pl.name}" }
                        div { class: "vlc-recent-list",
                            for id in active_pl.item_ids.iter().copied() {
                                if let Some((lib_idx, item)) = library.iter().enumerate().find(|(_, m)| m.id == id) {
                                    div { key: "pli-{active_pl.id}-{item.id}", class: "vlc-recent-row",
                                        div { class: "vlc-recent-meta",
                                            div { class: "vlc-recent-title", "{item.title}" }
                                            div { class: "vlc-recent-sub", "{item.subtitle} · {item.codec}" }
                                        }
                                        span { class: "vlc-mono vlc-recent-dur", "{format_time(item.duration_secs)}" }
                                        button {
                                            class: "vlc-chip-btn",
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.active_index.set(lib_idx);
                                                state.position_secs.set(0.0);
                                                state.is_playing.set(true);
                                                state.stage_visible.set(true);
                                            },
                                            Play { size: "12px" }
                                            span { "Play" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
