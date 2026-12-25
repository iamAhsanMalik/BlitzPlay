use crate::state::use_player_state;
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::slider::Slider;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{Check, Download, FolderOpen, RotateCcw, Search, X};
#[cfg(not(all(feature = "native", not(feature = "desktop"))))]
use std::path::PathBuf;

pub const SUBTITLE_TRACKS: [(&str, &str, &str, bool); 12] = [
    ("off", "OFF", "Disabled (No Subtitles)", false),
    ("en", "EN", "English (SDH)", false),
    ("ur", "UR", "Urdu (Nastaliq / RTL)", true),
    ("ar", "AR", "Arabic (RTL)", true),
    ("ms", "MS", "Bahasa Melayu", false),
    ("es", "ES", "Spanish (Espanol)", false),
    ("fr", "FR", "French (Francais)", false),
    ("de", "DE", "German (Deutsch)", false),
    ("hi", "HI", "Hindi", false),
    ("ja", "JA", "Japanese", false),
    ("ko", "KO", "Korean", false),
    ("zh", "ZH", "Chinese (Simplified)", false),
];

pub const AUDIO_TRACKS: [(&str, &str); 3] = [
    ("en-51", "English · 5.1 Surround AC3"),
    ("en-comm", "English · Director Commentary 2.0"),
    ("ja-flac", "Japanese · 24-bit FLAC"),
];

pub const SLEEP_OPTIONS: [&str; 5] = ["Off", "15 min", "30 min", "60 min", "End of media"];

