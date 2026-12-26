use crate::state::{format_time, play_item_at, use_player_state, MediaKind};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{Bookmark, ChevronRight, Film, Folder, ListPlus, Music, Play};

#[component]
pub fn FoldersView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let current_folder = (state.active_folder)();
    let pinned = state.pinned_folders.read().clone();
    let is_pinned = pinned.contains(&current_folder);
    let library = state.library.read().clone();

    let video_count = library
        .iter()
        .filter(|i| i.kind == MediaKind::Video)
        .count();
    let audio_count = library
        .iter()
        .filter(|i| i.kind == MediaKind::Audio)
        .count();
    let total_count = library.len();
    let folders = [
        (
            "~/Videos",
            format!("{video_count} video file(s)"),
            MediaKind::Video,
        ),
        (
            "~/Music",
            format!("{audio_count} audio track(s)"),
            MediaKind::Audio,
        ),
        (
            "~/Downloads",
            format!("{total_count} loaded media item(s)"),
            MediaKind::Video,
        ),
    ];

    let files: Vec<(usize, _)> = library
        .into_iter()
        .enumerate()
        .filter(|(_, item)| {
            if current_folder.contains("Music") {
                item.kind == MediaKind::Audio
            } else if current_folder.contains("Videos") {
                item.kind == MediaKind::Video
            } else {
                true
            }
        })
        .collect();

    let first_file_idx = files.first().map(|(i, _)| *i);

    rsx! {
        div { class: "vlc-lib-view", "data-testid": "folders-view",
            div { class: "vlc-lib-toolbar",
                div { class: "vlc-breadcrumbs",
                    span { class: "vlc-crumb-root", "~" }
                    for seg in current_folder.trim_start_matches("~/").split('/') {
                        ChevronRight { size: "13px" }
                        span { class: "vlc-crumb-seg", "{seg}" }
                    }
                }
                div { class: "vlc-lib-actions",
                    button {
                        class: if is_pinned { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-chip-btn" },
                        r#type: "button",
                        "data-testid": "pin-folder-btn",
                        onclick: move |_| {
                            let mut pins = state.pinned_folders.write();
                            if let Some(pos) = pins.iter().position(|f| f == &current_folder) {
                                pins.remove(pos);
                            } else {
                                pins.push(current_folder.clone());
                            }
                        },
                        Bookmark { size: "13px" }
                        span { if is_pinned { "Pinned" } else { "Pin folder" } }
                    }
                    button {
                        class: "vlc-btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            if let Some(first_idx) = first_file_idx {
                                play_item_at(state, engine, first_idx, None);
                            }
                        },
                        Play { size: "13px" }
                        span { "Play folder" }
                    }
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        onclick: move |_| state.queue_open.set(true),
                        ListPlus { size: "13px" }
                        span { "Queue all" }
                    }
                }
            }

            // Directory switcher cards
            div { class: "vlc-folder-cards",
                for (path, desc, _) in folders {
                    button {
                        key: "fld-{path}",
                        class: if (state.active_folder)() == path { "vlc-folder-card vlc-folder-card-active" } else { "vlc-folder-card" },
                        r#type: "button",
                        onclick: move |_| state.active_folder.set(path.to_string()),
                        Folder { size: "18px" }
                        div { class: "vlc-folder-card-meta",
                            span { class: "vlc-folder-card-name vlc-mono", "{path}" }
                            span { class: "vlc-folder-card-desc", "{desc}" }
                        }
                    }
                }
            }

            // File rows inside selected folder
            if files.is_empty() {
                div { class: "vlc-empty-banner",
                    Folder { size: "16px" }
                    span { "No media files in this folder yet. Open local files from the top bar or Home to populate it." }
                }
            } else {
            div { class: "vlc-recent-list",
                for (idx, item) in files {
                    div { key: "ff-{item.id}", class: "vlc-recent-row",
                        div { class: "vlc-recent-icon",
                            if item.kind == MediaKind::Video {
                                Film { size: "16px" }
                            } else {
                                Music { size: "16px" }
                            }
                        }
                        div { class: "vlc-recent-meta",
                            div { class: "vlc-recent-title", "{item.title}" }
                            div { class: "vlc-recent-sub", "{item.codec} · {item.resolution}" }
                        }
                        span { class: "vlc-mono vlc-recent-dur", "{format_time(item.duration_secs)}" }
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            onclick: move |_| {
                                play_item_at(state, engine, idx, None);
                            },
                            Play { size: "12px" }
                            span { "Open" }
                        }
                    }
                }
            }
            }
        }
    }
}
