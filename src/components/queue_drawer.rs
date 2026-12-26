use crate::state::{
    format_time, play_item_at, use_player_state, BookmarkItem, MediaKind, PlaybackEngine,
    RepeatMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{
    ArrowUpDown, Bookmark, BookmarkPlus, ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Film,
    ListMusic, Music, Play, Repeat, Search, Shuffle, Sparkles, Trash2, X,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum QueueSort {
    Custom,
    Title,
    Duration,
}

#[component]
pub fn QueueDrawer() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.queue_open)() {
        return rsx! {};
    }

    let mut bookmark_note = use_signal(String::new);
    let mut queue_query = use_signal(String::new);
    let mut sort_mode = use_signal(|| QueueSort::Custom);
    let mut auto_markers = use_signal(|| false);

    let items = state.library.read().clone();
    let total_items = items.len();
    let total_duration_secs: u32 = items.iter().map(|i| i.duration_secs).sum();
    let active_idx = (state.active_index)();
    let current = state.current_item();
    let has_real_media = !items.is_empty() && current.id != "empty";
    let shuffle = (state.queue_shuffle)();
    let repeat = (state.repeat_mode)();
    let pos = (state.position_secs)() as u32;

    let mut sorted_bookmarks: Vec<(usize, BookmarkItem)> =
        state.bookmarks.read().iter().cloned().enumerate().collect();
    sorted_bookmarks.sort_by_key(|(_, bm)| bm.time_secs);

    let engine_chapters = engine
        .map(|eng| (eng.state)().chapters.clone())
        .unwrap_or_default();

    let resolved_chapters: Vec<(String, u32, u32)> = if !has_real_media {
        Vec::new()
    } else if !engine_chapters.is_empty() {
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
    } else if (auto_markers)() && current.duration_secs >= 60 {
        let dur = current.duration_secs;
        let segments: u32 = if dur >= 3600 {
            10
        } else if dur >= 1200 {
            8
        } else if dur >= 300 {
            6
        } else {
            4
        };
        let step = (dur / segments).max(1);
        (0..segments)
            .map(|i| {
                let start = i * step;
                let end = if i + 1 == segments {
                    dur
                } else {
                    ((i + 1) * step).min(dur)
                };
                (format!("Scene {:02}", i + 1), start, end.max(start + 1))
            })
            .collect()
    } else {
        Vec::new()
    };

    let active_chapter_idx = resolved_chapters
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (_, start, _))| pos >= *start)
        .map(|(i, _)| i)
        .unwrap_or(0);

    let prev_chapter_start = if active_chapter_idx > 0 {
        resolved_chapters
            .get(active_chapter_idx - 1)
            .map(|(_, s, _)| *s)
    } else {
        None
    };
    let next_chapter_start = resolved_chapters
        .get(active_chapter_idx + 1)
        .map(|(_, s, _)| *s);

    let prev_bm_time = sorted_bookmarks
        .iter()
        .rev()
        .find(|(_, bm)| bm.time_secs + 2 < pos)
        .map(|(_, bm)| bm.time_secs);
    let next_bm_time = sorted_bookmarks
        .iter()
        .find(|(_, bm)| bm.time_secs > pos + 2)
        .map(|(_, bm)| bm.time_secs);

    let q_lower = (queue_query)().trim().to_ascii_lowercase();
    let filtered_queue: Vec<(usize, crate::state::MediaItem)> = items
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, item)| {
            q_lower.is_empty()
                || item.title.to_ascii_lowercase().contains(&q_lower)
                || item.resolution.to_ascii_lowercase().contains(&q_lower)
                || item.codec.to_ascii_lowercase().contains(&q_lower)
        })
        .collect();

    let mut add_bookmark = move || {
        if !has_real_media {
            state.show_osd("Bookmark", "Open a video or audio file first");
            return;
        }
        let now = (state.position_secs)() as u32;
        let custom = (bookmark_note)().trim().to_string();
        let cur_title = state.current_item().title;
        let label = if custom.is_empty() {
            format!("{cur_title} @ {}", format_time(now))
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

            div { class: "vlc-drawer-head",
                div { class: "vlc-drawer-head-left",
                    strong { class: "vlc-drawer-title", "Playlist & Nav" }
                    Badge { variant: BadgeVariant::Secondary, "{total_items}" }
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
                    TabTrigger { value: "queue".to_string(), index: 0usize, "Queue ({total_items})" }
                    TabTrigger { value: "chapters".to_string(), index: 1usize, "Chapters" }
                    TabTrigger { value: "bookmarks".to_string(), index: 2usize, "Bookmarks ({sorted_bookmarks.len()})" }
                }

                // 1. POTPLAYER-STYLE QUEUE / PLAYLIST TAB
                TabContent { value: "queue".to_string(), index: 0usize,
                    div { class: "vlc-drawer-pane",
                        div { class: "vlc-pot-search",
                            Search { size: "13px" }
                            input {
                                class: "vlc-pot-search-input",
                                r#type: "text",
                                placeholder: "Filter playlist...",
                                value: "{queue_query}",
                                onfocus: move |_| state.input_focused.set(true),
                                onblur: move |_| state.input_focused.set(false),
                                oninput: move |evt| queue_query.set(evt.value()),
                            }
                            if !(queue_query)().is_empty() {
                                button {
                                    class: "vlc-dnd-move-btn",
                                    r#type: "button",
                                    aria_label: "Clear search",
                                    onclick: move |_| queue_query.set(String::new()),
                                    X { size: "11px" }
                                }
                            }
                        }

                        div { class: "vlc-drawer-toolbar",
                            div { style: "display: flex; gap: 4px; flex-wrap: wrap;",
                                button {
                                    r#type: "button",
                                    class: if shuffle { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    title: "Shuffle playback",
                                    onclick: move |_| state.queue_shuffle.toggle(),
                                    Shuffle { size: "11px" }
                                    span { "Shuffle" }
                                }
                                button {
                                    r#type: "button",
                                    class: if repeat != RepeatMode::Off { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    title: "Cycle repeat mode",
                                    onclick: move |_| {
                                        let next = (state.repeat_mode)().next();
                                        state.repeat_mode.set(next);
                                        if let Some(eng) = engine {
                                            eng.cycle_repeat();
                                        }
                                    },
                                    Repeat { size: "11px" }
                                    span { "{repeat.label()}" }
                                }
                                button {
                                    r#type: "button",
                                    class: if (sort_mode)() != QueueSort::Custom { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    title: "Sort playlist by title or duration",
                                    onclick: move |_| {
                                        let next = match (sort_mode)() {
                                            QueueSort::Custom => QueueSort::Title,
                                            QueueSort::Title => QueueSort::Duration,
                                            QueueSort::Duration => QueueSort::Title,
                                        };
                                        sort_mode.set(next);
                                        let active_id = state.current_item().id.clone();
                                        {
                                            let mut lib = state.library.write();
                                            match next {
                                                QueueSort::Title => lib.sort_by_key(|a| a.title.to_lowercase()),
                                                QueueSort::Duration => lib.sort_by_key(|a| std::cmp::Reverse(a.duration_secs)),
                                                QueueSort::Custom => {}
                                            }
                                            if let Some(new_idx) = lib.iter().position(|x| x.id == active_id) {
                                                state.active_index.set(new_idx);
                                            }
                                        }
                                        state.show_osd(
                                            "Queue",
                                            match next {
                                                QueueSort::Title => "Sorted A–Z",
                                                QueueSort::Duration => "Sorted by duration",
                                                QueueSort::Custom => "Custom order",
                                            },
                                        );
                                    },
                                    ArrowUpDown { size: "11px" }
                                    span {
                                        match (sort_mode)() {
                                            QueueSort::Title => "A–Z",
                                            QueueSort::Duration => "Length",
                                            QueueSort::Custom => "Sort",
                                        }
                                    }
                                }
                            }
                            if total_items > 0 {
                                button {
                                    r#type: "button",
                                    class: "vlc-mini-btn",
                                    title: "Clear playlist",
                                    onclick: move |_| {
                                        state.library.write().clear();
                                        state.active_index.set(0);
                                        state.is_playing.set(false);
                                        state.position_secs.set(0.0);
                                        state.stage_visible.set(false);
                                        if let Some(eng) = engine {
                                            eng.pause();
                                        }
                                        state.show_osd("Queue", "Playlist cleared");
                                    },
                                    Trash2 { size: "11px" }
                                    span { "Clear" }
                                }
                            }
                        }

                        div { class: "vlc-drawer-scroll vlc-pot-list",
                            if total_items == 0 {
                                div { class: "vlc-bm-empty",
                                    ListMusic { size: "18px" }
                                    span { "Playlist is empty. Open local files or a stream URL to build your queue." }
                                }
                            } else if filtered_queue.is_empty() {
                                div { class: "vlc-bm-empty",
                                    Search { size: "16px" }
                                    span { "No items match \"{(queue_query)()}\"" }
                                }
                            } else {
                                for (idx, item) in filtered_queue {
                                    {
                                        let is_active = idx == active_idx;
                                        let is_video = item.kind == MediaKind::Video;
                                        let can_move_up = idx > 0;
                                        let can_move_down = idx + 1 < total_items;
                                        rsx! {
                                            div {
                                                key: "pot-q-{item.id}-{idx}",
                                                class: if is_active { "vlc-pot-row vlc-pot-row-active" } else { "vlc-pot-row" },
                                                onclick: move |_| {
                                                    play_item_at(state, engine, idx, None);
                                                },
                                                span { class: "vlc-pot-idx vlc-mono",
                                                    if is_active {
                                                        Play { size: "11px" }
                                                    } else {
                                                        "{idx + 1:02}"
                                                    }
                                                }
                                                span { class: "vlc-pot-kind",
                                                    if is_video {
                                                        Film { size: "12px" }
                                                    } else {
                                                        Music { size: "12px" }
                                                    }
                                                }
                                                div { class: "vlc-pot-main",
                                                    span { class: "vlc-pot-title", "{item.title}" }
                                                    span { class: "vlc-pot-meta vlc-mono", "{item.resolution} · {item.codec}" }
                                                }
                                                span { class: "vlc-pot-dur vlc-mono", "{format_time(item.duration_secs)}" }
                                                div { class: "vlc-pot-actions",
                                                    button {
                                                        class: "vlc-dnd-move-btn",
                                                        r#type: "button",
                                                        disabled: !can_move_up,
                                                        aria_label: "Move up",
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
                                                        ChevronUp { size: "11px" }
                                                    }
                                                    button {
                                                        class: "vlc-dnd-move-btn",
                                                        r#type: "button",
                                                        disabled: !can_move_down,
                                                        aria_label: "Move down",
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
                                                        ChevronDown { size: "11px" }
                                                    }
                                                    button {
                                                        class: "vlc-dnd-move-btn",
                                                        r#type: "button",
                                                        aria_label: "Remove from playlist",
                                                        title: "Remove",
                                                        onclick: move |evt| {
                                                            evt.stop_propagation();
                                                            let mut lib = state.library.write();
                                                            if idx < lib.len() {
                                                                lib.remove(idx);
                                                                let new_len = lib.len();
                                                                drop(lib);
                                                                if new_len == 0 {
                                                                    state.active_index.set(0);
                                                                    state.is_playing.set(false);
                                                                    state.position_secs.set(0.0);
                                                                    state.stage_visible.set(false);
                                                                } else {
                                                                    let cur = (state.active_index)();
                                                                    if cur > idx || cur >= new_len {
                                                                        state.active_index.set(cur.saturating_sub(1).min(new_len - 1));
                                                                    }
                                                                }
                                                            }
                                                        },
                                                        Trash2 { size: "11px" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if total_items > 0 {
                            div { class: "vlc-pot-footer vlc-mono",
                                span { "{total_items} items" }
                                span { "Total {format_time(total_duration_secs)}" }
                            }
                        }
                    }
                }

                // 2. POTPLAYER-STYLE CHAPTERS & SCENE MARKERS TAB
                TabContent { value: "chapters".to_string(), index: 1usize,
                    div { class: "vlc-drawer-pane",
                        if !has_real_media {
                            div { class: "vlc-bm-empty",
                                Film { size: "18px" }
                                span { "Open a video to browse embedded MKV/MP4 chapters or scene markers." }
                            }
                        } else if resolved_chapters.is_empty() {
                            div { class: "vlc-bm-empty",
                                Film { size: "18px" }
                                span { "No embedded chapters in \"{current.title}\"." }
                                if current.duration_secs >= 60 {
                                    button {
                                        class: "vlc-btn-secondary",
                                        r#type: "button",
                                        onclick: move |_| auto_markers.set(true),
                                        Sparkles { size: "13px" }
                                        span { "Generate Scene Markers" }
                                    }
                                }
                            }
                        } else {
                            div { class: "vlc-drawer-toolbar",
                                div { style: "display: flex; gap: 4px;",
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        disabled: prev_chapter_start.is_none(),
                                        title: "Previous chapter",
                                        onclick: move |_| {
                                            if let Some(t) = prev_chapter_start {
                                                state.seek(f64::from(t));
                                                if let Some(eng) = engine { eng.seek(f64::from(t)); }
                                            }
                                        },
                                        ChevronLeft { size: "12px" }
                                        span { "Prev" }
                                    }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        disabled: next_chapter_start.is_none(),
                                        title: "Next chapter",
                                        onclick: move |_| {
                                            if let Some(t) = next_chapter_start {
                                                state.seek(f64::from(t));
                                                if let Some(eng) = engine { eng.seek(f64::from(t)); }
                                            }
                                        },
                                        span { "Next" }
                                        ChevronRight { size: "12px" }
                                    }
                                }
                                div { style: "display: flex; align-items: center; gap: 6px;",
                                    Badge { variant: BadgeVariant::Secondary, "{active_chapter_idx + 1} / {resolved_chapters.len()}" }
                                    if engine_chapters.is_empty() && (auto_markers)() {
                                        button {
                                            class: "vlc-mini-btn",
                                            r#type: "button",
                                            onclick: move |_| auto_markers.set(false),
                                            "Clear"
                                        }
                                    }
                                }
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
                                                key: "ch-{idx}-{start}",
                                                r#type: "button",
                                                class: if is_active { "vlc-chapter-card vlc-chapter-card-active" } else { "vlc-chapter-card" },
                                                onclick: move |_| {
                                                    let t = f64::from(start);
                                                    state.seek(t);
                                                    if let Some(eng) = engine { eng.seek(t); }
                                                    state.show_osd("Chapter", format!("{title} ({})", format_time(start)));
                                                },
                                                div { class: "vlc-chapter-top",
                                                    span { class: "vlc-chapter-num vlc-mono", "{idx + 1:02}" }
                                                    div { class: "vlc-chapter-info",
                                                        span { class: "vlc-chapter-title", "{title}" }
                                                        span { class: "vlc-chapter-range vlc-mono",
                                                            "{format_time(start)} – {format_time(end)} ({format_time(span_secs)})"
                                                        }
                                                    }
                                                    if is_active {
                                                        span { class: "vlc-chapter-live", "Now" }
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
                }

                // 3. POTPLAYER-STYLE CHRONOLOGICAL BOOKMARKS TAB
                TabContent { value: "bookmarks".to_string(), index: 2usize,
                    div { class: "vlc-drawer-pane",
                        div { class: "vlc-bm-composer",
                            input {
                                class: "vlc-bm-input",
                                r#type: "text",
                                disabled: !has_real_media,
                                placeholder: if has_real_media {
                                    format!("Bookmark at {}...", format_time(pos))
                                } else {
                                    "Open media to add bookmarks...".to_string()
                                },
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
                                disabled: !has_real_media,
                                "data-testid": "add-bookmark-btn",
                                title: "Add bookmark at current timestamp (P)",
                                onclick: move |_| add_bookmark(),
                                BookmarkPlus { size: "13px" }
                                span { "Add" }
                            }
                        }

                        if !sorted_bookmarks.is_empty() {
                            div { class: "vlc-drawer-toolbar",
                                div { style: "display: flex; gap: 4px;",
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        disabled: prev_bm_time.is_none(),
                                        title: "Jump to previous bookmark",
                                        onclick: move |_| {
                                            if let Some(t) = prev_bm_time {
                                                state.seek(f64::from(t));
                                                if let Some(eng) = engine { eng.seek(f64::from(t)); }
                                            }
                                        },
                                        ChevronLeft { size: "12px" }
                                        span { "Prev" }
                                    }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        disabled: next_bm_time.is_none(),
                                        title: "Jump to next bookmark",
                                        onclick: move |_| {
                                            if let Some(t) = next_bm_time {
                                                state.seek(f64::from(t));
                                                if let Some(eng) = engine { eng.seek(f64::from(t)); }
                                            }
                                        },
                                        span { "Next" }
                                        ChevronRight { size: "12px" }
                                    }
                                }
                                button {
                                    class: "vlc-mini-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        state.bookmarks.write().clear();
                                        state.show_osd("Bookmarks", "All bookmarks cleared");
                                    },
                                    Trash2 { size: "11px" }
                                    span { "Clear" }
                                }
                            }
                        }

                        div { class: "vlc-drawer-scroll vlc-bm-list",
                            if sorted_bookmarks.is_empty() {
                                div { class: "vlc-bm-empty",
                                    Bookmark { size: "18px" }
                                    span { "No bookmarks yet. Press Add (or P) while playing to mark key scenes." }
                                }
                            } else {
                                for (orig_idx, bm) in sorted_bookmarks {
                                    {
                                        let is_here = pos.abs_diff(bm.time_secs) <= 3;
                                        rsx! {
                                            div {
                                                key: "bm-{orig_idx}-{bm.time_secs}",
                                                class: if is_here { "vlc-bm-card vlc-bm-card-active" } else { "vlc-bm-card" },
                                                button {
                                                    class: "vlc-bm-jump",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let t = f64::from(bm.time_secs);
                                                        state.seek(t);
                                                        if let Some(eng) = engine { eng.seek(t); }
                                                        state.show_osd("Bookmark", format!("Jumped to {}", format_time(bm.time_secs)));
                                                    },
                                                    span { class: "vlc-bm-time vlc-mono", "{format_time(bm.time_secs)}" }
                                                    span { class: "vlc-bm-label", "{bm.label}" }
                                                    if is_here {
                                                        span { class: "vlc-chapter-live", "Here" }
                                                    }
                                                }
                                                button {
                                                    class: "vlc-icon-btn vlc-bm-del",
                                                    r#type: "button",
                                                    aria_label: "Delete bookmark",
                                                    onclick: move |_| {
                                                        let mut bms = state.bookmarks.write();
                                                        if orig_idx < bms.len() {
                                                            bms.remove(orig_idx);
                                                        }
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
        }
    }
}
