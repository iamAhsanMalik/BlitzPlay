#[cfg(not(target_arch = "wasm32"))]
use crate::state::expand_tilde_path;
use crate::state::{
    active_subtitle_cue, exit_player_stage, format_time, seek_relative_with_engine,
    set_volume_with_engine, switch_stream_quality, to_engine_aspect, toggle_fullscreen,
    toggle_play_current, use_player_state, AspectMode, MediaKind, StageMode,
};
#[cfg(target_arch = "wasm32")]
use crate::state::{DownloadJob, DownloadStatus};
use dioxus::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use dioxus_blitzplay::downloader::DownloadQuality;
use dioxus_blitzplay::{Player, PlayerContext};

use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{ArrowLeft, Download, Maximize2, Minimize2, X};

/// Isolated caption overlay so `position_secs` ticks never force `VideoStage` (or `<video>`) to re-render.
#[component]
fn StageSubtitleOverlay(has_active_engine_media: bool) -> Element {
    let state = use_player_state();
    if has_active_engine_media {
        return rsx! {};
    }
    let active_sub = state.subtitle_track.read().clone();
    if active_sub == "off" {
        return rsx! {};
    }
    let cues = state.subtitle_cues.read();
    if cues.is_empty() {
        return rsx! {};
    }
    let sub_delay = (state.subtitle_delay_ms)();
    let sub_font = (state.subtitle_font_px)();
    let pos = (state.position_secs)();
    let Some(cue_text) = active_subtitle_cue(&cues, pos, sub_delay) else {
        return rsx! {};
    };
    let cue_owned = cue_text.to_string();
    let is_rtl = cue_owned.chars().any(|c| {
        matches!(
            c as u32,
            0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF
        )
    });

    rsx! {
        div {
            class: "vlc-stage-caption",
            "data-testid": "stage-subtitle-overlay",
            dir: if is_rtl { "rtl" } else { "ltr" },
            style: "font-size: {sub_font}px; white-space: pre-line;",
            "{cue_owned}"
        }
    }
}

