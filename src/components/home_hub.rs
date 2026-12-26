#[cfg(not(all(feature = "native", not(feature = "desktop"))))]
#[cfg(not(target_arch = "wasm32"))]
use crate::state::open_and_play_paths;
use crate::state::{
    clear_recent_library, format_time, play_item_at, remove_library_item, use_player_state,
    MediaKind, NavSection,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::progress::Progress;
use dioxus_icons::lucide::{Disc3, FolderOpen, Play, Radio, Trash2, Upload, X};
#[cfg(not(all(feature = "native", not(feature = "desktop"))))]
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

const SUPPORTED_FORMATS: [&str; 6] = ["MP4", "MKV", "WEBM", "FLAC", "MP3", "SRT / ASS"];

#[component]
pub fn HomeHub() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let items = state.library.read().clone();
    let notice = state.quick_open_notice.read().clone();

    let videos: Vec<(usize, _)> = items
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, item)| item.kind == MediaKind::Video)
        .collect();

    let audio: Vec<(usize, _)> = items
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, item)| item.kind == MediaKind::Audio)
        .collect();

    rsx! {
        div { class: "vlc-home-hub", "data-testid": "vlc-home-hub",
            if let Some(msg) = notice {
                div { class: "vlc-notice-banner",
                    span { "{msg}" }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Dismiss notice",
                        onclick: move |_| state.quick_open_notice.set(None),
                        "×"
                    }
                }
            }

            if !videos.is_empty() {
            section { class: "vlc-hub-section",
                div { class: "vlc-hub-row-header",
                    h2 { class: "vlc-hub-heading", "Continue Watching" }
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            "data-testid": "home-clear-recent",
                            onclick: move |_| clear_recent_library(state, engine),
                            Trash2 { size: "12px" }
                            span { "Clear Recent" }
                        }
                        button {
                            class: "vlc-link-btn",
                            r#type: "button",
                            onclick: move |_| state.navigate_to(NavSection::Videos),
                            "View all videos"
                        }
                    }
                }
                div { class: "vlc-resume-grid",
                    for (idx, item) in videos {
                        button {
                            key: "resume-{item.id}",
                            class: "vlc-resume-card",
                            r#type: "button",
                            onclick: move |_| {
                                let seek_opt = if item.resume_pct > 0.5 && item.resume_pct < 99.0 {
                                    Some((f64::from(item.duration_secs) * item.resume_pct / 100.0).round())
                                } else {
                                    None
                                };
                                play_item_at(state, engine, idx, seek_opt);
                            },
                            div { class: "vlc-resume-thumb",
                                if let Some(thumb) = item.resolved_thumbnail() {
                                    img {
                                        class: "vlc-thumb-img",
                                        src: "{thumb}",
                                        alt: "{item.title}",
                                    }
                                }
                                button {
                                    class: "vlc-thumb-remove-btn",
                                    r#type: "button",
                                    title: "Remove from recently watched",
                                    aria_label: "Remove item",
                                    onclick: {
                                        let remove_id = item.id.clone();
                                        move |evt| {
                                            evt.stop_propagation();
                                            remove_library_item(state, engine, &remove_id);
                                        }
                                    },
                                    X { size: "12px" }
                                }
                                div { class: "vlc-thumb-center-overlay",
                                    span { class: "vlc-resume-play-badge",
                                        Play { size: "15px" }
                                    }
                                }
                                div { class: "vlc-thumb-corner-row",
                                    Badge { variant: BadgeVariant::Primary, "{item.resolution}" }
                                    span { class: "vlc-bidi-ltr vlc-duration-pill",
                                        "{format_time(item.duration_secs)}"
                                    }
                                }
                            }
                            div { class: "vlc-resume-progress",
                                Progress {
                                    value: Some(item.resume_pct),
                                    max: 100.0,
                                }
                            }
                            div { class: "vlc-media-meta",
                                span { class: "vlc-media-title", "{item.title}" }
                                span { class: "vlc-media-sub", "{item.subtitle} · {item.resume_pct:.0}% watched" }
                            }
                        }
                    }
                }
            }

            }

            if !audio.is_empty() {
            section { class: "vlc-hub-section",
                div { class: "vlc-hub-row-header",
                    h2 { class: "vlc-hub-heading", "Listen Again" }
                    button {
                        class: "vlc-link-btn",
                        r#type: "button",
                        onclick: move |_| state.navigate_to(NavSection::Music),
                        "Open Music Library"
                    }
                }
                div { class: "vlc-album-rail",
                    for (idx, item) in audio {
                        button {
                            key: "album-{item.id}",
                            class: "vlc-album-card",
                            r#type: "button",
                            onclick: move |_| {
                                play_item_at(state, engine, idx, None);
                            },
                            div { class: "vlc-album-art",
                                Disc3 { size: "34px" }
                            }
                            span { class: "vlc-media-title", "{item.title}" }
                            span { class: "vlc-media-sub", "{item.subtitle}" }
                        }
                    }
                }
            }

            }

            div { class: "vlc-hub-bottom-grid vlc-hub-bottom-single",
                div { class: "vlc-dropzone-card vlc-dropzone-enhanced", "data-testid": "quick-open-dropzone",
                    div { class: "vlc-dropzone-badge-icon",
                        Upload { size: "22px" }
                    }
                    div { class: "vlc-dropzone-copy",
                        span { class: "vlc-media-title", "Drop media files or browse locally" }
                        span { class: "vlc-media-sub",
                            if cfg!(all(feature = "native", not(feature = "desktop"))) {
                                "Browse local videos, lossless audio, or external subtitles"
                            } else {
                                "Drag videos, lossless audio, or external subtitles anywhere on the window"
                            }
                        }
                    }
                    div { class: "vlc-dropzone-formats",
                        for fmt in SUPPORTED_FORMATS {
                            span { key: "dzf-{fmt}", class: "vlc-format-pill vlc-mono", "{fmt}" }
                        }
                    }
                    div { class: "vlc-dropzone-actions",
                        {
                            #[cfg(all(feature = "native", not(feature = "desktop")))]
                            {
                                rsx! {
                                    button {
                                        class: "vlc-btn-accent vlc-dropzone-primary-btn",
                                        r#type: "button",
                                        "data-testid": "dropzone-browse-files",
                                        onclick: move |_| crate::components::topbar::open_native_media_dialog(state, engine),
                                        FolderOpen { size: "14px" }
                                        span { "Browse Files" }
                                    }
                                }
                            }
                            #[cfg(not(all(feature = "native", not(feature = "desktop"))))]
                            {
                                rsx! {
                                    label {
                                        class: "vlc-btn-accent vlc-dropzone-primary-btn",
                                        "data-testid": "dropzone-browse-files",
                                        input {
                                            class: "vlc-sr-only-input",
                                            r#type: "file",
                                            multiple: true,
                                            accept: "video/*,audio/*,.mkv,.mp4,.webm,.mov,.avi,.mp3,.flac,.wav,.ogg,.srt,.vtt,.ass",
                                            onchange: move |evt| {
                                                #[cfg(target_arch = "wasm32")]
                                                {
                                                    crate::web_media::ingest_web_files(evt.files(), state, engine);
                                                }
                                                #[cfg(not(target_arch = "wasm32"))]
                                                {
                                                    let paths: Vec<PathBuf> = evt
                                                        .files()
                                                        .into_iter()
                                                        .map(|f| f.path())
                                                        .collect();
                                                    open_and_play_paths(state, engine, paths);
                                                }
                                            },
                                        }
                                        FolderOpen { size: "14px" }
                                        span { "Browse Files" }
                                    }
                                }
                            }
                        }
                        button {
                            class: "vlc-quick-open-btn",
                            r#type: "button",
                            onclick: move |_| state.navigate_to(NavSection::Network),
                            Radio { size: "14px" }
                            span { "Open Network Stream" }
                        }
                    }
                }

            }
        }
    }
}
