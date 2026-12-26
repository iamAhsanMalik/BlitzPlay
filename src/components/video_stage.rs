use crate::state::{
    format_time, normalize_ab_loop, set_volume_with_engine, to_engine_aspect, toggle_play_current,
    use_player_state, AspectMode, DownloadJob, DownloadStatus, MediaKind, PlaybackEngine,
    StageMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::core::AbLoop;
use dioxus_blitzplay::{Player, PlayerContext};
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{Download, Maximize2, Minimize2, Pause, Play, Repeat, X};

#[component]
pub fn VideoStage() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mode = (state.stage_mode)();
    if mode == StageMode::Library {
        return rsx! {};
    }

    let current = state.current_item();
    let playing = (state.is_playing)();
    let pos = (state.position_secs)();
    let dur = f64::from(current.duration_secs.max(1));
    let pct = (pos / dur * 100.0).clamp(0.0, 100.0);
    let vol = (state.volume_pct)();
    let loop_a = (state.loop_a)();
    let loop_b = (state.loop_b)();
    let aspect = (state.aspect_mode)();
    let vfx = (state.video_effects)();
    let active_sub = state.subtitle_track.read().clone();
    let sub_font = (state.subtitle_font_px)();
    let sub_delay = (state.subtitle_delay_ms)();
    let vfx_style = format!(
        "filter: {}; transform: {};",
        vfx.css_filter(),
        vfx.css_transform()
    );
    let mut osd_visible = use_signal(|| true);
    let mut hover_secs = use_signal(|| None::<u32>);
    let mut stage_seek_width = use_signal(|| 560.0_f64);
    let mut stage_seek_scrubbing = use_signal(|| false);
    let has_active_engine_media = engine.is_some_and(|eng| (eng.state)().source.is_some());
    let web_video_src = if cfg!(target_arch = "wasm32") && current.kind == MediaKind::Video {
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
        !((has_active_engine_media || web_video_src.is_some()) && current.kind == MediaKind::Video);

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
            onpointerleave: move |_| {
                if (state.is_playing)() && state.settings.read().auto_hide_controls {
                    osd_visible.set(false);
                }
                hover_secs.set(None);
                stage_seek_scrubbing.set(false);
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
                    let next = if (state.stage_mode)() == StageMode::Fullscreen {
                        StageMode::Embedded
                    } else {
                        StageMode::Fullscreen
                    };
                    state.stage_mode.set(next);
                    state.show_osd("F", if next == StageMode::Fullscreen { "Fullscreen" } else { "Windowed" });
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
                        let d = f64::from(state.current_item().duration_secs.max(1));
                        let target = ((state.position_secs)() + if up { 5.0 } else { -5.0 }).clamp(0.0, d);
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
                        state.show_osd("Wheel", if up { "+5s" } else { "-5s" });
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
                if let Some(src) = web_video_src.clone() {
                    video {
                        id: "{crate::web_media::WEB_VIDEO_ELEMENT_ID}",
                        class: "vlc-web-video",
                        src: "{src}",
                        playsinline: true,
                        style: "width: 100%; height: 100%; display: block; background: #000; object-fit: {web_video_fit};",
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
            }

            div {
                class: if osd_visible() { "vlc-osd-overlay vlc-osd-visible" } else { "vlc-osd-overlay" },
                "data-testid": "video-osd",
                div { class: "vlc-osd-top",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        Badge { variant: BadgeVariant::Primary, "{current.resolution}" }
                        span { class: "{vol_class}", "Vol {vol:.0}%" }
                        if let (Some(a), Some(b)) = (loop_a, loop_b) {
                            span { class: "vlc-chip vlc-chip-active vlc-bidi-ltr",
                                "A-B {format_time(a as u32)}–{format_time(b as u32)}"
                            }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 6px;",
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
                            title: "Download current video (yt-dlp)",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let cur = state.current_item();
                                #[cfg(target_arch = "wasm32")]
                                if let Some(uri) = cur
                                    .source_uri
                                    .as_deref()
                                    .filter(|u| crate::web_media::is_web_playable_uri(u))
                                {
                                    let filename = cur.title.clone();
                                    let url_owned = uri.to_string();
                                    spawn(async move {
                                        match crate::web_media::fetch_and_save_to_device(url_owned.clone(), filename.clone()).await {
                                            Ok(_) => state.show_osd("Saved", format!("Downloaded {filename} to device")),
                                            Err(_) => {
                                                let _ = crate::web_media::trigger_browser_download(&url_owned, &filename);
                                                state.show_osd("Download", format!("Triggered browser save for {filename}"));
                                            }
                                        }
                                    });
                                }
                                let id = format!("dl-stage-{}", state.downloads.read().len() + 1);
                                state.downloads.write().insert(
                                    0,
                                    DownloadJob {
                                        id,
                                        title: format!("{} ({})", cur.title, cur.resolution),
                                        url: format!("blitzplay://media/{}", cur.id),
                                        format: "Video + Audio".to_string(),
                                        quality: cur.resolution.to_string(),
                                        container: "MKV".to_string(),
                                        size_label: "56 MB / 1.12 GB".to_string(),
                                        speed_label: "16.0 MB/s".to_string(),
                                        eta_label: "01:08".to_string(),
                                        progress_pct: 5.0,
                                        embed_subs: true,
                                        status: DownloadStatus::Downloading,
                                        segments: 8,
                                        resumable: true,
                                        category: "Video".to_string(),
                                        added_at: "Just now".to_string(),
                                    },
                                );
                                state.show_osd("Download", format!("Queued {}", cur.title));
                            },
                            Download { size: "15px" }
                        }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Toggle Fullscreen",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let next = if (state.stage_mode)() == StageMode::Fullscreen {
                                    StageMode::Embedded
                                } else {
                                    StageMode::Fullscreen
                                };
                                state.stage_mode.set(next);
                            },
                            Maximize2 { size: "15px" }
                        }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Toggle Mini Player",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                let next = if (state.stage_mode)() == StageMode::MiniPlayer {
                                    StageMode::Embedded
                                } else {
                                    StageMode::MiniPlayer
                                };
                                state.mini_player.set(next == StageMode::MiniPlayer);
                                state.stage_mode.set(next);
                            },
                            Minimize2 { size: "15px" }
                        }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Close Video Stage",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                state.mini_player.set(false);
                                state.stage_mode.set(StageMode::Library);
                            },
                            X { size: "15px" }
                        }
                    }
                }

                if active_sub != "off" && !has_active_engine_media {
                    div {
                        class: "vlc-stage-caption",
                        "data-testid": "stage-subtitle-overlay",
                        dir: if active_sub == "ur" || active_sub == "ar" { "rtl" } else { "ltr" },
                        style: "font-size: {sub_font}px;",
                        if active_sub == "ur" {
                            "ہمیں روشنی کی طرف بڑھنا ہوگا۔"
                        } else if active_sub == "ar" {
                            "يجب أن نمضي قدماً نحو النور."
                        } else if active_sub == "es" {
                            "Debemos seguir adelante hacia la luz."
                        } else {
                            "We must keep moving forward toward the light."
                        }
                        if sub_delay != 0 {
                            span { class: "vlc-bidi-ltr", style: "font-size: 0.7rem; opacity: 0.75; margin-inline-start: 8px;",
                                "({sub_delay:+}ms)"
                            }
                        }
                    }
                }
                div { class: "vlc-osd-bottom",
                    if let Some(h_sec) = hover_secs() {
                        div { class: "vlc-hover-preview-pill vlc-bidi-ltr",
                            "Preview {format_time(h_sec)}"
                        }
                    }
                    div {
                        class: "vlc-stage-seek-track",
                        onmounted: move |evt| {
                            spawn(async move {
                                if let Ok(rect) = evt.get_client_rect().await {
                                    let w = rect.width();
                                    if w > 24.0 {
                                        stage_seek_width.set(w);
                                    }
                                }
                            });
                        },
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                            stage_seek_scrubbing.set(true);
                            let w = (stage_seek_width)().max(1.0);
                            let d = f64::from(state.current_item().duration_secs.max(1));
                            let target = (evt.element_coordinates().x / w).clamp(0.0, 1.0) * d;
                            state.seek(target);
                            if let Some(eng) = engine {
                                eng.seek(target);
                            }
                        },
                        onmousemove: move |evt| {
                            let w = (stage_seek_width)().max(1.0);
                            let d = f64::from(state.current_item().duration_secs.max(1));
                            let target = (evt.element_coordinates().x / w).clamp(0.0, 1.0) * d;
                            hover_secs.set(Some(target as u32));
                            if (stage_seek_scrubbing)() {
                                state.seek(target);
                                if let Some(eng) = engine {
                                    eng.seek(target);
                                }
                            }
                        },
                        onmouseup: move |_| stage_seek_scrubbing.set(false),
                        onmouseleave: move |_| {
                            stage_seek_scrubbing.set(false);
                            hover_secs.set(None);
                        },
                        div {
                            class: "vlc-stage-seek-fill",
                            style: "width: {pct:.2}%;",
                        }
                        if let Some(a) = loop_a {
                            div {
                                class: "vlc-ab-marker",
                                style: "left: {(a / dur * 100.0).clamp(0.0, 100.0):.2}%;",
                                title: "Loop A",
                            }
                        }
                        if let Some(b) = loop_b {
                            div {
                                class: "vlc-ab-marker",
                                style: "left: {(b / dur * 100.0).clamp(0.0, 100.0):.2}%;",
                                title: "Loop B",
                            }
                        }
                    }
                    div { class: "vlc-osd-controls-row",
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            button {
                                class: "vlc-play-btn",
                                r#type: "button",
                                aria_label: if playing { "Pause video" } else { "Play video" },
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    toggle_play_current(state, engine);
                                },
                                if playing { Pause { size: "15px" } } else { Play { size: "15px" } }
                            }
                            span { class: "vlc-bidi-ltr", style: "font-size: 0.78rem;",
                                "{format_time(pos as u32)} / {format_time(current.duration_secs)}"
                            }
                        }
                        div { style: "display: flex; align-items: center; gap: 6px;",
                            for step in [10u32, 30, 60, 90] {
                                button {
                                    key: "jump-{step}",
                                    r#type: "button",
                                    class: "vlc-mini-btn vlc-bidi-ltr",
                                    onpointerenter: move |_| hover_secs.set(Some((dur * f64::from(step) / 100.0) as u32)),
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        let target = dur * f64::from(step) / 100.0;
                                        state.seek(target);
                                        if let Some(eng) = engine {
                                            eng.seek(target);
                                        }
                                    },
                                    "{step}%"
                                }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                "data-testid": "ab-loop-btn",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    let cur_pos = (state.position_secs)();
                                    let cur_dur = f64::from(state.current_item().duration_secs.max(1));
                                    let (next_a, next_b) = match ((state.loop_a)(), (state.loop_b)()) {
                                        (None, _) => normalize_ab_loop(Some(cur_pos), None, cur_dur),
                                        (Some(a), None) => normalize_ab_loop(Some(a), Some(cur_pos), cur_dur),
                                        (Some(_), Some(_)) => (None, None),
                                    };
                                    state.loop_a.set(next_a);
                                    state.loop_b.set(next_b);
                                    if let Some(eng) = engine {
                                        eng.set_ab_loop(AbLoop {
                                            a_secs: next_a,
                                            b_secs: next_b,
                                        });
                                    }
                                },
                                Repeat { size: "12px" }
                                span {
                                    match (loop_a, loop_b) {
                                        (None, _) => "Set A",
                                        (Some(_), None) => "Set B",
                                        (Some(_), Some(_)) => "Clear A-B",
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