#[component]
pub fn VideoStage() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mode = (state.stage_mode)();
    let is_fullscreen = mode == StageMode::Fullscreen;

    let current = state.current_item();
    let vol = (state.volume_pct)();
    let loop_a = (state.loop_a)();
    let loop_b = (state.loop_b)();
    let aspect = (state.aspect_mode)();
    let vfx = (state.video_effects)();
    let vfx_style = format!(
        "filter: {}; transform: {};",
        vfx.css_filter(),
        vfx.css_transform()
    );
    let mut osd_visible = use_signal(|| true);
    let has_active_engine_media = engine.is_some_and(|eng| (eng.state)().source.is_some());
    let web_embed_src = if cfg!(target_arch = "wasm32") {
        current
            .source_uri
            .as_deref()
            .and_then(crate::web_media::web_embed_url)
    } else {
        None
    };
    let web_video_src = if cfg!(target_arch = "wasm32")
        && web_embed_src.is_none()
        && current.kind == MediaKind::Video
    {
        current
            .source_uri
            .as_deref()
            .filter(|u| crate::web_media::is_web_playable_uri(u))
            .map(str::to_string)
    } else {
        None
    };
    let web_video_fit = match aspect {
        AspectMode::Fill => "cover",
        _ => "contain",
    };
    let show_video_backdrop =
        !((has_active_engine_media || web_video_src.is_some() || web_embed_src.is_some())
            && current.kind == MediaKind::Video);

    let stage_class = match mode {
        StageMode::Fullscreen => "vlc-video-stage vlc-video-stage-fullscreen",
        StageMode::MiniPlayer => "vlc-video-stage vlc-video-stage-mini",
        _ => "vlc-video-stage",
    };

    let vol_class = if vol > 150.0 {
        "vlc-vol-badge vlc-vol-danger"
    } else if vol > 100.0 {
        "vlc-vol-badge vlc-vol-boost"
    } else {
        "vlc-vol-badge"
    };

    rsx! {
        section {
            class: "{stage_class}",
            "data-testid": "video-stage",
            "data-stage-mode": mode.as_attr(),
            onpointerenter: move |_| osd_visible.set(true),
            onpointermove: move |_| {
                if !osd_visible() {
                    osd_visible.set(true);
                }
            },
            onpointerleave: move |_| {
                if (state.is_playing)() && state.settings.read().auto_hide_controls {
                    osd_visible.set(false);
                }
            },

            div {
                class: "vlc-video-surface vlc-art-{current.id}",
                "data-testid": "player-video-surface",
                "data-aspect": aspect.as_attr(),
                style: "{vfx_style}",
                onclick: move |_| {
                    if state.settings.read().click_video_to_pause {
                        toggle_play_current(state, engine);
                        state.show_osd("Click", if (state.is_playing)() { "Play" } else { "Pause" });
                    }
                },
                ondoubleclick: move |_| {
                    let entered = toggle_fullscreen(state);
                    state.show_osd("F", if entered { "Fullscreen" } else { "Windowed" });
                },
                onwheel: move |evt| {
                    let action = state.settings.read().scroll_wheel_action.clone();
                    if action == "Disabled" || action == "None" {
                        return;
                    }
                    evt.prevent_default();
                    let dy = evt.delta().strip_units().y;
                    let up = dy < 0.0;
                    if action.starts_with("Seek") {
                        seek_relative_with_engine(state, engine, if up { 5.0 } else { -5.0 });
                    } else if action.starts_with("Speed") {
                        let next = ((state.playback_speed)() + if up { 0.1 } else { -0.1 }).clamp(0.25, 4.0);
                        let rounded = (next * 20.0).round() / 20.0;
                        state.playback_speed.set(rounded);
                        if let Some(eng) = engine {
                            eng.set_speed(rounded);
                        }
                        state.show_osd("Wheel", format!("Speed {rounded:.2}x"));
                    } else {
                        let max_v = f64::from(state.settings.read().max_volume_pct.max(100));
                        let next = ((state.volume_pct)() + if up { 5.0 } else { -5.0 }).clamp(0.0, max_v).round();
                        set_volume_with_engine(state, engine, next);
                        state.show_osd("Wheel", format!("Vol {next:.0}%"));
                    }
                },
                if let Some(embed) = web_embed_src.clone() {
                    div {
                        class: "vlc-embed-wrap",
                        iframe {
                            key: "webembed-{embed}",
                            id: "{crate::web_media::WEB_EMBED_IFRAME_ID}",
                            class: "vlc-web-video",
                            src: "{embed}",
                            title: "{current.title}",
                            allow: "autoplay; encrypted-media; fullscreen; picture-in-picture",
                            allowfullscreen: true,
                            onload: move |_| {
                                crate::web_media::init_yt_bridge();
                            },
                            style: "width: 100%; height: 100%; border: 0; display: block; background: #000;",
                        }
                        div {
                            class: "vlc-embed-shield",
                            "data-testid": "vlc-embed-shield",
                        }
                    }
                } else if let Some(src) = web_video_src.clone() {
                    video {
                        key: "webvid-{src}",
                        id: "{crate::web_media::WEB_VIDEO_ELEMENT_ID}",
                        class: "vlc-web-video",
                        src: "{src}",
                        autoplay: true,
                        playsinline: true,
                        preload: "auto",
                        style: "width: 100%; height: 100%; display: block; background: #000; object-fit: {web_video_fit};",
                        onloadedmetadata: move |_| {
                            #[cfg(target_arch = "wasm32")]
                            {
                                let is_playing = (state.is_playing)();
                                let v = (state.volume_pct)();
                                let sp = (state.playback_speed)();
                                let p = (state.position_secs)();
                                crate::web_media::sync_media_element(
                                    crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                    is_playing,
                                    v,
                                    v <= 0.1,
                                    sp,
                                );
                                // Re-apply active Web Audio DSP if user enabled non-default EQ/Spatializer/Delay
                                let eq_en = (state.eq_enabled)();
                                let preamp = (state.eq_preamp_db)();
                                let mut arr = [0.0_f64; 10];
                                for (slot, b) in arr.iter_mut().zip(state.eq_bands.read().iter()) {
                                    *slot = b.gain_db;
                                }
                                if eq_en && (preamp.abs() > 0.05 || arr.iter().any(|g| g.abs() > 0.05)) {
                                    crate::web_media::apply_web_audio_eq(
                                        crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                        eq_en,
                                        preamp,
                                        &arr,
                                        v,
                                    );
                                }
                                let spat = (state.spatializer)();
                                if spat.enabled {
                                    crate::web_media::apply_web_spatializer(
                                        crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                        true,
                                        spat.size,
                                        spat.width,
                                        spat.wet,
                                    );
                                }
                                let delay_ms = (state.audio_delay_ms)();
                                if delay_ms > 0 {
                                    crate::web_media::apply_web_audio_delay(
                                        crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                        delay_ms,
                                    );
                                }
                                if p > 0.5 {
                                    crate::web_media::seek_media_element(
                                        crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                        p,
                                    );
                                }
                                if let Some((_, real_dur, _)) = crate::web_media::read_media_telemetry(
                                    crate::web_media::WEB_VIDEO_ELEMENT_ID,
                                ) {
                                    if real_dur > 0.5 {
                                        let idx = (state.active_index)();
                                        if let Some(m) = state.library.write().get_mut(idx) {
                                            m.duration_secs = real_dur.round() as u32;
                                        }
                                    }
                                }
                            }
                        },
                    }
                } else if engine.is_some() {
                    Player::VideoSurface { class: "vlc-engine-surface" }
                }
                if show_video_backdrop {
                    div { class: "vlc-video-backdrop-art",
                        span { class: "vlc-video-title-watermark", "{current.title}" }
                        span { class: "vlc-media-sub", "{current.resolution} · {current.codec} · Aspect {aspect.label()}" }
                    }
                }
                {
                    let eng_status = engine.map(|e| (e.state)().status);
                    let is_eng_loading = matches!(
                        eng_status,
                        Some(
                            dioxus_blitzplay::core::PlaybackStatus::Loading
                                | dioxus_blitzplay::core::PlaybackStatus::Buffering
                        )
                    );
                    let custom_loading = (state.stream_loading_status)();
                    if matches!(
                        eng_status,
                        Some(
                            dioxus_blitzplay::core::PlaybackStatus::Playing
                                | dioxus_blitzplay::core::PlaybackStatus::Paused
                                | dioxus_blitzplay::core::PlaybackStatus::Ended
                        )
                    ) && custom_loading.is_some()
                    {
                        state.stream_loading_status.set(None);
                    }
                    let loading_label = if let Some(msg) = custom_loading {
                        Some(msg)
                    } else if matches!(
                        eng_status,
                        Some(dioxus_blitzplay::core::PlaybackStatus::Buffering)
                    ) {
                        Some("Buffering stream...".to_string())
                    } else if matches!(
                        eng_status,
                        Some(dioxus_blitzplay::core::PlaybackStatus::Loading)
                    ) {
                        Some("Loading media...".to_string())
                    } else {
                        None
                    };
                    if let Some(msg) = loading_label {
                        if is_eng_loading || (state.stream_loading_status)().is_some() {
                            rsx! {
                                div {
                                    class: "vlc-stage-loading-overlay",
                                    "data-testid": "stage-loading-overlay",
                                    div { class: "vlc-spinner" }
                                    span { class: "vlc-stage-loading-text", "{msg}" }
                                }
                            }
                        } else {
                            rsx! {}
                        }
                    } else {
                        rsx! {}
                    }
                }
            }

            div {
                class: if osd_visible() { "vlc-osd-overlay vlc-osd-visible" } else { "vlc-osd-overlay" },
                "data-testid": "video-osd",
                div { class: "vlc-osd-top",
                    div { style: "display: flex; align-items: center; gap: 8px; min-width: 0;",
                        button {
                            class: "vlc-mini-btn",
                            r#type: "button",
                            "data-testid": "stage-back-to-library",
                            aria_label: "Back to Library",
                            title: "Back to Library (Esc)",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                exit_player_stage(state);
                            },
                            ArrowLeft { size: "13px" }
                            span { "Library" }
                        }
                        span {
                            style: "font-size: 0.85rem; font-weight: 600; color: #f4f4f6; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 34vw;",
                            "{current.title}"
                        }
                        Badge { variant: BadgeVariant::Primary, "{current.resolution}" }
                        span { class: "{vol_class}", "Vol {vol:.0}%" }
                        if let (Some(a), Some(b)) = (loop_a, loop_b) {
                            span { class: "vlc-chip vlc-chip-active vlc-bidi-ltr",
                                "A-B {format_time(a as u32)}–{format_time(b as u32)}"
                            }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap; justify-content: flex-end;",
                        if current.is_network_stream() {
                            div {
                                class: "vlc-quality-group",
                                "data-testid": "stage-quality-selector",
                                for &(qid, qlabel) in crate::web_media::STREAM_QUALITY_PRESETS {
                                    button {
                                        key: "sq-{qid}",
                                        r#type: "button",
                                        "data-testid": "quality-pill-{qid}",
                                        class: if (state.stream_quality)() == qid { "vlc-mini-btn vlc-quality-pill vlc-chip-active" } else { "vlc-mini-btn vlc-quality-pill" },
                                        title: "Switch stream quality to {qid}",
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            switch_stream_quality(state, engine, qid);
                                        },
                                        "{qlabel}"
                                    }
                                }
                            }
                        }
                        for asp in AspectMode::ALL {
                            button {
                                key: "asp-{asp.as_attr()}",
                                r#type: "button",
                                class: if aspect == asp { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    state.aspect_mode.set(asp);
                                    if let Some(eng) = engine {
                                        eng.set_aspect(to_engine_aspect(asp));
                                    }
                                },
                                "{asp.label()}"
                            }
                        }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Download current video",
                            title: "Download current stream or video",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let cur = state.current_item();
                                let Some(uri) = cur.source_uri.as_deref().filter(|u| !u.trim().is_empty()) else {
                                    state.show_osd("Download", "No media source loaded");
                                    return;
                                };

                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    if uri.starts_with("http://") || uri.starts_with("https://") {
                                        if let Some(eng) = engine {
                                            let out_dir = expand_tilde_path(&state.settings.read().record_dir);
                                            let (req, used_fallback) =
                                                crate::web_media::build_desktop_download_request(
                                                    uri.to_string(),
                                                    out_dir,
                                                    DownloadQuality::Best,
                                                    true,
                                                    true,
                                                    false,
                                                );
                                            eng.start_download(req);
                                            if used_fallback {
                                                state.show_osd(
                                                    "Download",
                                                    format!(
                                                        "Started {} (progressive MP4 — no ffmpeg)",
                                                        cur.title
                                                    ),
                                                );
                                            } else {
                                                state.show_osd(
                                                    "Download",
                                                    format!("Started {} via yt-dlp", cur.title),
                                                );
                                            }
                                        } else {
                                            state.show_osd("Download", "Native downloader engine unavailable");
                                        }
                                    } else {
                                        state.show_osd("Local File", "Already saved on your device");
                                    }
                                }

                                #[cfg(target_arch = "wasm32")]
                                {
                                    if crate::web_media::is_extractor_stream_url(uri) {
                                        state.show_osd(
                                            "Desktop Required",
                                            "YouTube/live stream download uses BlitzPlay Desktop (yt-dlp)",
                                        );
                                        return;
                                    }
                                    if !crate::web_media::is_web_playable_uri(uri) {
                                        state.show_osd("Download", "Source cannot be downloaded in browser");
                                        return;
                                    }
                                    let filename = cur.title.clone();
                                    let url_owned = uri.to_string();
                                    let job_id = format!("dl-stage-{}", state.downloads.read().len() + 1);
                                    let job_id_bg = job_id.clone();
                                    state.downloads.write().insert(
                                        0,
                                        DownloadJob {
                                            id: job_id,
                                            title: cur.title.clone(),
                                            url: url_owned.clone(),
                                            format: "Video + Audio".to_string(),
                                            quality: cur.resolution.to_string(),
                                            container: "MP4".to_string(),
                                            size_label: "Downloading...".to_string(),
                                            speed_label: "Browser".to_string(),
                                            eta_label: "—".to_string(),
                                            progress_pct: 15.0,
                                            embed_subs: false,
                                            status: DownloadStatus::Downloading,
                                            segments: 1,
                                            resumable: false,
                                            category: "Video".to_string(),
                                            added_at: "Just now".to_string(),
                                        },
                                    );
                                    state.show_osd("Download", format!("Saving {filename}..."));
                                    spawn(async move {
                                        match crate::web_media::fetch_and_save_to_device(url_owned.clone(), filename.clone()).await {
                                            Ok(bytes) => {
                                                let size_text = if bytes > 0 {
                                                    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
                                                } else {
                                                    "Saved to device".to_string()
                                                };
                                                if let Some(j) = state.downloads.write().iter_mut().find(|x| x.id == job_id_bg) {
                                                    j.size_label = size_text;
                                                    j.speed_label = "Done".to_string();
                                                    j.eta_label = "00:00".to_string();
                                                    j.progress_pct = 100.0;
                                                    j.status = DownloadStatus::Completed;
                                                }
                                                state.show_osd("Saved", format!("Downloaded {filename} to device"));
                                            }
                                            Err(_) => {
                                                let _ = crate::web_media::trigger_browser_download(&url_owned, &filename);
                                                if let Some(j) = state.downloads.write().iter_mut().find(|x| x.id == job_id_bg) {
                                                    j.size_label = "Handed to browser".to_string();
                                                    j.speed_label = "Browser".to_string();
                                                    j.eta_label = "—".to_string();
                                                    j.progress_pct = 100.0;
                                                    j.status = DownloadStatus::Completed;
                                                }
                                                state.show_osd("Download", format!("Browser save triggered for {filename}"));
                                            }
                                        }
                                    });
                                }
                            },
                            Download { size: "15px" }
                        }
                        button {
                            class: if is_fullscreen { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                            r#type: "button",
                            aria_label: "Toggle Fullscreen",
                            title: if is_fullscreen { "Exit Fullscreen (F)" } else { "Fullscreen (F)" },
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let entered = toggle_fullscreen(state);
                                state.show_osd("F", if entered { "Fullscreen" } else { "Windowed" });
                            },
                            if is_fullscreen { Minimize2 { size: "15px" } } else { Maximize2 { size: "15px" } }
                        }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Close Video Stage",
                            title: "Return to Library",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                exit_player_stage(state);
                            },
                            X { size: "15px" }
                        }
                    }
                }

                StageSubtitleOverlay { has_active_engine_media }
            }
        }
    }
}
