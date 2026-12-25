use crate::state::{use_player_state, DownloadJob, DownloadStatus};
use dioxus::prelude::*;
use dioxus_blitzplay::downloader::{
    DownloadQuality, DownloadRequest, DownloadStatus as EngineDownloadStatus,
};
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Check, Download, Folder, LayoutGrid, Link, List, Pause, Play, Plus, Trash2, X,
};
use std::path::PathBuf;

fn map_quality_preset(mode: &str, quality: &str) -> DownloadQuality {
    if mode == "Audio Only" {
        return DownloadQuality::AudioOpus;
    }
    match quality {
        "2160p 4K" => DownloadQuality::P2160,
        "1080p60" => DownloadQuality::P1080,
        "720p" => DownloadQuality::P720,
        "FLAC 24-bit" => DownloadQuality::AudioOpus,
        _ => DownloadQuality::Best,
    }
}

fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.0} KB", b / 1024.0)
    }
}

#[component]
pub fn DownloadsView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut url_input = use_signal(String::new);
    let mut format = use_signal(|| "Video + Audio");
    let mut quality = use_signal(|| "2160p 4K");
    let mut container = use_signal(|| "MKV");
    let mut embed_subs = use_signal(|| true);
    let mut filter_tab = use_signal(|| "all");
    let mut grid_mode = use_signal(|| true);

    let jobs = state.downloads.read().clone();
    let engine_tasks = engine
        .map(|eng| eng.downloads.read().clone())
        .unwrap_or_default();

    let engine_active = engine_tasks
        .iter()
        .filter(|t| {
            matches!(
                t.status,
                EngineDownloadStatus::Queued
                    | EngineDownloadStatus::FetchingMetadata
                    | EngineDownloadStatus::Downloading
                    | EngineDownloadStatus::PostProcessing
            )
        })
        .count();
    let engine_completed = engine_tasks
        .iter()
        .filter(|t| t.status == EngineDownloadStatus::Completed)
        .count();

    let active_count = jobs
        .iter()
        .filter(|j| {
            matches!(
                j.status,
                DownloadStatus::Downloading | DownloadStatus::Queued
            )
        })
        .count()
        + engine_active;
    let completed_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Completed)
        .count()
        + engine_completed;
    let current = state.current_item();
    let save_dir = state.settings.read().record_dir.clone();

    let filtered_jobs: Vec<(usize, DownloadJob)> = jobs
        .into_iter()
        .enumerate()
        .filter(|(_, job)| match (filter_tab)() {
            "active" => matches!(
                job.status,
                DownloadStatus::Downloading | DownloadStatus::Paused | DownloadStatus::Queued
            ),
            "completed" => job.status == DownloadStatus::Completed,
            _ => true,
        })
        .collect();

    rsx! {
        div { class: "vlc-dl-view", "data-testid": "downloads-view",
            // Hero URL & yt-dlp Options Card
            section { class: "vlc-dl-composer",
                div { class: "vlc-dl-composer-head",
                    div {
                        h2 { class: "vlc-dl-heading", "Media Downloader" }
                        p { class: "vlc-dl-sub", "Paste a YouTube, Vimeo, HLS (.m3u8), or direct stream URL — powered by blitzplay-dl (yt-dlp & ffmpeg)." }
                    }
                    button {
                        class: "vlc-btn-secondary",
                        r#type: "button",
                        "data-testid": "dl-current-media-btn",
                        onclick: move |_| {
                            let id = format!("dl-cur-{}", state.downloads.read().len() + 1);
                            state.downloads.write().insert(
                                0,
                                DownloadJob {
                                    id,
                                    title: format!("{} ({})", current.title, current.resolution),
                                    url: format!("vlc://now-playing/{}", current.id),
                                    format: (format)().to_string(),
                                    quality: current.resolution.to_string(),
                                    container: (container)().to_string(),
                                    size_label: "0 MB / 1.12 GB".to_string(),
                                    speed_label: "14.2 MB/s".to_string(),
                                    eta_label: "01:18".to_string(),
                                    progress_pct: 12.0,
                                    embed_subs: (embed_subs)(),
                                    status: DownloadStatus::Downloading,
                                },
                            );
                            state.show_osd("Download", format!("Queued {}", current.title));
                        },
                        Download { size: "13px" }
                        span { "Download Current ({current.title})" }
                    }
                }

                // URL Input Row
                div { class: "vlc-dl-input-row",
                    div { class: "vlc-dl-url-box",
                        Link { size: "15px" }
                        input {
                            class: "vlc-dl-url-input",
                            r#type: "text",
                            "data-testid": "dl-url-input",
                            placeholder: "https://youtube.com/watch?v=... or .m3u8 / direct media URL",
                            value: "{url_input}",
                            oninput: move |evt| url_input.set(evt.value()),
                        }
                    }
                    button {
                        class: "vlc-btn-accent vlc-dl-start-btn",
                        r#type: "button",
                        "data-testid": "dl-add-btn",
                        onclick: move |_| {
                            let raw = (url_input)().trim().to_string();
                            let url = if raw.is_empty() {
                                "https://youtube.com/watch?v=dQw4w9WgXcQ".to_string()
                            } else {
                                raw
                            };

                            if let Some(eng) = engine.filter(|_| !cfg!(target_arch = "wasm32")) {
                                let out_dir = PathBuf::from(state.settings.read().record_dir.clone());
                                eng.start_download(DownloadRequest {
                                    url: url.clone(),
                                    output_dir: out_dir,
                                    quality: map_quality_preset((format)(), (quality)()),
                                    embed_subtitles: (embed_subs)(),
                                    embed_thumbnail: true,
                                    subtitle_langs: None,
                                });
                                url_input.set(String::new());
                                state.show_osd("yt-dlp", "Live download started via blitzplay-dl");
                            } else {
                                let derived_title = url
                                    .rsplit('/')
                                    .next()
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or("Network Stream")
                                    .to_string();
                                let id = format!("dl-{}", state.downloads.read().len() + 1);
                                state.downloads.write().insert(
                                    0,
                                    DownloadJob {
                                        id,
                                        title: format!("Stream · {derived_title}"),
                                        url,
                                        format: (format)().to_string(),
                                        quality: (quality)().to_string(),
                                        container: (container)().to_string(),
                                        size_label: "42 MB / 640 MB".to_string(),
                                        speed_label: "16.5 MB/s".to_string(),
                                        eta_label: "00:38".to_string(),
                                        progress_pct: 8.0,
                                        embed_subs: (embed_subs)(),
                                        status: DownloadStatus::Downloading,
                                    },
                                );
                                url_input.set(String::new());
                                state.show_osd("yt-dlp", "Download added to queue");
                            }
                        },
                        Plus { size: "14px" }
                        span { "Download" }
                    }
                }

                // Options Bar: Format, Quality, Container, Subtitles, Output Folder
                div { class: "vlc-dl-options",
                    div { class: "vlc-dl-opt-group",
                        span { class: "vlc-dl-opt-label", "Mode" }
                        for opt in ["Video + Audio", "Audio Only", "Subtitles Only"] {
                            button {
                                key: "dlf-{opt}",
                                class: if (format)() == opt { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                r#type: "button",
                                onclick: move |_| format.set(opt),
                                "{opt}"
                            }
                        }
                    }
                    div { class: "vlc-dl-opt-group",
                        span { class: "vlc-dl-opt-label", "Quality" }
                        for q in ["2160p 4K", "1080p60", "720p", "FLAC 24-bit"] {
                            button {
                                key: "dlq-{q}",
                                class: if (quality)() == q { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                r#type: "button",
                                onclick: move |_| quality.set(q),
                                "{q}"
                            }
                        }
                    }
                    div { class: "vlc-dl-opt-group",
                        span { class: "vlc-dl-opt-label", "Container" }
                        for c in ["MKV", "MP4", "WEBM", "FLAC"] {
                            button {
                                key: "dlc-{c}",
                                class: if (container)() == c { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                r#type: "button",
                                onclick: move |_| container.set(c),
                                "{c}"
                            }
                        }
                    }
                    div { class: "vlc-dl-opt-group",
                        button {
                            class: if (embed_subs)() { "vlc-chip-btn vlc-chip-btn-active" } else { "vlc-chip-btn" },
                            r#type: "button",
                            onclick: move |_| embed_subs.toggle(),
                            if (embed_subs)() { "✓ Embed Subtitles & Chapters" } else { "Embed Subtitles & Chapters" }
                        }
                        span { class: "vlc-dl-folder-pill vlc-mono",
                            Folder { size: "12px" }
                            span { "{save_dir}" }
                        }
                    }
                }
            }

            // Transfers Header & Filter Tabs
            div { class: "vlc-lib-toolbar",
                div { class: "vlc-lib-pills",
                    button {
                        class: if (filter_tab)() == "all" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                        r#type: "button",
                        onclick: move |_| filter_tab.set("all"),
                        "All ({active_count + completed_count})"
                    }
                    button {
                        class: if (filter_tab)() == "active" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                        r#type: "button",
                        onclick: move |_| filter_tab.set("active"),
                        "Active ({active_count})"
                    }
                    button {
                        class: if (filter_tab)() == "completed" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                        r#type: "button",
                        onclick: move |_| filter_tab.set("completed"),
                        "Completed ({completed_count})"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 6px;",
                    button {
                        class: if (grid_mode)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                        r#type: "button",
                        title: "Grid view",
                        aria_label: "Grid view",
                        onclick: move |_| grid_mode.set(true),
                        LayoutGrid { size: "14px" }
                    }
                    button {
                        class: if !(grid_mode)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                        r#type: "button",
                        title: "List view",
                        aria_label: "List view",
                        onclick: move |_| grid_mode.set(false),
                        List { size: "14px" }
                    }
                    if completed_count > 0 {
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            onclick: move |_| {
                                state.downloads.write().retain(|j| j.status != DownloadStatus::Completed);
                                if let Some(eng) = engine {
                                    eng.clear_completed_downloads();
                                }
                            },
                            Trash2 { size: "12px" }
                            span { "Clear Completed" }
                        }
                    }
                }
            }

            // Transfers Queue List (Live blitzplay-dl tasks + sample items)
            div { class: if (grid_mode)() { "vlc-dl-grid" } else { "vlc-dl-list" },
                for task in engine_tasks {
                    {
                        let task_id_cancel = task.id.clone();
                        let task_id_remove = task.id.clone();
                        let pct = task.progress.percent.clamp(0.0, 100.0);
                        let dl_size = format_bytes(task.progress.downloaded_bytes);
                        let speed = task
                            .progress
                            .speed_bytes_per_sec
                            .map(|s| format!("{}/s", format_bytes(s as u64)))
                            .unwrap_or_else(|| "--".to_string());
                        let eta = task
                            .progress
                            .eta_secs
                            .map(|s| format!("{:02}:{:02}", s / 60, s % 60))
                            .unwrap_or_else(|| "--:--".to_string());
                        let status_label = format!("{:?}", task.status);
                        let is_done = task.status == EngineDownloadStatus::Completed;
                        let is_active = matches!(
                            task.status,
                            EngineDownloadStatus::Queued
                                | EngineDownloadStatus::FetchingMetadata
                                | EngineDownloadStatus::Downloading
                                | EngineDownloadStatus::PostProcessing
                        );
                        rsx! {
                            div { key: "eng-{task.id}", class: "vlc-dl-card",
                                div { class: "vlc-dl-card-top",
                                    div { class: "vlc-dl-card-info",
                                        div { class: "vlc-dl-card-title-row",
                                            span { class: "vlc-dl-title", "{task.title}" }
                                            span {
                                                class: if is_done {
                                                    "vlc-dl-status vlc-dl-status-done"
                                                } else if is_active {
                                                    "vlc-dl-status vlc-dl-status-active"
                                                } else {
                                                    "vlc-dl-status"
                                                },
                                                "{status_label}"
                                            }
                                        }
                                        div { class: "vlc-dl-meta vlc-mono",
                                            "{task.quality.as_key()} · {task.url}"
                                            if let Some(err) = &task.error {
                                                " · {err}"
                                            }
                                        }
                                    }
                                    div { class: "vlc-dl-card-actions",
                                        if is_active {
                                            button {
                                                class: "vlc-chip-btn",
                                                r#type: "button",
                                                aria_label: "Cancel download",
                                                onclick: move |_| {
                                                    if let Some(eng) = engine {
                                                        eng.cancel_download(&task_id_cancel);
                                                    }
                                                },
                                                X { size: "12px" }
                                                span { "Cancel" }
                                            }
                                        }
                                        button {
                                            class: "vlc-icon-btn",
                                            r#type: "button",
                                            aria_label: "Remove download",
                                            onclick: move |_| {
                                                if let Some(eng) = engine {
                                                    eng.remove_download(&task_id_remove);
                                                }
                                            },
                                            Trash2 { size: "13px" }
                                        }
                                    }
                                }
                                div { class: "vlc-dl-prog-row",
                                    div { class: "vlc-dl-prog-track",
                                        div {
                                            class: if is_done { "vlc-dl-prog-fill vlc-dl-prog-done" } else { "vlc-dl-prog-fill" },
                                            style: "width: {pct:.0}%;",
                                        }
                                    }
                                    span { class: "vlc-mono vlc-dl-stats",
                                        "{pct:.0}% · {dl_size} · {speed} · ETA {eta}"
                                    }
                                }
                            }
                        }
                    }
                }

                for (idx, job) in filtered_jobs {
                    div { key: "{job.id}", class: "vlc-dl-card",
                        div { class: "vlc-dl-card-top",
                            div { class: "vlc-dl-card-info",
                                div { class: "vlc-dl-card-title-row",
                                    span { class: "vlc-dl-title", "{job.title}" }
                                    span {
                                        class: match job.status {
                                            DownloadStatus::Downloading => "vlc-dl-status vlc-dl-status-active",
                                            DownloadStatus::Completed => "vlc-dl-status vlc-dl-status-done",
                                            _ => "vlc-dl-status",
                                        },
                                        "{job.status.label()}"
                                    }
                                }
                                div { class: "vlc-dl-meta vlc-mono",
                                    "{job.quality} · {job.container} · {job.format}"
                                    if job.embed_subs { " · Subs" }
                                    " · {job.url}"
                                }
                            }
                            div { class: "vlc-dl-card-actions",
                                if job.status == DownloadStatus::Completed {
                                    button {
                                        class: "vlc-btn-secondary",
                                        r#type: "button",
                                        onclick: move |_| {
                                            state.is_playing.set(true);
                                            state.stage_visible.set(true);
                                            state.show_osd("Play", job.title.clone());
                                        },
                                        Play { size: "12px" }
                                        span { "Play" }
                                    }
                                } else {
                                    button {
                                        class: "vlc-chip-btn",
                                        r#type: "button",
                                        aria_label: "Pause or Resume download",
                                        onclick: move |_| {
                                            let mut list = state.downloads.write();
                                            if let Some(j) = list.get_mut(idx) {
                                                if j.status == DownloadStatus::Downloading {
                                                    j.status = DownloadStatus::Paused;
                                                    j.speed_label = "Paused".to_string();
                                                } else {
                                                    j.status = DownloadStatus::Downloading;
                                                    j.speed_label = "18.4 MB/s".to_string();
                                                }
                                            }
                                        },
                                        if job.status == DownloadStatus::Downloading {
                                            Pause { size: "12px" }
                                            span { "Pause" }
                                        } else {
                                            Play { size: "12px" }
                                            span { "Resume" }
                                        }
                                    }
                                    button {
                                        class: "vlc-chip-btn",
                                        r#type: "button",
                                        title: "Simulate completion",
                                        onclick: move |_| {
                                            let mut list = state.downloads.write();
                                            if let Some(j) = list.get_mut(idx) {
                                                j.status = DownloadStatus::Completed;
                                                j.progress_pct = 100.0;
                                                j.speed_label = "Done".to_string();
                                                j.eta_label = "00:00".to_string();
                                            }
                                        },
                                        Check { size: "12px" }
                                    }
                                }
                                button {
                                    class: "vlc-icon-btn",
                                    r#type: "button",
                                    aria_label: "Remove download",
                                    onclick: move |_| {
                                        state.downloads.write().remove(idx);
                                    },
                                    Trash2 { size: "13px" }
                                }
                            }
                        }

                        div { class: "vlc-dl-prog-row",
                            div { class: "vlc-dl-prog-track",
                                div {
                                    class: if job.status == DownloadStatus::Completed { "vlc-dl-prog-fill vlc-dl-prog-done" } else { "vlc-dl-prog-fill" },
                                    style: "width: {job.progress_pct:.0}%;",
                                }
                            }
                            span { class: "vlc-mono vlc-dl-stats",
                                "{job.progress_pct:.0}% · {job.size_label} · {job.speed_label} · ETA {job.eta_label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
