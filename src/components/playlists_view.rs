use crate::state::{format_time, play_item_at, use_player_state, MediaKind, PlaylistEntry};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    ChevronLeft, ChevronRight, Film, ListMusic, Music, Play, Plus, Shuffle, Trash2,
};

#[component]
pub fn PlaylistsView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut selected_pl = use_signal(|| 0usize);
    let mut mobile_detail_open = use_signal(|| false);
    let mut creating = use_signal(|| false);
    let mut new_name = use_signal(String::new);

    let playlists = state.playlists.read().clone();
    let library = state.library.read().clone();
    let active_idx = (selected_pl)().min(playlists.len().saturating_sub(1));

    rsx! {
        div {
            class: "vlc-lib-view vlc-pl-root",
            "data-testid": "playlists-view",
            "data-mobile-detail": if (mobile_detail_open)() { "true" } else { "false" },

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
                        onfocus: move |_| state.input_focused.set(true),
                        onblur: move |_| state.input_focused.set(false),
                        oninput: move |evt| new_name.set(evt.value()),
                    }
                    button {
                        class: "vlc-btn-accent",
                        r#type: "button",
                        onclick: move |_| {
                            let name = (new_name)().trim().to_string();
                            if !name.is_empty() {
                                let slug = name.to_lowercase().replace(' ', "-");
                                let id = format!("{slug}-{}", state.playlists.read().len() + 1);
                                let cur_id = state.current_item().id;
                                state.playlists.write().push(PlaylistEntry {
                                    id,
                                    name,
                                    description: "Custom user playlist".to_string(),
                                    item_ids: vec![cur_id],
                                });
                                let new_len = state.playlists.read().len();
                                selected_pl.set(new_len.saturating_sub(1));
                                new_name.set(String::new());
                                creating.set(false);
                                mobile_detail_open.set(true);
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
                            onclick: move |_| {
                                selected_pl.set(idx);
                                mobile_detail_open.set(true);
                            },
                            div { class: "vlc-pl-card-head",
                                ListMusic { size: "16px" }
                                span { class: "vlc-pl-title", "{pl.name}" }
                                span { class: "vlc-mono vlc-pl-badge", "{pl.item_ids.len()}" }
                                span { class: "vlc-mobile-only-chevron",
                                    ChevronRight { size: "15px" }
                                }
                            }
                            p { class: "vlc-pl-desc", "{pl.description}" }
                            div { class: "vlc-pl-card-actions",
                                button {
                                    class: "vlc-chip-btn vlc-chip-btn-active",
                                    r#type: "button",
                                    onclick: {
                                        let play_first_id = pl.item_ids.first().cloned();
                                        move |evt| {
                                            evt.stop_propagation();
                                            if let Some(ref first_id) = play_first_id {
                                                if let Some(lib_idx) = state.library.read().iter().position(|m| &m.id == first_id) {
                                                    play_item_at(state, engine, lib_idx, None);
                                                }
                                            }
                                        }
                                    },
                                    Play { size: "12px" }
                                    span { "Play" }
                                }
                                button {
                                    class: "vlc-chip-btn",
                                    r#type: "button",
                                    onclick: {
                                        let ids = pl.item_ids.clone();
                                        move |evt| {
                                            evt.stop_propagation();
                                            state.queue_shuffle.set(true);
                                            if let Some(pick_id) = ids.last().or_else(|| ids.first()) {
                                                if let Some(lib_idx) = state.library.read().iter().position(|m| &m.id == pick_id) {
                                                    play_item_at(state, engine, lib_idx, None);
                                                }
                                            }
                                            state.show_osd("Shuffle", "Playlist Shuffle On");
                                        }
                                    },
                                    Shuffle { size: "12px" }
                                    span { "Shuffle" }
                                }
                                if playlists.len() > 1 {
                                    button {
                                        class: "vlc-icon-btn",
                                        r#type: "button",
                                        aria_label: "Delete playlist",
                                        onclick: {
                                            let del_id = pl.id.clone();
                                            move |evt| {
                                                evt.stop_propagation();
                                                state.playlists.write().retain(|p| p.id != del_id);
                                                selected_pl.set(0);
                                                mobile_detail_open.set(false);
                                            }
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
                        // Mobile-only native back navigation bar when drilling into a playlist
                        div { class: "vlc-pl-mobile-back",
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| mobile_detail_open.set(false),
                                ChevronLeft { size: "14px" }
                                span { "All Playlists" }
                            }
                            span { class: "vlc-mono vlc-pl-badge", "{active_pl.item_ids.len()} items" }
                        }

                        div { class: "vlc-pl-detail-head",
                            div {
                                h3 { class: "vlc-pl-detail-title", "{active_pl.name}" }
                                p { class: "vlc-pl-desc", "{active_pl.description}" }
                            }
                            div { style: "display: flex; align-items: center; gap: 6px;",
                                button {
                                    class: "vlc-btn-secondary",
                                    r#type: "button",
                                    onclick: {
                                        let pl_id = active_pl.id.clone();
                                        move |_| {
                                            let cur = state.current_item();
                                            let mut added = false;
                                            {
                                                let mut list = state.playlists.write();
                                                if let Some(pl) = list.iter_mut().find(|p| p.id == pl_id) {
                                                    if !pl.item_ids.iter().any(|x| x == &cur.id) {
                                                        pl.item_ids.push(cur.id.clone());
                                                        added = true;
                                                    }
                                                }
                                            }
                                            if added {
                                                state.show_osd("Playlist", format!("Added {}", cur.title));
                                            }
                                        }
                                    },
                                    Plus { size: "13px" }
                                    span { "Add Current" }
                                }
                                button {
                                    class: "vlc-btn-accent",
                                    r#type: "button",
                                    onclick: {
                                        let first_id = active_pl.item_ids.first().cloned();
                                        move |_| {
                                            if let Some(ref fid) = first_id {
                                                if let Some(lib_idx) = state.library.read().iter().position(|m| &m.id == fid) {
                                                    play_item_at(state, engine, lib_idx, None);
                                                }
                                            }
                                        }
                                    },
                                    Play { size: "13px" }
                                    span { "Play All" }
                                }
                            }
                        }

                        div { class: "vlc-recent-list",
                            for id in active_pl.item_ids.iter().cloned() {
                                if let Some((lib_idx, item)) = library.iter().enumerate().find(|(_, m)| m.id == id) {
                                    div {
                                        key: "pli-{active_pl.id}-{item.id}",
                                        class: if (state.active_index)() == lib_idx { "vlc-recent-row vlc-queue-item-active" } else { "vlc-recent-row" },
                                        onclick: move |_| {
                                            play_item_at(state, engine, lib_idx, None);
                                        },
                                        div { class: "vlc-recent-icon",
                                            if item.kind == MediaKind::Video {
                                                Film { size: "16px" }
                                            } else {
                                                Music { size: "16px" }
                                            }
                                        }
                                        div { class: "vlc-recent-meta",
                                            div { class: "vlc-recent-title", "{item.title}" }
                                            div { class: "vlc-recent-sub", "{item.resolution} · {item.codec}" }
                                        }
                                        span { class: "vlc-mono vlc-recent-dur", "{format_time(item.duration_secs)}" }
                                        button {
                                            class: "vlc-chip-btn",
                                            r#type: "button",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                play_item_at(state, engine, lib_idx, None);
                                            },
                                            Play { size: "12px" }
                                            span { "Play" }
                                        }
                                        button {
                                            class: "vlc-icon-btn",
                                            r#type: "button",
                                            aria_label: "Remove track from playlist",
                                            onclick: {
                                                let pl_id = active_pl.id.clone();
                                                let rm_id = id.clone();
                                                move |evt| {
                                                    evt.stop_propagation();
                                                    let mut list = state.playlists.write();
                                                    if let Some(pl) = list.iter_mut().find(|p| p.id == pl_id) {
                                                        pl.item_ids.retain(|x| x != &rm_id);
                                                    }
                                                }
                                            },
                                            Trash2 { size: "12px" }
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
