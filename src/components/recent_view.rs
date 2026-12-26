use crate::state::{
    clear_recent_library, format_time, play_item_at, remove_library_item, use_player_state,
    MediaKind,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{Clock, Film, Globe, Music, Play, Trash2};

#[component]
pub fn RecentView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut filter = use_signal(|| "all");
    let items = state.library.read().clone();
    let save_enabled = state.settings.read().save_recent_history;

    let mut recent_items: Vec<(usize, _)> = items
        .into_iter()
        .enumerate()
        .filter(|(_, item)| item.last_played_at > 0 || item.resume_pct > 0.0 || item.watched)
        .filter(|(_, item)| match (filter)() {
            "videos" => item.kind == MediaKind::Video && !item.is_network_stream(),
            "audio" => item.kind == MediaKind::Audio,
            "network" => item.is_network_stream(),
            _ => true,
        })
        .collect();
    recent_items.sort_by_key(|a| std::cmp::Reverse(a.1.last_played_at));

    rsx! {
        div { class: "vlc-lib-view", "data-testid": "recent-view",
            div { class: "vlc-lib-toolbar",
                div { class: "vlc-lib-pills",
                    for (key, label) in [
                        ("all", "All Recent"),
                        ("network", "Network / YouTube"),
                        ("videos", "Local Videos"),
                        ("audio", "Music"),
                    ] {
                        button {
                            key: "rf-{key}",
                            class: if (filter)() == key { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                            r#type: "button",
                            onclick: move |_| filter.set(key),
                            "{label}"
                        }
                    }
                }
                div { class: "vlc-lib-actions",
                    span { class: "vlc-lib-count vlc-mono", "{recent_items.len()} items" }
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        onclick: move |_| {
                            for item in state.library.write().iter_mut() {
                                item.resume_pct = 0.0;
                                item.watched = false;
                            }
                            state.show_osd("Recent", "Playback progress cleared");
                        },
                        Trash2 { size: "13px" }
                        span { "Clear progress" }
                    }
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        onclick: move |_| {
                            clear_recent_library(state, engine);
                        },
                        Trash2 { size: "13px" }
                        span { "Clear history" }
                    }
                }
            }

            if !save_enabled {
                div { class: "vlc-empty-banner",
                    Clock { size: "16px" }
                    span { "History recording is paused in Settings → Privacy." }
                }
            }

            if recent_items.is_empty() {
                div { class: "vlc-empty-banner",
                    Clock { size: "16px" }
                    span { "No recently played media yet. Local files and network/YouTube streams you play will appear here automatically." }
                }
            } else {
                div { class: "vlc-recent-list",
                    for (idx, item) in recent_items {
                        div { key: "rec-{item.id}", class: "vlc-recent-row",
                            div { class: "vlc-recent-icon",
                                if let Some(thumb) = item.resolved_thumbnail() {
                                    img {
                                        class: "vlc-recent-thumb-img",
                                        src: "{thumb}",
                                        alt: "{item.title}",
                                    }
                                } else if item.is_network_stream() {
                                    Globe { size: "16px" }
                                } else if item.kind == MediaKind::Video {
                                    Film { size: "16px" }
                                } else {
                                    Music { size: "16px" }
                                }
                            }
                            div { class: "vlc-recent-meta",
                                div { class: "vlc-recent-title", "{item.title}" }
                                div { class: "vlc-recent-sub",
                                    if item.source_uri.is_none() && !item.is_network_stream() {
                                        "{item.artist_or_studio} · Re-open local file to play"
                                    } else {
                                        "{item.artist_or_studio} · {item.codec} · {item.resolution}"
                                    }
                                }
                                if item.resume_pct > 0.0 {
                                    div { class: "vlc-recent-prog-track",
                                        div {
                                            class: "vlc-recent-prog-fill",
                                            style: "width: {item.resume_pct:.0}%;",
                                        }
                                    }
                                }
                            }
                            span { class: "vlc-mono vlc-recent-dur", "{format_time(item.duration_secs)}" }
                            button {
                                class: "vlc-btn-secondary",
                                r#type: "button",
                                onclick: {
                                    let item = item.clone();
                                    move |_| {
                                    if item.source_uri.is_none() && !item.is_network_stream() {
                                        state.show_osd(
                                            "Local File",
                                            "Browser file handle expired — drop or Open File again to resume",
                                        );
                                        return;
                                    }
                                    let seek_opt = if item.resume_pct > 0.5 && item.resume_pct < 99.0 {
                                        Some(
                                            (f64::from(item.duration_secs) * item.resume_pct / 100.0)
                                                .min(f64::from(item.duration_secs)),
                                        )
                                    } else {
                                        None
                                    };
                                    play_item_at(state, engine, idx, seek_opt);
                                    }
                                },
                                Play { size: "13px" }
                                span {
                                    if item.resume_pct > 0.0 && item.resume_pct < 99.0 {
                                        "Resume"
                                    } else {
                                        "Play"
                                    }
                                }
                            }
                            button {
                                class: "vlc-icon-btn",
                                r#type: "button",
                                title: "Remove from recently watched",
                                aria_label: "Remove item",
                                onclick: {
                                    let remove_id = item.id.clone();
                                    move |_| remove_library_item(state, engine, &remove_id)
                                },
                                Trash2 { size: "13px" }
                            }
                        }
                    }
                }
            }
        }
    }
}
