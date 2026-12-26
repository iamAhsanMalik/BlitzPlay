use crate::state::{play_item_at, use_player_state, MediaItem, MediaKind, PlayerState};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{Cast, ChevronDown, ChevronUp, Globe, Play, Radio};

#[derive(Clone, Copy, PartialEq, Eq)]
struct EpgProgram {
    title: &'static str,
    start_min: u32,
    dur_min: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct TvChannel {
    number: u16,
    name: &'static str,
    category: &'static str,
    stream_url: &'static str,
    programs: &'static [EpgProgram],
}

const CHANNELS: &[TvChannel] = &[
    TvChannel {
        number: 101,
        name: "Global News 24",
        category: "News",
        stream_url: "https://example.org/live/news24.m3u8",
        programs: &[
            EpgProgram {
                title: "World Briefing",
                start_min: 0,
                dur_min: 60,
            },
            EpgProgram {
                title: "Tech & Markets",
                start_min: 60,
                dur_min: 90,
            },
            EpgProgram {
                title: "Evening Report",
                start_min: 150,
                dur_min: 90,
            },
        ],
    },
    TvChannel {
        number: 204,
        name: "Arena Sports HD",
        category: "Sports",
        stream_url: "https://example.org/live/arena-sports.m3u8",
        programs: &[
            EpgProgram {
                title: "Pre-Match Live",
                start_min: 0,
                dur_min: 45,
            },
            EpgProgram {
                title: "Champions Cup Final",
                start_min: 45,
                dur_min: 120,
            },
            EpgProgram {
                title: "Post-Match Analysis",
                start_min: 165,
                dur_min: 75,
            },
        ],
    },
    TvChannel {
        number: 308,
        name: "Open Cinema 4K",
        category: "Movies",
        stream_url: "https://example.org/live/open-cinema.mpd",
        programs: &[
            EpgProgram {
                title: "Sintel Director's Cut",
                start_min: 0,
                dur_min: 75,
            },
            EpgProgram {
                title: "Tears of Steel 4K",
                start_min: 75,
                dur_min: 80,
            },
            EpgProgram {
                title: "Indie Shorts Showcase",
                start_min: 155,
                dur_min: 85,
            },
        ],
    },
    TvChannel {
        number: 412,
        name: "Lo-Fi Radio TV",
        category: "Music",
        stream_url: "rtsp://example.org:554/lofi-sessions",
        programs: &[
            EpgProgram {
                title: "Morning Synth",
                start_min: 0,
                dur_min: 120,
            },
            EpgProgram {
                title: "Kuala Lumpur Rain Mix",
                start_min: 120,
                dur_min: 120,
            },
        ],
    },
];

const CAST_DEVICES: [&str; 3] = [
    "Local Device",
    "Living Room TV · Chromecast",
    "Studio Apple TV · AirPlay",
];

fn is_valid_stream_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("rtsp://")
        || lower.starts_with("rtmp://")
        || lower.starts_with("udp://")
        || lower.starts_with("rtp://")
        || lower.starts_with("mms://")
}

fn play_stream_in_library(
    mut state: PlayerState,
    engine: Option<PlayerContext>,
    title: String,
    url: String,
) {
    let existing_idx = state
        .library
        .read()
        .iter()
        .position(|m| m.source_uri.as_deref() == Some(url.as_str()));
    let idx = if let Some(i) = existing_idx {
        i
    } else {
        let slug: String = title
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(18)
            .collect::<String>()
            .to_ascii_lowercase();
        let next_num = state.library.read().len();
        state.library.write().insert(
            0,
            MediaItem {
                id: format!("stream-{slug}-{next_num}"),
                title,
                subtitle: format!("Network Stream · {url}"),
                artist_or_studio: "Live / Network".to_string(),
                codec: "HLS / RTSP".to_string(),
                duration_secs: 3600,
                resume_pct: 0.0,
                watched: false,
                kind: MediaKind::Video,
                resolution: "LIVE".to_string(),
                source_uri: Some(url),
            },
        );
        0
    };
    play_item_at(state, engine, idx, None);
}

