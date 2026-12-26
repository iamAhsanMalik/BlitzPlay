use crate::state::{format_time, set_sleep_timer, use_player_state};
use dioxus::prelude::*;
use dioxus_blitzplay::core::TrackKind;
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
    let filtered_tracks: Vec<(usize, &str, &str, &str, bool)> = SUBTITLE_TRACKS
        .into_iter()
        .enumerate()
        .filter(|(_, (id, code, label, _))| {
            q.is_empty()
                || id.contains(&q)
                || code.to_ascii_lowercase().contains(&q)
                || label.to_ascii_lowercase().contains(&q)
        })
        .map(|(orig_idx, (id, code, label, rtl))| (orig_idx, id, code, label, rtl))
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
                                                    let paths: Vec<PathBuf> = evt.files().into_iter().map(|f| f.path()).collect();
                                                    crate::state::open_and_play_paths(state, engine, paths);
                                                },
                                            }
                                            FolderOpen { size: "13px" }
                                            span { "Load .SRT" }
                                        }
                                    }
                                }
                            }
                        }

                        // Scrollable language selector (real libmpv tracks when loaded, else built-in catalog)
                        div { class: "vlc-sub-track-list", role: "group", aria_label: "Subtitle languages",
                            if !real_sub_tracks.is_empty() {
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
                            } else {
                                if is_custom_file {
                                    div { class: "vlc-sub-track-row vlc-sub-track-active",
                                        span { class: "vlc-sub-code vlc-mono", "EXT" }
                                        span { class: "vlc-sub-name", "{active_sub}" }
                                        Check { size: "13px" }
                                    }
                                }
                                for (orig_idx, id, code, label, rtl) in filtered_tracks {
                                    button {
                                        key: "sub-{id}",
                                        r#type: "button",
                                        class: if active_sub == id { "vlc-sub-track-row vlc-sub-track-active" } else { "vlc-sub-track-row" },
                                        onclick: move |_| {
                                            state.subtitle_track.set(id.to_string());
                                            if let Some(eng) = engine {
                                                eng.select_subtitle_track(if id == "off" { None } else { Some(orig_idx as i64) });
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
