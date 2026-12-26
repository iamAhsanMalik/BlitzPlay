use crate::state::{
    format_time, play_item_at, use_player_state, BookmarkItem, MediaKind, PlaybackEngine,
    RepeatMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::drag_and_drop_list::DragAndDropList;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{
    Bookmark, BookmarkPlus, ChevronDown, ChevronUp, Film, Music, Play, Repeat, Shuffle, Trash2, X,
};

const CHAPTERS: [(&str, u32, u32); 4] = [
    ("Opening Sequence", 0, 135),
    ("Into the Storm", 135, 340),
    ("Dragon's Lair", 340, 670),
    ("Epilogue & Credits", 670, 888),
];

#[component]
pub fn QueueDrawer() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.queue_open)() {
        return rsx! {};
    }

    let mut bookmark_note = use_signal(String::new);
    let items = state.library.read().clone();
    let total_items = items.len();
    let active_idx = (state.active_index)();
    let current = state.current_item();
    let shuffle = (state.queue_shuffle)();
    let repeat = (state.repeat_mode)();
    let pos = (state.position_secs)() as u32;
    let bookmarks = state.bookmarks.read().clone();

    let engine_chapters = engine
        .map(|eng| (eng.state)().chapters.clone())
        .unwrap_or_default();
    let resolved_chapters: Vec<(String, u32, u32)> = if !engine_chapters.is_empty() {
        let dur_total = current.duration_secs.max(1);
        engine_chapters
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let start = ch.start_secs.max(0.0) as u32;
                let end = engine_chapters
                    .get(i + 1)
                    .map(|n| n.start_secs.max(0.0) as u32)
                    .unwrap_or(dur_total)
                    .max(start + 1);
                (ch.title.clone(), start, end)
            })
            .collect()
    } else {
        CHAPTERS
            .iter()
            .map(|(t, s, e)| ((*t).to_string(), *s, *e))
            .collect()
    };

    let active_chapter_idx = resolved_chapters
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (_, start, _))| pos >= *start)
        .map(|(i, _)| i)
        .unwrap_or(0);

    let queue_dnd_items: Vec<Element> = items
        .iter()
        .cloned()
        .enumerate()
        .map(|(idx, item)| {
            let is_active = idx == active_idx;
            let is_video = item.kind == MediaKind::Video;
            let title = item.title.clone();
            let meta = format!("{} · {}", item.resolution, format_time(item.duration_secs));
            let can_move_up = idx > 0;
            let can_move_down = idx + 1 < total_items;
            rsx! {
                div {
                    key: "dnd-q-{item.id}",
                    class: if is_active { "vlc-dnd-queue-row vlc-dnd-queue-active" } else { "vlc-dnd-queue-row" },
                    onclick: move |_| {
                        play_item_at(state, engine, idx, None);
                    },
                    span { class: "vlc-dnd-queue-icon",
                        if is_active {
                            Play { size: "12px" }
                        } else if is_video {
                            Film { size: "13px" }
                        } else {
                            Music { size: "13px" }
                        }
                    }
                    div { class: "vlc-dnd-queue-text",
                        span { class: "vlc-dnd-queue-title", "{title}" }
                        span { class: "vlc-dnd-queue-meta vlc-mono", "{meta}" }
                    }
                    // Accessible click-to-reorder fallback for engines without HTML5 Drag-and-Drop (e.g. Blitz native)
                    div { class: "vlc-dnd-queue-actions",
                        button {
                            class: "vlc-dnd-move-btn",
                            r#type: "button",
                            disabled: !can_move_up,
                            aria_label: "Move item up in queue",
                            title: "Move up",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                if idx > 0 {
                                    let mut lib = state.library.write();
                                    if idx < lib.len() {
                                        lib.swap(idx, idx - 1);
                                        let cur = (state.active_index)();
                                        if cur == idx {
                                            state.active_index.set(idx - 1);
                                        } else if cur == idx - 1 {
                                            state.active_index.set(idx);
                                        }
                                    }
                                }
                            },
                            ChevronUp { size: "12px" }
                        }
                        button {
                            class: "vlc-dnd-move-btn",
                            r#type: "button",
                            disabled: !can_move_down,
                            aria_label: "Move item down in queue",
                            title: "Move down",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let mut lib = state.library.write();
                                if idx + 1 < lib.len() {
                                    lib.swap(idx, idx + 1);
                                    let cur = (state.active_index)();
                                    if cur == idx {
                                        state.active_index.set(idx + 1);
                                    } else if cur == idx + 1 {
                                        state.active_index.set(idx);
                                    }
                                }
                            },
                            ChevronDown { size: "12px" }
                        }
                        if total_items > 1 {
                            button {
                                class: "vlc-dnd-move-btn",
                                r#type: "button",
                                aria_label: "Remove item from queue",
                                title: "Remove",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    let mut lib = state.library.write();
                                    if lib.len() > 1 && idx < lib.len() {
                                        lib.remove(idx);
                                        let new_len = lib.len();
                                        drop(lib);
                                        let cur = (state.active_index)();
                                        if cur > idx || cur >= new_len {
                                            state.active_index.set(cur.saturating_sub(1).min(new_len - 1));
                                        }
                                    }
                                },
                                Trash2 { size: "11px" }
                            }
                        }
                    }
                }
            }
        })
        .collect();

    let mut add_bookmark = move || {
        let now = (state.position_secs)() as u32;
        let custom = (bookmark_note)().trim().to_string();
        let label = if custom.is_empty() {
            format!("Scene at {}", format_time(now))
        } else {
            custom
        };
        state.bookmarks.write().push(BookmarkItem {
            label: label.clone(),
            time_secs: now,
        });
        bookmark_note.set(String::new());
        state.show_osd("Bookmark", format!("{label} ({})", format_time(now)));
    };

    rsx! {
        aside {
            class: "vlc-drawer",
            "data-testid": "vlc-right-drawer",
            aria_label: "Playback Queue, Chapters, and Bookmarks",

            // Clean Drawer Header (title + count + single Close button)
            div { class: "vlc-drawer-head",
                div { class: "vlc-drawer-head-left",
                    strong { class: "vlc-drawer-title", "Playback" }
                    Badge { variant: BadgeVariant::Secondary, "{items.len()}" }
                }
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Close Playback panel",
                    title: "Close panel",
                    onclick: move |_| state.queue_open.set(false),
                    X { size: "15px" }
                }
            }

            Tabs { default_value: "queue".to_string(),
                TabList {
                    TabTrigger { value: "queue".to_string(), index: 0usize, "Queue" }
                    TabTrigger { value: "chapters".to_string(), index: 1usize, "Chapters" }
                    TabTrigger { value: "bookmarks".to_string(), index: 2usize, "Bookmarks" }
                }

                // 1. QUEUE TAB (Now Playing Card + dioxus-ui DragAndDropList)
                TabContent { value: "queue".to_string(), index: 0usize,
                    div { class: "vlc-drawer-pane",
                        // Now Playing Highlight
                        div { class: "vlc-drawer-now-card",
                            span { class: "vlc-drawer-now-eyebrow", "NOW PLAYING" }
                            div { class: "vlc-drawer-now-row",
                                div { class: "vlc-drawer-now-info",
                                    span { class: "vlc-drawer-now-title", "{current.title}" }
                                    span { class: "vlc-drawer-now-sub vlc-mono",
                                        "{format_time(pos)} / {format_time(current.duration_secs)} · {current.resolution}"
                                    }
                                }
                            }
                        }

                        // Compact Queue Controls
                        div { class: "vlc-drawer-toolbar",
                            div { style: "display: flex; gap: 6px; flex-shrink: 0;",
                                button {
                                    r#type: "button",
                                    class: if shuffle { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| state.queue_shuffle.toggle(),
                                    Shuffle { size: "12px" }
                                    span { "Shuffle" }
                                }
                                button {
                                    r#type: "button",
                                    class: if repeat != RepeatMode::Off { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| {
                                        let next = (state.repeat_mode)().next();
                                        state.repeat_mode.set(next);
                                        if let Some(eng) = engine {
                                            eng.cycle_repeat();
                                        }
                                    },
                                    Repeat { size: "12px" }
                                    span { "{repeat.label()}" }
                                }
                            }
                            span { class: "vlc-drawer-hint", "Reorder" }
                        }

                        // Real dioxus-ui DragAndDropList
                        div { class: "vlc-drawer-scroll",
                            DragAndDropList {
                                items: queue_dnd_items,
                                is_removable: false,
                                aria_label: Some("Playback queue items".to_string()),
                            }
                        }
                    }
                }

                // 2. CHAPTERS TAB (Timeline Chapter Cards)
                TabContent { value: "chapters".to_string(), index: 1usize,
                    div { class: "vlc-drawer-pane",
                        div { class: "vlc-drawer-section-head",
                            span { class: "vlc-drawer-section-title", "{current.title}" }
                            Badge { variant: BadgeVariant::Secondary, "Ch. {active_chapter_idx + 1} / {resolved_chapters.len()}" }
                        }
                        div { class: "vlc-drawer-scroll vlc-chapter-list",
                            for (idx, (title, start, end)) in resolved_chapters.into_iter().enumerate() {
                                {
                                    let is_active = idx == active_chapter_idx;
                                    let span_secs = end.saturating_sub(start).max(1);
                                    let pct = if pos >= end {
                                        100.0
                                    } else if pos <= start {
                                        0.0
                                    } else {
                                        ((pos - start) as f64 / span_secs as f64 * 100.0).clamp(0.0, 100.0)
                                    };
                                    rsx! {
                                        button {
                                            key: "ch-{idx}",
                                            r#type: "button",
                                            class: if is_active { "vlc-chapter-card vlc-chapter-card-active" } else { "vlc-chapter-card" },
                                            onclick: move |_| {
                                                let t = f64::from(start);
                                                state.seek(t);
                                                if let Some(eng) = engine { eng.seek(t); }
                                            },
                                            div { class: "vlc-chapter-top",
                                                span { class: "vlc-chapter-num vlc-mono", "{idx + 1:02}" }
                                                div { class: "vlc-chapter-info",
                                                    span { class: "vlc-chapter-title", "{title}" }
                                                    span { class: "vlc-chapter-range vlc-mono",
                                                        "{format_time(start)} – {format_time(end)}"
                                                    }
                                                }
                                                if is_active {
                                                    span { class: "vlc-chapter-live", "Active" }
                                                }
                                            }
                                            div { class: "vlc-chapter-bar",
                                                div { class: "vlc-chapter-bar-fill", style: "width: {pct:.1}%;" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // 3. BOOKMARKS TAB (Inline Add Form + Clean Timestamp Cards)
                TabContent { value: "bookmarks".to_string(), index: 2usize,
                    div { class: "vlc-drawer-pane",
                        div { class: "vlc-bm-composer",
                            input {
                                class: "vlc-bm-input",
                                r#type: "text",
                                placeholder: "Note at {format_time(pos)}...",
                                value: "{bookmark_note}",
                                onfocus: move |_| state.input_focused.set(true),
                                onblur: move |_| state.input_focused.set(false),
                                oninput: move |evt| bookmark_note.set(evt.value()),
                                onkeydown: move |evt| {
                                    if evt.code() == Code::Enter {
                                        evt.prevent_default();
                                        add_bookmark();
                                    }
                                },
                            }
                            button {
                                class: "vlc-btn-accent vlc-bm-add-btn",
                                r#type: "button",
                                "data-testid": "add-bookmark-btn",
                                onclick: move |_| add_bookmark(),
                                BookmarkPlus { size: "13px" }
                                span { "Save" }
                            }
                        }

                        div { class: "vlc-drawer-scroll vlc-bm-list",
                            if bookmarks.is_empty() {
                                div { class: "vlc-bm-empty",
                                    Bookmark { size: "18px" }
                                    span { "No bookmarks yet. Save a timestamp above." }
                                }
                            }
                            for (idx, bm) in bookmarks.into_iter().enumerate() {
                                div { key: "bm-{idx}-{bm.time_secs}", class: "vlc-bm-card",
                                    button {
                                        class: "vlc-bm-jump",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let t = f64::from(bm.time_secs);
                                            state.seek(t);
                                            if let Some(eng) = engine { eng.seek(t); }
                                        },
                                        span { class: "vlc-bm-time vlc-mono", "{format_time(bm.time_secs)}" }
                                        span { class: "vlc-bm-label", "{bm.label}" }
                                    }
                                    button {
                                        class: "vlc-icon-btn vlc-bm-del",
                                        r#type: "button",
                                        aria_label: "Delete bookmark",
                                        onclick: move |_| {
                                            state.bookmarks.write().remove(idx);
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
    }
}
