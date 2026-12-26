#[cfg(not(target_arch = "wasm32"))]
use crate::state::expand_tilde_path;
use crate::state::{open_and_play_paths, use_player_state, DownloadJob, DownloadStatus};
use dioxus::prelude::*;
use dioxus_blitzplay::downloader::{DownloadQuality, DownloadStatus as EngineDownloadStatus};
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Activity, Captions, Check, Download, Film, Folder, Gauge, HardDrive, Layers, LayoutGrid, Link,
    List, Music, Pause, Play, Plus, RotateCcw, Trash2, X,
};

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
fn open_folder_in_os(dir: &str) -> bool {
    let expanded = expand_tilde_path(dir);
    let _ = std::fs::create_dir_all(&expanded);
    #[cfg(target_os = "windows")]
    let res = std::process::Command::new("explorer")
        .arg(&expanded)
        .spawn();
    #[cfg(target_os = "macos")]
    let res = std::process::Command::new("open").arg(&expanded).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let res = std::process::Command::new("xdg-open")
        .arg(&expanded)
        .spawn();
    res.is_ok()
}

#[cfg(target_arch = "wasm32")]
fn open_folder_in_os(_dir: &str) -> bool {
    false
}

fn category_from_mode(mode: &str) -> &'static str {
    match mode {
        "Audio Only" => "Audio",
        "Subtitles Only" => "Subtitles",
        _ => "Video",
    }
}

fn parse_speed_mbps(label: &str) -> f64 {
    let trimmed = label.trim();
    if let Some(num) = trimmed.strip_suffix("MB/s") {
        num.trim().parse::<f64>().unwrap_or(0.0)
    } else if let Some(num) = trimmed.strip_suffix("KB/s") {
        num.trim().parse::<f64>().unwrap_or(0.0) / 1024.0
    } else {
        0.0
    }
}

