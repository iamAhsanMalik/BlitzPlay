use crate::state::{format_time, use_player_state, MediaKind, NavSection};
use dioxus::prelude::*;
#[cfg(not(all(feature = "native", not(feature = "desktop"))))]
use dioxus_blitzplay::core::MediaSource;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::progress::Progress;
use dioxus_icons::lucide::{Disc3, FolderOpen, Play, Radio, Upload};
#[cfg(not(all(feature = "native", not(feature = "desktop"))))]
use std::path::PathBuf;

const SUPPORTED_FORMATS: [&str; 6] = ["MP4", "MKV", "WEBM", "FLAC", "MP3", "SRT / ASS"];

#[component]
pub fn HomeHub() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let items = state.library.read().clone();
    let is_playing = (state.is_playing)();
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

            section { class: "vlc-hub-section",
                div { class: "vlc-hub-row-header",
                    h2 { class: "vlc-hub-heading", "Continue Watching" }
                    button {
                        class: "vlc-link-btn",
                        r#type: "button",
                        onclick: move |_| state.navigate_to(NavSection::Videos),
                        "View all videos"
                    }
                }
                div { class: "vlc-resume-grid",
                    for (idx, item) in videos {
                        button {
                            key: "resume-{item.id}",
                            class: "vlc-resume-card",
                            r#type: "button",
                            onclick: move |_| {
                                state.active_index.set(idx);
                                let resume_s = (f64::from(item.duration_secs) * item.resume_pct / 100.0).round();
                                state.position_secs.set(resume_s);
                                state.is_playing.set(true);
                                state.stage_visible.set(true);
                                if let Some(eng) = engine {
                                    eng.seek(resume_s);
                                    eng.play();
                                }
                            },
                            div { class: "vlc-resume-thumb",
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
                                state.active_index.set(idx);
                                state.position_secs.set(0.0);
                                state.is_playing.set(true);
                                if let Some(eng) = engine {
                                    eng.play();
                                }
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

            div { class: if is_playing { "vlc-hub-bottom-grid vlc-hub-bottom-single" } else { "vlc-hub-bottom-grid" },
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
                                        onclick: move |_| crate::components::topbar::open_native_media_dialog(state),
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
                                                let files: Vec<String> = evt
                                                    .files()
                                                    .into_iter()
                                                    .map(|f| f.name())
                                                    .collect();
                                                if let (Some(eng), Some(first)) = (engine, files.first()) {
                                                    eng.load(MediaSource::LocalFile(PathBuf::from(first)));
                                                    eng.play();
                                                }
                                                state.ingest_local_files(files);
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

                if !is_playing {
                    div { class: "vlc-easter-egg", "data-testid": "vlc-idle-cat",
                        svg {
                            width: "44",
                            height: "36",
                            view_box: "0 0 22 18",
                            "aria-hidden": "true",
                            rect { x: "3", y: "2", width: "3", height: "3", fill: "currentColor" }
                            rect { x: "16", y: "2", width: "3", height: "3", fill: "currentColor" }
                            rect { x: "3", y: "5", width: "16", height: "10", rx: "2", fill: "currentColor" }
                            rect { x: "7", y: "8", width: "2", height: "2", fill: "#ff7a00" }
                            rect { x: "13", y: "8", width: "2", height: "2", fill: "#ff7a00" }
                            rect { x: "10", y: "11", width: "2", height: "1", fill: "#ff7a00" }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 4px;",
                            span { class: "vlc-media-title", "Ready when you are" }
                            span { class: "vlc-media-sub", "Hit Play or press Ctrl+K to jump straight in" }
                        }
                    }
                }
            }
        }
    }
}