#[component]
pub fn LiveTvView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut category = use_signal(|| "All".to_string());
    let mut active_channel_idx = use_signal(|| 0usize);
    let mut stream_input =
        use_signal(|| "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8".to_string());
    let mut stream_history = use_signal(|| {
        vec![
            "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8".to_string(),
            "rtsp://stream.example.org:554/cam01".to_string(),
        ]
    });
    let mut cast_target = use_signal(|| CAST_DEVICES[0].to_string());
    let mut status_msg = use_signal(|| None::<String>);

    let visible: Vec<(usize, &TvChannel)> = CHANNELS
        .iter()
        .enumerate()
        .filter(|(_, ch)| category() == "All" || ch.category == category())
        .collect();

    let current_ch = CHANNELS[active_channel_idx().min(CHANNELS.len() - 1)];
    let px_per_min = 3u32;
    let total_w = 240 * px_per_min;
    let now_x = 82 * px_per_min;

    rsx! {
        div {
            class: "vlc-livetv-view",
            "data-testid": "vlc-livetv-view",
            tabindex: 0,
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::PageUp) => {
                        let cur = active_channel_idx();
                        active_channel_idx.set(if cur == 0 { CHANNELS.len() - 1 } else { cur - 1 });
                    }
                    Key::Named(NamedKey::PageDown) => {
                        active_channel_idx.set((active_channel_idx() + 1) % CHANNELS.len());
                    }
                    _ => {}
                }
            },

            div { class: "vlc-live-hero",
                div { style: "display: flex; align-items: center; gap: 12px;",
                    Radio { size: "22px" }
                    div { style: "display: flex; flex-direction: column; gap: 2px;",
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            strong { "CH {current_ch.number} · {current_ch.name}" }
                            Badge { variant: BadgeVariant::Primary, "LIVE" }
                            Badge { variant: BadgeVariant::Secondary, "{current_ch.category}" }
                        }
                        span { class: "vlc-media-sub vlc-bidi-ltr", "{current_ch.stream_url}" }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                    button {
                        class: "vlc-mini-btn",
                        r#type: "button",
                        onclick: move |_| {
                            let cur = active_channel_idx();
                            active_channel_idx.set(if cur == 0 { CHANNELS.len() - 1 } else { cur - 1 });
                        },
                        ChevronUp { size: "13px" }
                        span { "Prev Ch" }
                    }
                    button {
                        class: "vlc-mini-btn",
                        r#type: "button",
                        onclick: move |_| active_channel_idx.set((active_channel_idx() + 1) % CHANNELS.len()),
                        ChevronDown { size: "13px" }
                        span { "Next Ch" }
                    }
                    button {
                        class: "vlc-quick-open-btn",
                        r#type: "button",
                        onclick: move |_| {
                            play_stream_in_library(
                                state,
                                engine,
                                format!("CH {} · {}", current_ch.number, current_ch.name),
                                current_ch.stream_url.to_string(),
                            );
                            status_msg.set(Some(format!("Tuned to {} ({})", current_ch.name, cast_target())));
                        },
                        Play { size: "13px" }
                        span { "Watch Live" }
                    }
                }
            }

            if let Some(msg) = status_msg() {
                div { class: "vlc-notice-banner",
                    span { "{msg}" }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        onclick: move |_| status_msg.set(None),
                        "×"
                    }
                }
            }

            div { class: "vlc-filter-bar",
                div { class: "vlc-filter-group",
                    for cat in ["All", "News", "Sports", "Movies", "Music"] {
                        button {
                            key: "cat-{cat}",
                            r#type: "button",
                            class: if category() == cat { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                            onclick: move |_| category.set(cat.to_string()),
                            "{cat}"
                        }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 6px; flex-wrap: wrap;",
                    Cast { size: "14px" }
                    for dev in CAST_DEVICES {
                        button {
                            key: "cast-{dev}",
                            r#type: "button",
                            class: if cast_target() == dev { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                            onclick: move |_| cast_target.set(dev.to_string()),
                            "{dev}"
                        }
                    }
                }
            }

            div { class: "vlc-epg-shell", "data-testid": "epg-timeline-grid",
                div { class: "vlc-epg-scroll",
                    div {
                        class: "vlc-epg-canvas",
                        style: "width: {total_w + 170}px;",
                        div {
                            class: "vlc-epg-now-line",
                            style: "left: {170 + now_x}px;",
                        }
                        div { class: "vlc-epg-header-row",
                            div { class: "vlc-epg-ch-col", "Channel" }
                            div { class: "vlc-epg-time-col", style: "width: {total_w}px;",
                                for hr in 0..4u32 {
                                    span {
                                        key: "hr-{hr}",
                                        class: "vlc-epg-hour vlc-bidi-ltr",
                                        style: "left: {hr * 60 * px_per_min}px;",
                                        "{14 + hr:02}:00"
                                    }
                                }
                            }
                        }
                        for (idx, ch) in visible {
                            div {
                                key: "epg-{ch.number}",
                                class: if idx == active_channel_idx() { "vlc-epg-row vlc-epg-row-active" } else { "vlc-epg-row" },
                                button {
                                    class: "vlc-epg-ch-col vlc-epg-ch-btn",
                                    r#type: "button",
                                    onclick: move |_| active_channel_idx.set(idx),
                                    strong { "{ch.number}" }
                                    span { "{ch.name}" }
                                }
                                div { class: "vlc-epg-slots", style: "width: {total_w}px;",
                                    for prog in ch.programs {
                                        div {
                                            key: "{ch.number}-{prog.start_min}",
                                            class: "vlc-epg-slot",
                                            style: "left: {prog.start_min * px_per_min}px; width: {(prog.dur_min * px_per_min).saturating_sub(4)}px;",
                                            span { class: "vlc-epg-slot-title", "{prog.title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "vlc-settings-card",
                div { class: "vlc-eq-row",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        Globe { size: "15px" }
                        strong { "Open Network Stream (HLS / RTSP / DASH / M3U)" }
                    }
                }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                    input {
                        class: "vlc-text-input vlc-bidi-ltr",
                        r#type: "text",
                        value: "{stream_input}",
                        onfocus: move |_| state.input_focused.set(true),
                        onblur: move |_| state.input_focused.set(false),
                        oninput: move |evt| stream_input.set(evt.value()),
                        placeholder: "https://.../stream.m3u8 or rtsp://...",
                    }
                    button {
                        class: "vlc-quick-open-btn",
                        r#type: "button",
                        "data-testid": "open-stream-btn",
                        onclick: move |_| {
                            let url = stream_input().trim().to_string();
                            if !is_valid_stream_url(&url) {
                                status_msg.set(Some("Enter a valid stream URL (http://, https://, rtsp://, rtmp://, udp://)".to_string()));
                                return;
                            }
                            if !stream_history.read().contains(&url) {
                                stream_history.write().insert(0, url.clone());
                            }
                            let label = url
                                .rsplit('/')
                                .next()
                                .filter(|s| !s.is_empty())
                                .unwrap_or("Network Stream")
                                .to_string();
                            status_msg.set(Some(format!("Streaming: {url}")));
                            play_stream_in_library(state, engine, format!("Stream · {label}"), url);
                        },
                        Play { size: "13px" }
                        span { "Play Stream" }
                    }
                }
                div { class: "vlc-filter-group",
                    for hist in stream_history.read().clone() {
                        button {
                            key: "hist-{hist}",
                            r#type: "button",
                            class: "vlc-mini-btn vlc-bidi-ltr",
                            onclick: move |_| stream_input.set(hist.clone()),
                            "{hist}"
                        }
                    }
                }
            }
        }
    }
}
