use crate::state::{active_subtitle_cue, format_time, set_sleep_timer, use_player_state};
use dioxus::prelude::*;
use dioxus_blitzplay::core::TrackKind;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::slider::Slider;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{Check, FolderOpen, RotateCcw, Search, X};
#[cfg(not(any(
    target_arch = "wasm32",
    all(feature = "native", not(feature = "desktop"))
)))]
use std::path::PathBuf;

pub const SLEEP_OPTIONS: [&str; 5] = ["Off", "15 min", "30 min", "60 min", "End of media"];

#[component]
pub fn SubtitlesPanel() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.subtitles_open)() {
        return rsx! {};
    }

    let active_sub = state.subtitle_track.read().clone();
    let loaded_sub_name = state.loaded_subtitle_name.read().clone();
    let cue_count = state.subtitle_cues.read().len();
    let delay_ms = (state.subtitle_delay_ms)();
    let font_px = (state.subtitle_font_px)();
    let active_audio = state.audio_track.read().clone();
    let speed = (state.playback_speed)();
    let sleep = state.sleep_timer.read().clone();
    let mut track_filter = use_signal(String::new);

    let preview_line = if active_sub == "off" {
        "Subtitles disabled".to_string()
    } else {
        let cues = state.subtitle_cues.read();
        active_subtitle_cue(&cues, (state.position_secs)(), delay_ms)
            .map(str::to_string)
            .or_else(|| cues.first().map(|c| c.text.clone()))
            .unwrap_or_else(|| {
                if !active_sub.is_empty() && active_sub != "off" {
                    format!("Active track: {active_sub}")
                } else {
                    "Load an .srt or .vtt file to display real captions".to_string()
                }
            })
    };

    let eng_tracks = engine
        .map(|eng| (eng.state)().tracks.clone())
        .unwrap_or_default();
    let real_sub_tracks: Vec<_> = eng_tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Subtitle)
        .cloned()
        .collect();
    let real_audio_tracks: Vec<_> = eng_tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Audio)
        .cloned()
        .collect();
    let sleep_rem = (state.sleep_timer_remaining_secs)();

    let q = (track_filter)().trim().to_ascii_lowercase();

    rsx! {
        section {
            class: "vlc-eq-popover vlc-sub-panel",
            "data-testid": "subtitles-panel",
            aria_label: "Subtitles, Audio Tracks, and Playback Speed",
            div { class: "vlc-eq-row vlc-popover-head",
                strong { "Subtitles & Audio" }
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Close Subtitles Panel",
                    onclick: move |_| state.subtitles_open.set(false),
                    X { size: "15px" }
                }
            }

            Tabs { default_value: "subtitles".to_string(),
                TabList {
                    TabTrigger { value: "subtitles".to_string(), index: 0usize, "Subtitles" }
                    TabTrigger { value: "audio".to_string(), index: 1usize, "Audio & Speed" }
                }

                TabContent { value: "subtitles".to_string(), index: 0usize,
                    div { class: "vlc-fx-body",
                        // Searchable track bar + Load local .SRT/.VTT file
                        div { class: "vlc-sub-search-row",
                            div { class: "vlc-sub-search-box",
                                Search { size: "13px" }
                                input {
                                    class: "vlc-sub-search-input",
                                    r#type: "text",
                                    placeholder: "Filter embedded or loaded tracks...",
                                    value: "{track_filter}",
                                    onfocus: move |_| state.input_focused.set(true),
                                    onblur: move |_| state.input_focused.set(false),
                                    oninput: move |evt| track_filter.set(evt.value()),
                                }
                            }
                            {
                                #[cfg(all(feature = "native", not(feature = "desktop")))]
                                {
                                    rsx! {
                                        button {
                                            class: "vlc-sub-load-btn",
                                            r#type: "button",
                                            title: "Load external .srt, .vtt, or .ass subtitle file",
                                            onclick: move |_| crate::components::topbar::open_native_subtitle_dialog(state, engine),
                                            FolderOpen { size: "13px" }
                                            span { "Load .SRT" }
                                        }
                                    }
                                }
                                #[cfg(not(all(feature = "native", not(feature = "desktop"))))]
                                {
                                    rsx! {
                                        label {
                                            class: "vlc-sub-load-btn",
                                            title: "Load external .srt, .vtt, or .ass subtitle file",
                                            input {
                                                class: "vlc-sr-only-input",
                                                r#type: "file",
                                                accept: ".srt,.vtt,.ass,.ssa",
                                                onchange: move |evt| {
                                                    #[cfg(target_arch = "wasm32")]
                                                    {
                                                        crate::web_media::load_web_subtitle_files(evt.files(), state);
                                                    }
                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    {
                                                        let paths: Vec<PathBuf> = evt.files().into_iter().map(|f| f.path()).collect();
                                                        crate::state::open_and_play_paths(state, engine, paths);
                                                    }
                                                },
                                            }
                                            FolderOpen { size: "13px" }
                                            span { "Load .SRT" }
                                        }
                                    }
                                }
                            }
                        }

                        // Real subtitle tracks only (OFF + loaded external .srt/.vtt + embedded libmpv tracks)
                        div { class: "vlc-sub-track-list", role: "group", aria_label: "Subtitle tracks",
                            button {
                                r#type: "button",
                                class: if active_sub == "off" { "vlc-sub-track-row vlc-sub-track-active" } else { "vlc-sub-track-row" },
                                onclick: move |_| {
                                    state.subtitle_track.set("off".to_string());
                                    if let Some(eng) = engine {
                                        eng.select_subtitle_track(None);
                                    }
                                },
                                span { class: "vlc-sub-code vlc-mono", "OFF" }
                                span { class: "vlc-sub-name", "Disabled (No Subtitles)" }
                                if active_sub == "off" {
                                    Check { size: "13px" }
                                }
                            }

                            if let Some(ref ext_name) = loaded_sub_name {
                                {
                                    let ext_owned = ext_name.clone();
                                    let is_sel = active_sub == ext_owned;
                                    let matches_filter = q.is_empty() || ext_owned.to_ascii_lowercase().contains(&q);
                                    if matches_filter {
                                        rsx! {
                                            button {
                                                key: "sub-ext-{ext_owned}",
                                                r#type: "button",
                                                class: if is_sel { "vlc-sub-track-row vlc-sub-track-active" } else { "vlc-sub-track-row" },
                                                onclick: move |_| {
                                                    state.subtitle_track.set(ext_owned.clone());
                                                },
                                                span { class: "vlc-sub-code vlc-mono", "EXT" }
                                                span { class: "vlc-sub-name", "{ext_name} ({cue_count} cues)" }
                                                if is_sel {
                                                    Check { size: "13px" }
                                                }
                                            }
                                        }
                                    } else {
                                        rsx! {}
                                    }
                                }
                            }

                            if !real_sub_tracks.is_empty() {
                                for tr in real_sub_tracks.into_iter().filter(|t| {
                                    q.is_empty()
                                        || t.title.as_deref().unwrap_or("").to_ascii_lowercase().contains(&q)
                                        || t.lang.as_deref().unwrap_or("").to_ascii_lowercase().contains(&q)
                                }) {
                                    {
                                        let tr_id = tr.id;
                                        let code = tr.lang.clone().unwrap_or_else(|| format!("T{tr_id}")).to_ascii_uppercase();
                                        let label = tr.title.clone().unwrap_or_else(|| format!("Subtitle Track #{tr_id}"));
                                        let key_str = format!("track-{tr_id}");
                                        let is_sel = tr.selected || active_sub == key_str;
                                        rsx! {
                                            button {
                                                key: "sub-real-{tr_id}",
                                                r#type: "button",
                                                class: if is_sel { "vlc-sub-track-row vlc-sub-track-active" } else { "vlc-sub-track-row" },
                                                onclick: move |_| {
                                                    state.subtitle_track.set(key_str.clone());
                                                    if let Some(eng) = engine {
                                                        eng.select_subtitle_track(Some(tr_id));
                                                    }
                                                },
                                                span { class: "vlc-sub-code vlc-mono", "{code}" }
                                                span { class: "vlc-sub-name", "{label}" }
                                                if tr.external {
                                                    span { class: "vlc-sub-rtl-tag", "EXT" }
                                                }
                                                if is_sel {
                                                    Check { size: "13px" }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if loaded_sub_name.is_none() {
                                div { class: "vlc-sub-online-match", style: "margin-top: 4px;",
                                    span { class: "vlc-sub-online-file",
                                        "No embedded subtitle tracks detected. Click Load .SRT or drop a .srt/.vtt file."
                                    }
                                }
                            }
                        }

                        // Caption preview + integrated font size selector
                        div { class: "vlc-sub-section",
                            div { class: "vlc-eq-row",
                                span { class: "vlc-sub-section-title", "Caption Style" }
                                div { class: "vlc-sub-size-group",
                                    for sz in [14u32, 18, 22] {
                                        button {
                                            key: "sz-{sz}",
                                            r#type: "button",
                                            class: if font_px == sz { "vlc-sub-size-btn vlc-sub-size-active" } else { "vlc-sub-size-btn" },
                                            onclick: move |_| state.subtitle_font_px.set(sz),
                                            "{sz}px"
                                        }
                                    }
                                }
                            }
                            div {
                                class: "vlc-sub-preview",
                                style: "font-size: {font_px}px;",
                                "{preview_line}"
                            }
                        }

                        // Subtitle Sync section with full-width slider & 3-button bar
                        div { class: "vlc-sub-section",
                            div { class: "vlc-eq-row",
                                span { class: "vlc-sub-section-title", "Subtitle Sync" }
                                span { class: "vlc-bidi-ltr vlc-mono vlc-sub-delay-readout",
                                    "{delay_ms:+} ms"
                                }
                            }
                            div { class: "vlc-sub-slider-wrap",
                                Slider {
                                    label: "Subtitle delay milliseconds",
                                    horizontal: true,
                                    min: -5000.0,
                                    max: 5000.0,
                                    step: 50.0,
                                    default_value: delay_ms as f64,
                                    on_value_change: move |v: f64| {
                                        let ms = v as i32;
                                        state.subtitle_delay_ms.set(ms);
                                        if let Some(eng) = engine {
                                            eng.set_subtitle_delay_ms(ms);
                                        }
                                    },
                                }
                            }
                            div { class: "vlc-sub-sync-bar",
                                button {
                                    class: "vlc-sub-sync-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let next = ((state.subtitle_delay_ms)() - 50).max(-5000);
                                        state.subtitle_delay_ms.set(next);
                                        if let Some(eng) = engine {
                                            eng.set_subtitle_delay_ms(next);
                                        }
                                    },
                                    "-50ms"
                                }
                                button {
                                    class: "vlc-sub-sync-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        state.subtitle_delay_ms.set(0);
                                        if let Some(eng) = engine {
                                            eng.set_subtitle_delay_ms(0);
                                        }
                                    },
                                    RotateCcw { size: "12px" }
                                    span { "Reset" }
                                }
                                button {
                                    class: "vlc-sub-sync-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let next = ((state.subtitle_delay_ms)() + 50).min(5000);
                                        state.subtitle_delay_ms.set(next);
                                        if let Some(eng) = engine {
                                            eng.set_subtitle_delay_ms(next);
                                        }
                                    },
                                    "+50ms"
                                }
                            }
                        }
                    }
                }

                TabContent { value: "audio".to_string(), index: 1usize,
                    div { class: "vlc-fx-body",
                        span { class: "vlc-settings-label", "Audio Track" }
                        if !real_audio_tracks.is_empty() {
                            for tr in real_audio_tracks {
                                {
                                    let tr_id = tr.id;
                                    let lang = tr.lang.clone().unwrap_or_else(|| "UND".to_string());
                                    let codec = tr.codec.clone().unwrap_or_default();
                                    let label = tr.title.clone().unwrap_or_else(|| {
                                        if codec.is_empty() {
                                            format!("Audio Track #{tr_id} ({lang})")
                                        } else {
                                            format!("Audio Track #{tr_id} · {lang} · {codec}")
                                        }
                                    });
                                    let key_str = format!("aud-real-{tr_id}");
                                    let is_sel = tr.selected || active_audio == key_str;
                                    rsx! {
                                        button {
                                            key: "aud-real-{tr_id}",
                                            r#type: "button",
                                            class: if is_sel { "vlc-track-row vlc-queue-item-active" } else { "vlc-track-row" },
                                            onclick: move |_| {
                                                state.audio_track.set(key_str.clone());
                                                if let Some(eng) = engine {
                                                    eng.select_audio_track(Some(tr_id));
                                                }
                                            },
                                            span { "{label}" }
                                            if is_sel {
                                                Badge { variant: BadgeVariant::Primary, "Active" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "vlc-track-row vlc-queue-item-active",
                                span { "Default Audio Track" }
                                Badge { variant: BadgeVariant::Primary, "Active" }
                            }
                        }

                        div { class: "vlc-eq-row",
                            span { class: "vlc-settings-label", "Audio Delay" }
                            Badge { variant: BadgeVariant::Secondary, "{(state.audio_delay_ms)()} ms" }
                        }
                        div { class: "vlc-filter-group",
                            button {
                                class: "vlc-chip",
                                r#type: "button",
                                onclick: move |_| {
                                    let next = ((state.audio_delay_ms)() - 50).clamp(-2000, 2000);
                                    state.audio_delay_ms.set(next);
                                    if let Some(eng) = engine {
                                        eng.set_audio_delay_ms(next);
                                    }
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_VIDEO_ELEMENT_ID, next);
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_AUDIO_ELEMENT_ID, next);
                                    state.show_osd("Audio Sync", format!("{next} ms"));
                                },
                                "-50 ms"
                            }
                            button {
                                class: "vlc-chip",
                                r#type: "button",
                                onclick: move |_| {
                                    state.audio_delay_ms.set(0);
                                    if let Some(eng) = engine {
                                        eng.set_audio_delay_ms(0);
                                    }
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_VIDEO_ELEMENT_ID, 0);
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_AUDIO_ELEMENT_ID, 0);
                                    state.show_osd("Audio Sync", "0 ms");
                                },
                                "Reset"
                            }
                            button {
                                class: "vlc-chip",
                                r#type: "button",
                                onclick: move |_| {
                                    let next = ((state.audio_delay_ms)() + 50).clamp(-2000, 2000);
                                    state.audio_delay_ms.set(next);
                                    if let Some(eng) = engine {
                                        eng.set_audio_delay_ms(next);
                                    }
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_VIDEO_ELEMENT_ID, next);
                                    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_AUDIO_ELEMENT_ID, next);
                                    state.show_osd("Audio Sync", format!("{next} ms"));
                                },
                                "+50 ms"
                            }
                        }

                        span { class: "vlc-settings-label", "Playback Speed" }
                        div { class: "vlc-filter-group",
                            for sp in [0.25f64, 0.5, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0] {
                                button {
                                    key: "sp-{sp}",
                                    r#type: "button",
                                    class: if (speed - sp).abs() < 0.01 { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                                    onclick: move |_| {
                                        state.playback_speed.set(sp);
                                        if let Some(eng) = engine {
                                            eng.set_speed(sp);
                                        }
                                    },
                                    "{sp:.2}x"
                                }
                            }
                        }

                        div { class: "vlc-eq-row",
                            span { class: "vlc-settings-label", "Sleep Timer" }
                            if let Some(rem) = sleep_rem {
                                Badge { variant: BadgeVariant::Primary, "{format_time(rem)}" }
                            }
                        }
                        div { class: "vlc-filter-group",
                            for opt in SLEEP_OPTIONS {
                                button {
                                    key: "slp-{opt}",
                                    r#type: "button",
                                    class: if sleep == opt { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                                    onclick: move |_| {
                                        set_sleep_timer(state, opt);
                                        state.show_osd("Sleep", format!("Timer: {opt}"));
                                    },
                                    "{opt}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
