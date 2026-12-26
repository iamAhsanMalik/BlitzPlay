use crate::state::{
    clear_recent_library, format_time, play_item_at, remove_library_item, use_player_state,
    MediaItem, MediaKind,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::data_grid::{DataGrid, GridColumn};
use dioxus_icons::lucide::{Check, Info, LayoutGrid, Play, Table, Trash2, X};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum VideoViewMode {
    Grid,
    Table,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResolutionFilter {
    All,
    Uhd4k,
    Hd1080,
    Local,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WatchedFilter {
    All,
    Unwatched,
    Watched,
}

#[component]
pub fn VideosView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut view_mode = use_signal(|| VideoViewMode::Grid);
    let mut res_filter = use_signal(|| ResolutionFilter::All);
    let mut watched_filter = use_signal(|| WatchedFilter::All);
    let mut info_item = use_context_provider(|| Signal::new(None::<MediaItem>));

    let items = state.library.read().clone();
    let filtered: Vec<(usize, MediaItem)> = items
        .into_iter()
        .enumerate()
        .filter(|(_, item)| item.kind == MediaKind::Video)
        .filter(|(_, item)| match res_filter() {
            ResolutionFilter::All => true,
            ResolutionFilter::Uhd4k => item.resolution.contains("4K"),
            ResolutionFilter::Hd1080 => item.resolution.contains("1080"),
            ResolutionFilter::Local => item.source_uri.is_some(),
        })
        .filter(|(_, item)| match watched_filter() {
            WatchedFilter::All => true,
            WatchedFilter::Unwatched => !item.watched,
            WatchedFilter::Watched => item.watched,
        })
        .collect();

    let rows: Rc<[MediaItem]> = filtered.iter().map(|(_, m)| m.clone()).collect();
    let columns = vec![
        GridColumn::new("title", "Title", |r: &MediaItem| rsx! { "{r.title}" })
            .sortable(|r| r.title.to_string()),
        GridColumn::new("resolution", "Resolution", |r: &MediaItem| {
            rsx! {
                Badge { variant: BadgeVariant::Secondary, "{r.resolution}" }
            }
        })
        .sortable(|r| r.resolution.to_string()),
        GridColumn::new("codec", "Codec", |r: &MediaItem| rsx! { "{r.codec}" }),
        GridColumn::new("duration", "Duration", |r: &MediaItem| {
            rsx! {
                span { class: "vlc-bidi-ltr", "{format_time(r.duration_secs)}" }
            }
        })
        .sortable_num(|r| f64::from(r.duration_secs)),
        GridColumn::new("status", "Status", |r: &MediaItem| {
            rsx! {
                if r.watched { "Watched" } else { "{r.resume_pct:.0}%" }
            }
        }),
        GridColumn::new("actions", "Actions", |r: &MediaItem| {
            rsx! { VideoTableRowActions { item: r.clone() } }
        }),
    ];

    rsx! {
        div { class: "vlc-videos-view", "data-testid": "vlc-videos-view",
            div { class: "vlc-filter-bar",
                div { class: "vlc-filter-group vlc-filter-scroll",
                    for (label, filter_val) in [
                        ("All Res", ResolutionFilter::All),
                        ("4K", ResolutionFilter::Uhd4k),
                        ("1080p", ResolutionFilter::Hd1080),
                        ("Local", ResolutionFilter::Local),
                    ] {
                        button {
                            key: "{label}",
                            r#type: "button",
                            class: if res_filter() == filter_val { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                            onclick: move |_| res_filter.set(filter_val),
                            "{label}"
                        }
                    }
                    span { class: "vlc-toolbar-divider" }
                    for (label, w_val) in [
                        ("All", WatchedFilter::All),
                        ("Unwatched", WatchedFilter::Unwatched),
                        ("Watched", WatchedFilter::Watched),
                    ] {
                        button {
                            key: "w-{label}",
                            r#type: "button",
                            class: if watched_filter() == w_val { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                            onclick: move |_| watched_filter.set(w_val),
                            "{label}"
                        }
                    }
                }

                div { class: "vlc-segmented",
                    button {
                        r#type: "button",
                        "data-testid": "videos-view-grid",
                        aria_label: "Grid view",
                        class: if view_mode() == VideoViewMode::Grid { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                        onclick: move |_| view_mode.set(VideoViewMode::Grid),
                        LayoutGrid { size: "14px" }
                    }
                    button {
                        r#type: "button",
                        "data-testid": "videos-view-table",
                        aria_label: "Table view",
                        class: if view_mode() == VideoViewMode::Table { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                        onclick: move |_| view_mode.set(VideoViewMode::Table),
                        Table { size: "14px" }
                    }
                    if !filtered.is_empty() {
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            "data-testid": "videos-clear-all",
                            onclick: move |_| clear_recent_library(state, engine),
                            Trash2 { size: "12px" }
                            span { "Clear All" }
                        }
                    }
                }
            }

            if filtered.is_empty() {
                div { class: "vlc-empty-state", "data-testid": "videos-empty-state",
                    p { class: "vlc-media-title", "No videos in your library yet" }
                    p { class: "vlc-media-sub", "Click Open in the top bar or drop video files anywhere to start playing." }
                }
            } else if view_mode() == VideoViewMode::Grid {
                div { class: "vlc-media-grid",
                    for (idx, item) in filtered {
                        div {
                            key: "vid-{item.id}",
                            class: "vlc-media-card",
                            div {
                                class: "vlc-media-thumb vlc-art-{item.id}",
                                onclick: move |_| {
                                    play_item_at(state, engine, idx, None);
                                },
                                if let Some(thumb) = item.resolved_thumbnail() {
                                    img {
                                        class: "vlc-thumb-img",
                                        src: "{thumb}",
                                        alt: "{item.title}",
                                    }
                                }
                                div { class: "vlc-thumb-center-overlay",
                                    span { class: "vlc-resume-play-badge",
                                        Play { size: "15px" }
                                    }
                                }
                                div { class: "vlc-thumb-corner-row",
                                    Badge { variant: BadgeVariant::Primary, "{item.resolution}" }
                                    span { class: "vlc-bidi-ltr vlc-duration-pill", "{format_time(item.duration_secs)}" }
                                }
                            }
                            div { class: "vlc-media-meta",
                                span { class: "vlc-media-title", "{item.title}" }
                                span { class: "vlc-media-sub", "{item.codec} · {item.artist_or_studio}" }
                                div { class: "vlc-card-actions",
                                    button {
                                        class: "vlc-mini-btn vlc-chip-active",
                                        r#type: "button",
                                        onclick: move |_| {
                                            play_item_at(state, engine, idx, None);
                                        },
                                        Play { size: "12px" }
                                        span { "Play" }
                                    }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            if let Some(slot) = state.library.write().get_mut(idx) {
                                                slot.watched = !slot.watched;
                                            }
                                        },
                                        Check { size: "12px" }
                                        span { if item.watched { "Watched" } else { "Mark" } }
                                    }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        aria_label: "Media Info",
                                        onclick: {
                                            let detail = item.clone();
                                            move |_| info_item.set(Some(detail.clone()))
                                        },
                                        Info { size: "12px" }
                                    }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        aria_label: "Remove from library",
                                        title: "Remove from library",
                                        onclick: {
                                            let remove_id = item.id.clone();
                                            move |_| remove_library_item(state, engine, &remove_id)
                                        },
                                        Trash2 { size: "12px" }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "vlc-datagrid-wrap", "data-testid": "videos-datagrid",
                    DataGrid::<MediaItem> {
                        rows,
                        columns,
                        row_id: |r: &MediaItem| r.id.to_string(),
                        selectable: true,
                        virtualize: false,
                        search_text: Some((|r: &MediaItem| format!("{} {} {}", r.title, r.codec, r.resolution)) as fn(&MediaItem) -> String),
                    }
                }
            }

            if let Some(detail) = info_item() {
                div { class: "vlc-modal-backdrop",
                    onclick: move |_| info_item.set(None),
                    div {
                        class: "vlc-modal-card",
                        role: "dialog",
                        "aria-label": "Media Information",
                        onclick: move |evt| evt.stop_propagation(),
                        div { class: "vlc-eq-row",
                            strong { "Media Information" }
                            button {
                                class: "vlc-icon-btn",
                                r#type: "button",
                                aria_label: "Close Media Information",
                                onclick: move |_| info_item.set(None),
                                X { size: "16px" }
                            }
                        }
                        div { class: "vlc-info-grid",
                            span { class: "vlc-media-sub", "Title" }
                            span { "{detail.title}" }
                            span { class: "vlc-media-sub", "Studio" }
                            span { "{detail.artist_or_studio}" }
                            span { class: "vlc-media-sub", "Resolution" }
                            span { "{detail.resolution}" }
                            span { class: "vlc-media-sub", "Codec" }
                            span { "{detail.codec}" }
                            span { class: "vlc-media-sub", "Duration" }
                            span { class: "vlc-bidi-ltr", "{format_time(detail.duration_secs)}" }
                            if let Some(uri) = &detail.source_uri {
                                span { class: "vlc-media-sub", "Source" }
                                span { class: "vlc-mono vlc-bidi-ltr", style: "word-break: break-all;", "{uri}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn VideoTableRowActions(item: MediaItem) -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut info_item = use_context::<Signal<Option<MediaItem>>>();
    let row_id_play = item.id.clone();
    let row_id_watch = item.id.clone();
    let is_watched = item.watched;
    let detail = item;
    rsx! {
        div { style: "display: flex; align-items: center; gap: 4px;",
            button {
                class: "vlc-mini-btn vlc-chip-active",
                r#type: "button",
                onclick: move |_| {
                    if let Some(idx) = state.library.read().iter().position(|m| m.id == row_id_play) {
                        play_item_at(state, engine, idx, None);
                    }
                },
                Play { size: "11px" }
                span { "Play" }
            }
            button {
                class: "vlc-mini-btn",
                r#type: "button",
                onclick: move |_| {
                    if let Some(slot) = state.library.write().iter_mut().find(|m| m.id == row_id_watch) {
                        slot.watched = !slot.watched;
                    }
                },
                Check { size: "11px" }
                span { if is_watched { "Watched" } else { "Mark" } }
            }
            button {
                class: "vlc-mini-btn",
                r#type: "button",
                aria_label: "Media Info",
                onclick: move |_| info_item.set(Some(detail.clone())),
                Info { size: "11px" }
            }
        }
    }
}