#[component]
pub fn SubtitlesPanel() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.subtitles_open)() {
        return rsx! {};
    }

    let active_sub = state.subtitle_track.read().clone();
    let delay_ms = (state.subtitle_delay_ms)();
    let font_px = (state.subtitle_font_px)();
    let active_audio = state.audio_track.read().clone();
    let speed = (state.playback_speed)();
    let sleep = state.sleep_timer.read().clone();
    let mut online_results = use_signal(|| false);
    let mut track_filter = use_signal(String::new);

    let is_rtl = SUBTITLE_TRACKS
        .iter()
        .find(|(id, _, _, _)| *id == active_sub.as_str())
        .map(|(_, _, _, rtl)| *rtl)
        .unwrap_or(false);

    let preview_line = match active_sub.as_str() {
        "ur" => "ہمیں روشنی کی طرف بڑھنا ہوگا۔",
        "ar" => "يجب أن نمضي قدماً نحو النور.",
        "ms" => "Kita mesti terus melangkah ke arah cahaya.",
        "es" => "Debemos seguir adelante hacia la luz.",
        "fr" => "Nous devons continuer d'avancer vers la lumière.",
        "de" => "Wir müssen weiter in Richtung Licht gehen.",
        "hi" => "हमें प्रकाश की ओर आगे बढ़ते रहना होगा।",
        "ja" => "光に向かって進み続けなければならない。",
        "ko" => "우리는 빛을 향해 계속 나아가야 한다.",
        "zh" => "我们必须继续朝着光明前进。",
        "off" => "Subtitles disabled",
        _ => "We must keep moving forward toward the light.",
    };

    let q = (track_filter)().trim().to_ascii_lowercase();
    let filtered_tracks: Vec<(&str, &str, &str, bool)> = SUBTITLE_TRACKS
        .into_iter()
        .filter(|(id, code, label, _)| {
            q.is_empty()
                || id.contains(&q)
                || code.to_ascii_lowercase().contains(&q)
                || label.to_ascii_lowercase().contains(&q)
        })
        .collect();
    let is_custom_file = !SUBTITLE_TRACKS
        .iter()
        .any(|(id, _, _, _)| *id == active_sub.as_str());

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
                                    placeholder: "Filter {SUBTITLE_TRACKS.len()} subtitle languages...",
                                    value: "{track_filter}",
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
                                            onclick: move |_| crate::components::topbar::open_native_media_dialog(state),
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
                                                    let files: Vec<String> = evt.files().into_iter().map(|f| f.name()).collect();
                                                    if let (Some(eng), Some(first)) = (engine, files.first()) {
                                                        eng.add_subtitle_file(&PathBuf::from(first));
                                                    }
                                                    state.ingest_local_files(files);
                                                },
                                            }
                                            FolderOpen { size: "13px" }
                                            span { "Load .SRT" }
                                        }
                                    }
                                }
                            }
                        }

                        // Scrollable language selector (scales cleanly to 30+ tracks)
                        div { class: "vlc-sub-track-list", role: "group", aria_label: "Subtitle languages",
                            if is_custom_file {
                                div { class: "vlc-sub-track-row vlc-sub-track-active",
                                    span { class: "vlc-sub-code vlc-mono", "EXT" }
                                    span { class: "vlc-sub-name", "{active_sub}" }
                                    Check { size: "13px" }
                                }
                            }
                            for (idx, (id, code, label, rtl)) in filtered_tracks.into_iter().enumerate() {
                                button {
                                    key: "sub-{id}",
                                    r#type: "button",
                                    class: if active_sub == id { "vlc-sub-track-row vlc-sub-track-active" } else { "vlc-sub-track-row" },
                                    onclick: move |_| {
                                        state.subtitle_track.set(id.to_string());
                                        if let Some(eng) = engine {
                                            eng.select_subtitle_track(if id == "off" { None } else { Some(idx as i64) });
                                        }
                                    },
                                    span { class: "vlc-sub-code vlc-mono", "{code}" }
                                    span { class: "vlc-sub-name", "{label}" }
                                    if rtl {
                                        span { class: "vlc-sub-rtl-tag", "RTL" }
                                    }
                                    if active_sub == id {
                                        Check { size: "13px" }
                                    }
                                }
                            }
                        }

                        // Caption preview + integrated font size selector
                        div { class: "vlc-sub-section",
                            div { class: "vlc-eq-row",
                                span { class: "vlc-sub-section-title", "Caption Preview" }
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
                                dir: if is_rtl { "rtl" } else { "ltr" },
                                style: "font-size: {font_px}px;",
                                "{preview_line}"
                            }
                        }

                        // Borderless Subtitle Sync section with full-width slider & 3-button bar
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

                        // Unified OpenSubtitles footer action button
                        div { class: "vlc-sub-section",
                            button {
                                class: "vlc-sub-online-btn",
                                r#type: "button",
                                onclick: move |_| online_results.toggle(),
                                span { class: "vlc-sub-online-left",
                                    Search { size: "13px" }
                                    span { "Search OpenSubtitles" }
                                }
                                Badge { variant: BadgeVariant::Secondary, "2 matches" }
                            }

                            if online_results() {
                                div { class: "vlc-sub-online-match",
                                    span { class: "vlc-sub-online-file", "Sintel.2010.4K.HDR.en.srt · 99%" }
                                    button {
                                        class: "vlc-mini-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            state.subtitle_track.set("en".to_string());
                                            if let Some(eng) = engine {
                                                eng.select_subtitle_track(Some(1));
                                            }
                                        },
                                        Download { size: "12px" }
                                        span { "Apply" }
                                    }
                                }
                            }
                        }
                    }
                }

                TabContent { value: "audio".to_string(), index: 1usize,
                    div { class: "vlc-fx-body",
                        span { class: "vlc-settings-label", "Audio Track" }
                        for (idx, (id, label)) in AUDIO_TRACKS.into_iter().enumerate() {
                            button {
                                key: "aud-{id}",
                                r#type: "button",
                                class: if active_audio == id { "vlc-track-row vlc-queue-item-active" } else { "vlc-track-row" },
                                onclick: move |_| {
                                    state.audio_track.set(id.to_string());
                                    if let Some(eng) = engine {
                                        eng.select_audio_track(Some((idx + 1) as i64));
                                    }
                                },
                                span { "{label}" }
                                if active_audio == id {
                                    Badge { variant: BadgeVariant::Primary, "Active" }
                                }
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

                        span { class: "vlc-settings-label", "Sleep Timer" }
                        div { class: "vlc-filter-group",
                            for opt in SLEEP_OPTIONS {
                                button {
                                    key: "slp-{opt}",
                                    r#type: "button",
                                    class: if sleep == opt { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                                    onclick: move |_| state.sleep_timer.set(opt.to_string()),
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