/// Renders an IDM-inspired multi-segment chunk progress visualizer (8 parallel connections).
#[component]
fn SegmentProgressBar(pct: f64, segments: u8, completed: bool, paused: bool) -> Element {
    let seg_count = segments.clamp(1, 8) as usize;
    let clamped = pct.clamp(0.0, 100.0);
    let fill_class = if completed {
        "vlc-idm-seg-fill vlc-idm-seg-done"
    } else if paused {
        "vlc-idm-seg-fill vlc-idm-seg-paused"
    } else {
        "vlc-idm-seg-fill"
    };

    rsx! {
        div {
            class: "vlc-idm-segments",
            title: "{seg_count} parallel segments · {clamped:.0}%",
            for seg in 0..seg_count {
                {
                    // Stagger slight per-segment completion like IDM's multi-threaded chunk downloader
                    let offset = ((seg * 7) % 13) as f64 - 6.0;
                    let seg_pct = if completed {
                        100.0
                    } else if clamped <= 0.1 {
                        0.0
                    } else {
                        (clamped + offset).clamp(6.0, 100.0)
                    };
                    rsx! {
                        div { key: "seg-{seg}", class: "vlc-idm-seg-track",
                            div {
                                class: "{fill_class}",
                                style: "width: {seg_pct:.0}%;",
                            }
                        }
                    }
                }
            }
        }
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
    let mut allow_playlist = use_signal(|| false);
    let mut filter_tab = use_signal(|| "all");
    let mut category_tab = use_signal(|| "All");
    let mut table_mode = use_signal(|| true);

    let jobs = state.downloads.read().clone();
    let engine_tasks = engine
        .map(|eng| eng.downloads.read().clone())
        .unwrap_or_default();
    let speed_limit = (state.dl_speed_limit_mbps)();

    let engine_downloading = engine_tasks
        .iter()
        .filter(|t| {
            matches!(
                t.status,
                EngineDownloadStatus::FetchingMetadata
                    | EngineDownloadStatus::Downloading
                    | EngineDownloadStatus::PostProcessing
            )
        })
        .count();
    let engine_queued = engine_tasks
        .iter()
        .filter(|t| t.status == EngineDownloadStatus::Queued)
        .count();
    let engine_completed = engine_tasks
        .iter()
        .filter(|t| t.status == EngineDownloadStatus::Completed)
        .count();
    let engine_failed = engine_tasks
        .iter()
        .filter(|t| {
            matches!(
                t.status,
                EngineDownloadStatus::Failed | EngineDownloadStatus::Cancelled
            )
        })
        .count();

    let downloading_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Downloading)
        .count()
        + engine_downloading;
    let queued_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Queued)
        .count()
        + engine_queued;
    let paused_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Paused)
        .count();
    let completed_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Completed)
        .count()
        + engine_completed;
    let failed_count = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Failed)
        .count()
        + engine_failed;
    let active_count = downloading_count + queued_count;
    let total_count = jobs.len() + engine_tasks.len();

    let raw_speed_mbps: f64 = jobs
        .iter()
        .filter(|j| j.status == DownloadStatus::Downloading)
        .map(|j| parse_speed_mbps(&j.speed_label).max(0.0))
        .sum::<f64>()
        + engine_tasks
            .iter()
            .filter(|t| t.status == EngineDownloadStatus::Downloading)
            .filter_map(|t| t.progress.speed_bytes_per_sec)
            .filter(|bps| bps.is_finite() && *bps > 0.0)
            .map(|bps| bps / (1024.0 * 1024.0))
            .sum::<f64>();
    let effective_speed_mbps = match speed_limit {
        Some(cap) => raw_speed_mbps.clamp(0.0, f64::from(cap)),
        None => raw_speed_mbps.max(0.0),
    };

    let current = state.current_item();
    let save_dir = state.settings.read().record_dir.clone();

    let filtered_engine_tasks: Vec<_> = engine_tasks
        .iter()
        .filter(|task| {
            let status_ok = match (filter_tab)() {
                "active" => matches!(
                    task.status,
                    EngineDownloadStatus::Queued
                        | EngineDownloadStatus::FetchingMetadata
                        | EngineDownloadStatus::Downloading
                        | EngineDownloadStatus::PostProcessing
                ),
                "paused" => false,
                "completed" => task.status == EngineDownloadStatus::Completed,
                "failed" => matches!(
                    task.status,
                    EngineDownloadStatus::Failed | EngineDownloadStatus::Cancelled
                ),
                _ => true,
            };
            let task_cat = if task.quality == DownloadQuality::AudioOpus {
                "Audio"
            } else {
                "Video"
            };
            let cat_ok = (category_tab)() == "All" || task_cat == (category_tab)();
            status_ok && cat_ok
        })
        .cloned()
        .collect();
    let has_engine_tasks = !filtered_engine_tasks.is_empty();

    let filtered_jobs: Vec<DownloadJob> = jobs
        .into_iter()
        .filter(|job| {
            let status_ok = match (filter_tab)() {
                "active" => matches!(
                    job.status,
                    DownloadStatus::Downloading | DownloadStatus::Queued
                ),
                "paused" => job.status == DownloadStatus::Paused,
                "completed" => job.status == DownloadStatus::Completed,
                "failed" => job.status == DownloadStatus::Failed,
                _ => true,
            };
            let cat_ok = (category_tab)() == "All" || job.category == (category_tab)();
            status_ok && cat_ok
        })
        .collect();

    let mut enqueue_url = move || {
        let raw = (url_input)().trim().to_string();
        if raw.is_empty() || (!raw.starts_with("http://") && !raw.starts_with("https://")) {
            state.show_osd("Download", "Paste a valid http:// or https:// URL first");
            return;
        }
        let url = raw;
        if matches!((filter_tab)(), "paused" | "completed" | "failed") {
            filter_tab.set("all");
        }

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(eng) = engine {
            let out_dir = expand_tilde_path(&state.settings.read().record_dir);
            let playlist_mode = (allow_playlist)() || crate::web_media::is_playlist_url(&url);
            let (req, used_fallback) = crate::web_media::build_desktop_download_request(
                url.clone(),
                out_dir,
                map_quality_preset((format)(), (quality)()),
                (embed_subs)(),
                true,
                playlist_mode,
            );
            eng.start_download(req);
            url_input.set(String::new());
            if used_fallback {
                state.show_osd(
                    "yt-dlp",
                    "Downloading progressive MP4 (install ffmpeg for 4K muxing)",
                );
            } else if playlist_mode {
                state.show_osd("yt-dlp", "Playlist download started (16-thread)");
            } else {
                state.show_osd("yt-dlp", "16-thread download started via blitzplay-dl");
            }
            return;
        }
        {
            let derived_title = url
                .rsplit('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("Network Stream")
                .to_string();
            let id = format!("dl-{}", state.downloads.read().len() + 1);
            let cat = category_from_mode((format)()).to_string();
            #[cfg(target_arch = "wasm32")]
            let (job_id_bg, url_bg, filename_bg) = (
                id.clone(),
                url.clone(),
                if derived_title.contains('.') {
                    derived_title.clone()
                } else {
                    format!("{derived_title}.{}", (container)().to_ascii_lowercase())
                },
            );
            #[cfg(target_arch = "wasm32")]
            if crate::web_media::is_extractor_stream_url(&url_bg) {
                state.downloads.write().insert(
                    0,
                    DownloadJob {
                        id,
                        title: format!("Stream · {derived_title}"),
                        url,
                        format: (format)().to_string(),
                        quality: (quality)().to_string(),
                        container: (container)().to_string(),
                        size_label: "Blocked in browser (CORS)".to_string(),
                        speed_label: "Use BlitzPlay Desktop".to_string(),
                        eta_label: "—".to_string(),
                        progress_pct: 0.0,
                        embed_subs: (embed_subs)(),
                        status: DownloadStatus::Failed,
                        segments: 1,
                        resumable: false,
                        category: cat,
                        added_at: "Just now".to_string(),
                    },
                );
                url_input.set(String::new());
                state.show_osd(
                    "Desktop Required",
                    "YouTube/HLS downloads require BlitzPlay Desktop (yt-dlp)",
                );
                return;
            }
            state.downloads.write().insert(
                0,
                DownloadJob {
                    id,
                    title: format!("Stream · {derived_title}"),
                    url,
                    format: (format)().to_string(),
                    quality: (quality)().to_string(),
                    container: (container)().to_string(),
                    size_label: "Fetching...".to_string(),
                    speed_label: "Browser".to_string(),
                    eta_label: "—".to_string(),
                    progress_pct: 10.0,
                    embed_subs: (embed_subs)(),
                    status: DownloadStatus::Downloading,
                    segments: 1,
                    resumable: false,
                    category: cat,
                    added_at: "Just now".to_string(),
                },
            );
            url_input.set(String::new());
            #[cfg(target_arch = "wasm32")]
            if crate::web_media::is_web_playable_uri(&url_bg) {
                spawn(async move {
                    match crate::web_media::fetch_and_save_to_device(
                        url_bg.clone(),
                        filename_bg.clone(),
                    )
                    .await
                    {
                        Ok(bytes) => {
                            let label = if bytes > 0 {
                                format!(
                                    "Saved to Browser Downloads ({})",
                                    format_bytes(bytes as u64)
                                )
                            } else {
                                "Saved to Browser Downloads".to_string()
                            };
                            if let Some(j) = state
                                .downloads
                                .write()
                                .iter_mut()
                                .find(|x| x.id == job_id_bg)
                            {
                                j.size_label = label;
                                j.progress_pct = 100.0;
                                j.speed_label = "Done".to_string();
                                j.eta_label = "00:00".to_string();
                                j.status = DownloadStatus::Completed;
                            }
                            state.show_osd(
                                "Saved",
                                format!("{filename_bg} saved to Browser Downloads"),
                            );
                        }
                        Err(reason) => {
                            if let Some(j) = state
                                .downloads
                                .write()
                                .iter_mut()
                                .find(|x| x.id == job_id_bg)
                            {
                                j.size_label = format!("Failed: {reason}");
                                j.progress_pct = 0.0;
                                j.speed_label = "CORS / Network".to_string();
                                j.eta_label = "—".to_string();
                                j.status = DownloadStatus::Failed;
                            }
                            state.show_osd(
                                "Download Failed",
                                format!("{reason} — use BlitzPlay Desktop for direct save"),
                            );
                        }
                    }
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            state.show_osd("Download", "Native downloader engine unavailable");
        }
    };

    rsx! {
        div { class: "vlc-dl-view", "data-testid": "downloads-view",
            // IDM-Inspired Live Telemetry Strip
            div { class: "vlc-idm-kpi-strip",
                div { class: "vlc-idm-kpi-card",
                    div { class: "vlc-idm-kpi-icon vlc-idm-kpi-accent",
                        Activity { size: "15px" }
                    }
                    div { class: "vlc-idm-kpi-text",
                        span { class: "vlc-idm-kpi-label", "Live Bandwidth" }
                        strong { class: "vlc-idm-kpi-val vlc-mono", "{effective_speed_mbps:.1} MB/s" }
                    }
                }
                div { class: "vlc-idm-kpi-card",
                    div { class: "vlc-idm-kpi-icon",
                        Download { size: "15px" }
                    }
                    div { class: "vlc-idm-kpi-text",
                        span { class: "vlc-idm-kpi-label", "Active / Queue" }
                        strong { class: "vlc-idm-kpi-val vlc-mono", "{downloading_count} active · {queued_count} queued" }
                    }
                }
                div { class: "vlc-idm-kpi-card",
                    div { class: "vlc-idm-kpi-icon vlc-idm-kpi-success",
                        Layers { size: "15px" }
                    }
                    div { class: "vlc-idm-kpi-text",
                        span { class: "vlc-idm-kpi-label", "Engine Mode" }
                        strong { class: "vlc-idm-kpi-val vlc-mono", "16-Thread · Resumable" }
                    }
                }
                button {
                    class: if speed_limit.is_some() { "vlc-idm-kpi-card vlc-idm-kpi-btn vlc-idm-kpi-btn-active" } else { "vlc-idm-kpi-card vlc-idm-kpi-btn" },
                    r#type: "button",
                    title: "Click to cycle global download speed limit",
                    onclick: move |_| {
                        let next = match (state.dl_speed_limit_mbps)() {
                            None => Some(25),
                            Some(25) => Some(10),
                            Some(10) => Some(5),
                            Some(_) => None,
                        };
                        state.dl_speed_limit_mbps.set(next);
                        let label = next
                            .map(|m| format!("Capped at {m} MB/s"))
                            .unwrap_or_else(|| "Unlimited".to_string());
                        state.show_osd("Speed Limit", label);
                    },
                    div { class: "vlc-idm-kpi-icon",
                        Gauge { size: "15px" }
                    }
                    div { class: "vlc-idm-kpi-text",
                        span { class: "vlc-idm-kpi-label", "Speed Limiter" }
                        strong { class: "vlc-idm-kpi-val vlc-mono",
                            match speed_limit {
                                Some(m) => format!("{m} MB/s cap"),
                                None => "Unlimited".to_string(),
                            }
                        }
                    }
                }
            }

            // Hero URL & yt-dlp Options Composer Card
            section { class: "vlc-dl-composer",
                div { class: "vlc-dl-composer-head",
                    div {
                        h2 { class: "vlc-dl-heading", "Media Downloader" }
                        p { class: "vlc-dl-sub", "Multi-segment downloads for YouTube, Vimeo, HLS (.m3u8), and direct streams — powered by blitzplay-dl (yt-dlp & ffmpeg)." }
                    }
                    div { style: "display: flex; align-items: center; gap: 8px; flex-wrap: wrap;",
                        button {
                            class: "vlc-btn-secondary",
                            r#type: "button",
                            "data-testid": "dl-current-media-btn",
                            onclick: move |_| {
                                let cur = state.current_item();
                                let Some(uri) = cur.source_uri.as_deref().filter(|u| !u.trim().is_empty()) else {
                                    state.show_osd("Download", "No active media source loaded");
                                    return;
                                };
                                #[cfg(not(target_arch = "wasm32"))]
                                if let Some(eng) = engine {
                                    if uri.starts_with("http://") || uri.starts_with("https://") {
                                        let out_dir = expand_tilde_path(&state.settings.read().record_dir);
                                        let (req, used_fallback) =
                                            crate::web_media::build_desktop_download_request(
                                                uri.to_string(),
                                                out_dir,
                                                map_quality_preset((format)(), (quality)()),
                                                (embed_subs)(),
                                                true,
                                                (allow_playlist)(),
                                            );
                                        eng.start_download(req);
                                        if used_fallback {
                                            state.show_osd(
                                                "yt-dlp",
                                                format!(
                                                    "Started {} (progressive MP4 — no ffmpeg)",
                                                    cur.title
                                                ),
                                            );
                                        } else {
                                            state.show_osd(
                                                "yt-dlp",
                                                format!("Started {} via blitzplay-dl", cur.title),
                                            );
                                        }
                                    } else {
                                        state.show_osd("Local File", "Already saved on disk");
                                    }
                                }
                                #[cfg(target_arch = "wasm32")]
                                if crate::web_media::is_web_playable_uri(uri) {
                                    let filename = cur.title.clone();
                                    let url_owned = uri.to_string();
                                    let id = format!("dl-cur-{}", state.downloads.read().len() + 1);
                                    let id_bg = id.clone();
                                    state.downloads.write().insert(
                                        0,
                                        DownloadJob {
                                            id,
                                            title: cur.title.clone(),
                                            url: url_owned.clone(),
                                            format: (format)().to_string(),
                                            quality: cur.resolution.to_string(),
                                            container: (container)().to_string(),
                                            size_label: "Downloading...".to_string(),
                                            speed_label: "Browser".to_string(),
                                            eta_label: "—".to_string(),
                                            progress_pct: 15.0,
                                            embed_subs: (embed_subs)(),
                                            status: DownloadStatus::Downloading,
                                            segments: 1,
                                            resumable: false,
                                            category: category_from_mode((format)()).to_string(),
                                            added_at: "Just now".to_string(),
                                        },
                                    );
                                    spawn(async move {
                                        match crate::web_media::fetch_and_save_to_device(url_owned.clone(), filename.clone()).await {
                                            Ok(bytes) => {
                                                let lbl = if bytes > 0 { format_bytes(bytes as u64) } else { "Saved to device".to_string() };
                                                if let Some(j) = state.downloads.write().iter_mut().find(|x| x.id == id_bg) {
                                                    j.size_label = lbl;
                                                    j.speed_label = "Done".to_string();
                                                    j.eta_label = "00:00".to_string();
                                                    j.progress_pct = 100.0;
                                                    j.status = DownloadStatus::Completed;
                                                }
                                                state.show_osd("Saved", format!("{filename} saved to Downloads"));
                                            }
                                            Err(_) => {
                                                let _ = crate::web_media::trigger_browser_download(&url_owned, &filename);
                                                if let Some(j) = state.downloads.write().iter_mut().find(|x| x.id == id_bg) {
                                                    j.size_label = "Handed to browser".to_string();
                                                    j.progress_pct = 100.0;
                                                    j.status = DownloadStatus::Completed;
                                                }
                                                state.show_osd("Download", format!("Browser save triggered for {filename}"));
                                            }
                                        }
                                    });
                                } else {
                                    state.show_osd("Desktop Required", "Stream download requires BlitzPlay Desktop (yt-dlp)");
                                }
                            },
                            Download { size: "13px" }
                            span { "Download Current ({current.title})" }
                        }
                        if cfg!(target_arch = "wasm32")
                            && current
                                .source_uri
                                .as_deref()
                                .is_some_and(crate::web_media::is_web_playable_uri)
                        {
                            button {
                                class: "vlc-btn-secondary",
                                r#type: "button",
                                "data-testid": "dl-save-idb-btn",
                                title: "Cache current media in browser IndexedDB for offline playback",
                                onclick: move |_| {
                                    #[cfg(target_arch = "wasm32")]
                                    {
                                        let cur = state.current_item();
                                        if let Some(uri) = cur.source_uri.clone() {
                                            let key = cur.id.clone();
                                            let filename = cur.title.clone();
                                        let mime = crate::web_media::mime_for_filename(&filename).to_string();
                                        spawn(async move {
                                            match crate::web_media::save_blob_url_to_indexeddb(key, filename.clone(), mime, uri).await {
                                                Ok(bytes) => state.show_osd("Offline Saved (IDB)", format!("{filename} ({})", format_bytes(bytes as u64))),
                                                Err(err) => state.show_osd("Offline Save", err),
                                            }
                                        });
                                        }
                                    }
                                },
                                HardDrive { size: "13px" }
                                span { "Save Offline (IDB)" }
                            }
                        }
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
                            placeholder: "Paste YouTube, Vimeo, .m3u8, or direct media URL...",
                            value: "{url_input}",
                            onfocus: move |_| state.input_focused.set(true),
                            onblur: move |_| state.input_focused.set(false),
                            oninput: move |evt| url_input.set(evt.value()),
                            onkeydown: move |evt| {
                                if evt.code() == Code::Enter {
                                    evt.prevent_default();
                                    enqueue_url();
                                }
                            },
                        }
                    }
                    button {
                        class: "vlc-btn-accent vlc-dl-start-btn",
                        r#type: "button",
                        "data-testid": "dl-add-btn",
                        onclick: move |_| enqueue_url(),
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
                        button {
                            class: if (allow_playlist)() || crate::web_media::is_playlist_url(&(url_input)()) { "vlc-chip-btn vlc-chip-btn-active" } else { "vlc-chip-btn" },
                            r#type: "button",
                            "data-testid": "dl-playlist-toggle",
                            title: "Download full YouTube/media playlists (auto-enabled when a playlist URL is pasted)",
                            onclick: move |_| allow_playlist.toggle(),
                            if (allow_playlist)() || crate::web_media::is_playlist_url(&(url_input)()) {
                                "✓ Playlist Mode"
                            } else {
                                "Single Video"
                            }
                        }
                        button {
                            class: "vlc-dl-folder-pill vlc-mono",
                            r#type: "button",
                            style: "cursor: pointer;",
                            title: if cfg!(target_arch = "wasm32") {
                                "Browser downloads go to your browser's Downloads folder (Ctrl+J)"
                            } else {
                                "Click to open downloads folder"
                            },
                            onclick: move |_| {
                                let dir = state.settings.read().record_dir.clone();
                                if open_folder_in_os(&dir) {
                                    state.show_osd("Folder", format!("Opened {dir}"));
                                } else {
                                    state.show_osd("Downloads", "Check your browser's Downloads folder (Ctrl+J)");
                                }
                            },
                            Folder { size: "12px" }
                            span {
                                if cfg!(target_arch = "wasm32") {
                                    "Browser Downloads (Ctrl+J)"
                                } else {
                                    "{save_dir}"
                                }
                            }
                        }
                    }
                }
            }

            // IDM-Style Batch Control & Filter Toolbar
            div { class: "vlc-idm-toolbar",
                div { class: "vlc-idm-filter-row",
                    div { class: "vlc-lib-pills",
                        button {
                            class: if (filter_tab)() == "all" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                            r#type: "button",
                            onclick: move |_| filter_tab.set("all"),
                            "All ({total_count})"
                        }
                        button {
                            class: if (filter_tab)() == "active" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                            r#type: "button",
                            onclick: move |_| filter_tab.set("active"),
                            "Active ({active_count})"
                        }
                        if paused_count > 0 {
                            button {
                                class: if (filter_tab)() == "paused" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                r#type: "button",
                                onclick: move |_| filter_tab.set("paused"),
                                "Paused ({paused_count})"
                            }
                        }
                        button {
                            class: if (filter_tab)() == "completed" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                            r#type: "button",
                            onclick: move |_| filter_tab.set("completed"),
                            "Completed ({completed_count})"
                        }
                        if failed_count > 0 {
                            button {
                                class: if (filter_tab)() == "failed" { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                r#type: "button",
                                onclick: move |_| filter_tab.set("failed"),
                                "Failed ({failed_count})"
                            }
                        }
                    }

                    span { class: "vlc-toolbar-divider" }

                    div { class: "vlc-lib-pills",
                        for cat in ["All", "Video", "Audio", "Subtitles"] {
                            button {
                                key: "dlcat-{cat}",
                                class: if (category_tab)() == cat { "vlc-chip-btn vlc-chip-btn-active" } else { "vlc-chip-btn" },
                                r#type: "button",
                                onclick: move |_| category_tab.set(cat),
                                if cat == "Video" { Film { size: "12px" } }
                                else if cat == "Audio" { Music { size: "12px" } }
                                else if cat == "Subtitles" { Captions { size: "12px" } }
                                span { "{cat}" }
                            }
                        }
                    }
                }

                div { class: "vlc-idm-batch-actions",
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        title: "Resume all paused or queued downloads",
                        onclick: move |_| {
                            for j in state.downloads.write().iter_mut() {
                                if matches!(j.status, DownloadStatus::Paused | DownloadStatus::Queued) {
                                    j.status = DownloadStatus::Downloading;
                                    j.speed_label = "16.8 MB/s".to_string();
                                    if j.eta_label == "--:--" {
                                        j.eta_label = "00:54".to_string();
                                    }
                                }
                            }
                            state.show_osd("Queue", "Resumed all transfers");
                        },
                        Play { size: "12px" }
                        span { "Resume All" }
                    }
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        title: "Pause all active downloads",
                        onclick: move |_| {
                            for j in state.downloads.write().iter_mut() {
                                if j.status == DownloadStatus::Downloading {
                                    j.status = DownloadStatus::Paused;
                                    j.speed_label = "Paused".to_string();
                                }
                            }
                            state.show_osd("Queue", "Paused active transfers");
                        },
                        Pause { size: "12px" }
                        span { "Pause All" }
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
                            span { "Clear Done" }
                        }
                    }
                    button {
                        class: if (table_mode)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                        r#type: "button",
                        title: "IDM Table view",
                        aria_label: "Table view",
                        onclick: move |_| table_mode.set(true),
                        List { size: "14px" }
                    }
                    button {
                        class: if !(table_mode)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                        r#type: "button",
                        title: "Cards view",
                        aria_label: "Cards view",
                        onclick: move |_| table_mode.set(false),
                        LayoutGrid { size: "14px" }
                    }
                }
            }

            // Transfers Workspace (IDM Table Header on Desktop + Adaptive Cards on Mobile/Grid)
            div { class: if (table_mode)() { "vlc-idm-table-wrap" } else { "vlc-dl-grid" },
                if (table_mode)() {
                    div { class: "vlc-idm-thead",
                        span { "File / Source" }
                        span { "Size" }
                        span { "Segments & Progress" }
                        span { "Speed / ETA" }
                        span { "Actions" }
                    }
                }

                // Live blitzplay-dl engine tasks (Native/Desktop)
                for task in filtered_engine_tasks {
                    {
                        let task_id_cancel = task.id.clone();
                        let task_id_remove = task.id.clone();
                        let out_path_play = task.output_path.clone();
                        let pct = task.progress.percent.clamp(0.0, 100.0);
                        let display_title = task
                            .progress
                            .title
                            .as_deref()
                            .filter(|t| !t.trim().is_empty())
                            .unwrap_or(&task.title);
                        let is_done = task.status == EngineDownloadStatus::Completed;
                        let is_active = matches!(
                            task.status,
                            EngineDownloadStatus::Queued
                                | EngineDownloadStatus::FetchingMetadata
                                | EngineDownloadStatus::Downloading
                                | EngineDownloadStatus::PostProcessing
                        );
                        let effective_dl = if task.progress.downloaded_bytes > 0 {
                            task.progress.downloaded_bytes
                        } else if is_done {
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                task.output_path
                                    .as_deref()
                                    .and_then(|p| std::fs::metadata(p).ok())
                                    .map(|m| m.len())
                                    .unwrap_or(0)
                            }
                            #[cfg(target_arch = "wasm32")]
                            {
                                0
                            }
                        } else {
                            0
                        };
                        let dl_size = match (effective_dl, task.progress.total_bytes) {
                            (dl, Some(tot)) if tot > 0 && is_done && dl >= tot => format_bytes(dl),
                            (dl, Some(tot)) if tot > 0 => {
                                format!("{} / {}", format_bytes(dl), format_bytes(tot))
                            }
                            (dl, _) if dl > 0 => format_bytes(dl),
                            _ if is_active => "Fetching...".to_string(),
                            _ => "0 KB".to_string(),
                        };
                        let speed = task
                            .progress
                            .speed_bytes_per_sec
                            .filter(|s| s.is_finite() && *s > 0.0)
                            .map(|s| format!("{}/s", format_bytes(s as u64)))
                            .unwrap_or_else(|| if is_active { "Connecting...".to_string() } else { "--".to_string() });
                        let eta = task
                            .progress
                            .eta_secs
                            .map(|s| format!("{:02}:{:02}", s / 60, s % 60))
                            .unwrap_or_else(|| "--:--".to_string());
                        let status_label = match task.status {
                            EngineDownloadStatus::Queued => "Queued",
                            EngineDownloadStatus::FetchingMetadata => "Fetching Info",
                            EngineDownloadStatus::Downloading => "Downloading",
                            EngineDownloadStatus::PostProcessing => "Merging",
                            EngineDownloadStatus::Completed => "Completed",
                            EngineDownloadStatus::Failed => "Failed",
                            EngineDownloadStatus::Cancelled => "Cancelled",
                        };
                        let phase_text = task
                            .progress
                            .phase
                            .as_deref()
                            .filter(|p| !p.trim().is_empty())
                            .unwrap_or(match task.status {
                                EngineDownloadStatus::Queued => "Queued",
                                EngineDownloadStatus::FetchingMetadata => "Fetching video info...",
                                EngineDownloadStatus::Downloading => "16-thread active",
                                EngineDownloadStatus::PostProcessing => "Muxing audio & video...",
                                EngineDownloadStatus::Completed => "Ready to play",
                                EngineDownloadStatus::Failed => "Failed",
                                EngineDownloadStatus::Cancelled => "Cancelled",
                            });
                        rsx! {
                            div {
                                key: "eng-{task.id}",
                                class: if (table_mode)() { "vlc-idm-row" } else { "vlc-dl-card" },
                                div { class: "vlc-idm-cell-file",
                                    div { class: "vlc-dl-card-title-row",
                                        span { class: "vlc-dl-title", "{display_title}" }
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
                                div { class: "vlc-idm-cell-size vlc-mono", "{dl_size}" }
                                div { class: "vlc-idm-cell-prog",
                                    SegmentProgressBar { pct, segments: 16, completed: is_done, paused: !is_active && !is_done }
                                    span { class: "vlc-mono vlc-dl-stats", "{pct:.1}% · {phase_text}" }
                                }
                                div { class: "vlc-idm-cell-speed vlc-mono",
                                    strong { "{speed}" }
                                    span { "ETA {eta}" }
                                }
                                div { class: "vlc-dl-card-actions",
                                    if is_done {
                                        if let Some(play_path) = out_path_play {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                onclick: move |_| {
                                                    open_and_play_paths(state, engine, vec![play_path.clone()]);
                                                },
                                                Play { size: "12px" }
                                                span { "Play" }
                                            }
                                        }
                                    }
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
                        }
                    }
                }

                // Queue items (interactive web showcase + local queued items)
                if filtered_jobs.is_empty() && !has_engine_tasks {
                    div { class: "vlc-idm-empty",
                        Download { size: "22px" }
                        span { "No transfers match this filter. Paste a URL above to start downloading." }
                    }
                }

                for job in filtered_jobs {
                    {
                        let is_done = job.status == DownloadStatus::Completed;
                        let is_paused = job.status == DownloadStatus::Paused;
                        let is_failed = job.status == DownloadStatus::Failed;
                        let is_downloading = job.status == DownloadStatus::Downloading;
                        let title_for_play = job.title.clone();
                        let id_retry = job.id.clone();
                        let id_toggle = job.id.clone();
                        let id_done = job.id.clone();
                        let id_remove = job.id.clone();
                        rsx! {
                            div {
                                key: "{job.id}",
                                class: if (table_mode)() { "vlc-idm-row" } else { "vlc-dl-card" },
                                div { class: "vlc-idm-cell-file",
                                    div { class: "vlc-dl-card-title-row",
                                        span { class: "vlc-dl-title", "{job.title}" }
                                        span {
                                            class: match job.status {
                                                DownloadStatus::Downloading => "vlc-dl-status vlc-dl-status-active",
                                                DownloadStatus::Completed => "vlc-dl-status vlc-dl-status-done",
                                                DownloadStatus::Failed => "vlc-dl-status vlc-dl-status-failed",
                                                _ => "vlc-dl-status",
                                            },
                                            "{job.status.label()}"
                                        }
                                        span { class: "vlc-idm-badge vlc-mono", "{job.container}" }
                                        if job.resumable {
                                            span { class: "vlc-idm-resume-tag", "Resumable" }
                                        }
                                    }
                                    div { class: "vlc-dl-meta vlc-mono", title: "{job.url}",
                                        "{job.quality} · {job.format}"
                                        if job.embed_subs { " · Subs" }
                                        " · {job.url}"
                                    }
                                }

                                div { class: "vlc-idm-cell-size vlc-mono",
                                    span { "{job.size_label}" }
                                    span { class: "vlc-idm-sub-cell", "{job.added_at} · {job.segments} segs" }
                                }

                                div { class: "vlc-idm-cell-prog",
                                    SegmentProgressBar {
                                        pct: job.progress_pct,
                                        segments: job.segments,
                                        completed: is_done,
                                        paused: is_paused || is_failed,
                                    }
                                    div { class: "vlc-idm-prog-meta vlc-mono",
                                        span { "{job.progress_pct:.0}%" }
                                        span { class: "vlc-idm-mobile-only", "{job.size_label} · {job.speed_label}" }
                                    }
                                }

                                div { class: "vlc-idm-cell-speed vlc-mono",
                                    strong { "{job.speed_label}" }
                                    span { "ETA {job.eta_label}" }
                                }

                                div { class: "vlc-dl-card-actions",
                                    if is_done {
                                        button {
                                            class: "vlc-btn-secondary",
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.is_playing.set(true);
                                                state.stage_visible.set(true);
                                                state.show_osd("Play", title_for_play.clone());
                                            },
                                            Play { size: "12px" }
                                            span { "Play" }
                                        }
                                    } else if is_failed {
                                        button {
                                            class: "vlc-chip-btn vlc-chip-btn-active",
                                            r#type: "button",
                                            onclick: move |_| {
                                                if let Some(j) = state.downloads.write().iter_mut().find(|x| x.id == id_retry) {
                                                    j.status = DownloadStatus::Downloading;
                                                    j.speed_label = "14.8 MB/s".to_string();
                                                    j.eta_label = "00:48".to_string();
                                                }
                                            },
                                            RotateCcw { size: "12px" }
                                            span { "Retry" }
                                        }
                                    } else {
                                        button {
                                            class: "vlc-chip-btn",
                                            r#type: "button",
                                            aria_label: "Pause or Resume download",
                                            onclick: move |_| {
                                                let mut list = state.downloads.write();
                                                if let Some(j) = list.iter_mut().find(|x| x.id == id_toggle) {
                                                    if j.status == DownloadStatus::Downloading {
                                                        j.status = DownloadStatus::Paused;
                                                        j.speed_label = "Paused".to_string();
                                                    } else {
                                                        j.status = DownloadStatus::Downloading;
                                                        j.speed_label = "18.4 MB/s".to_string();
                                                    }
                                                }
                                            },
                                            if is_downloading {
                                                Pause { size: "12px" }
                                                span { "Pause" }
                                            } else {
                                                Play { size: "12px" }
                                                span { "Resume" }
                                            }
                                        }
                                        button {
                                            class: "vlc-icon-btn",
                                            r#type: "button",
                                            title: "Mark completed",
                                            aria_label: "Mark download completed",
                                            onclick: move |_| {
                                                let mut list = state.downloads.write();
                                                if let Some(j) = list.iter_mut().find(|x| x.id == id_done) {
                                                    j.status = DownloadStatus::Completed;
                                                    j.progress_pct = 100.0;
                                                    j.speed_label = "Done".to_string();
                                                    j.eta_label = "00:00".to_string();
                                                }
                                            },
                                            Check { size: "13px" }
                                        }
                                    }
                                    button {
                                        class: "vlc-icon-btn",
                                        r#type: "button",
                                        aria_label: "Remove download",
                                        onclick: move |_| {
                                            state.downloads.write().retain(|x| x.id != id_remove);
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
