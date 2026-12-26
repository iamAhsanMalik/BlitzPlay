use crate::components::waveform::WaveformScrubber;
use crate::state::{format_time, play_item_at, use_player_state, MediaKind, PlaybackEngine};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{Disc3, Music, Play, Shuffle};

#[component]
pub fn MusicView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let items = state.library.read().clone();
    let audio_items: Vec<(usize, _)> = items
        .into_iter()
        .enumerate()
        .filter(|(_, item)| item.kind == MediaKind::Audio)
        .collect();

    let current = state.current_item();
    let hero_idx = if current.kind == MediaKind::Audio {
        (state.active_index)()
    } else {
        audio_items.first().map(|(i, _)| *i).unwrap_or(0)
    };
    let hero = state
        .library
        .read()
        .get(hero_idx)
        .cloned()
        .unwrap_or(current);

    if audio_items.is_empty() {
        return rsx! {
            div { class: "vlc-music-view", "data-testid": "vlc-music-view",
                div { class: "vlc-empty-state", "data-testid": "music-empty-state",
                    Disc3 { size: "36px" }
                    p { class: "vlc-media-title", "No music tracks in your library yet" }
                    p { class: "vlc-media-sub", "Open or drop audio files (MP3, FLAC, WAV, OGG, M4A) to start listening." }
                }
            }
        };
    }

    rsx! {
        div { class: "vlc-music-view", "data-testid": "vlc-music-view",
            div { class: "vlc-album-hero",
                div { class: "vlc-album-hero-art",
                    Disc3 { size: "48px" }
                }
                div { class: "vlc-album-hero-body",
                    div { class: "vlc-eq-row",
                        Badge { variant: BadgeVariant::Primary, "{hero.resolution}" }
                        span { class: "vlc-media-sub", "{hero.codec}" }
                    }
                    h2 { class: "vlc-album-hero-title", "{hero.title}" }
                    span { class: "vlc-media-sub", "{hero.artist_or_studio} · {hero.subtitle}" }
                    WaveformScrubber {
                        track_id: hero.id.to_string(),
                        position_secs: if (state.active_index)() == hero_idx { (state.position_secs)() } else { 62.0 },
                        duration_secs: hero.duration_secs,
                        on_seek: move |secs| {
                            if (state.active_index)() != hero_idx {
                                play_item_at(state, engine, hero_idx, Some(secs));
                            } else {
                                state.seek(secs);
                                if let Some(eng) = engine {
                                    eng.seek(secs);
                                }
                            }
                        },
                    }
                    div { class: "vlc-card-actions",
                        button {
                            class: "vlc-quick-open-btn",
                            r#type: "button",
                            onclick: move |_| {
                                play_item_at(state, engine, hero_idx, None);
                            },
                            Play { size: "14px" }
                            span { "Play Album" }
                        }
                        button {
                            class: "vlc-mini-btn",
                            r#type: "button",
                            onclick: move |_| {
                                state.queue_shuffle.set(true);
                                let cur_idx = (state.active_index)();
                                if let Some((next_idx, _)) = audio_items
                                    .iter()
                                    .find(|(i, _)| *i != cur_idx)
                                    .or_else(|| audio_items.first())
                                {
                                    play_item_at(state, engine, *next_idx, None);
                                    state.show_osd("Shuffle", "Shuffling Music Library");
                                }
                            },
                            Shuffle { size: "13px" }
                            span { "Shuffle Mix" }
                        }
                    }
                }
            }

            Tabs { default_value: "tracks".to_string(),
                TabList {
                    TabTrigger { value: "tracks".to_string(), index: 0usize, "Tracks" }
                    TabTrigger { value: "albums".to_string(), index: 1usize, "Albums" }
                    TabTrigger { value: "artists".to_string(), index: 2usize, "Artists" }
                    TabTrigger { value: "genres".to_string(), index: 3usize, "Genres" }
                    TabTrigger { value: "playlists".to_string(), index: 4usize, "Playlists" }
                }

                TabContent { value: "tracks".to_string(), index: 0usize,
                    div { class: "vlc-track-list",
                        for (idx, item) in audio_items.clone() {
                            button {
                                key: "trk-{item.id}",
                                r#type: "button",
                                class: if (state.active_index)() == idx { "vlc-track-row vlc-queue-item-active" } else { "vlc-track-row" },
                                onclick: move |_| {
                                    play_item_at(state, engine, idx, None);
                                },
                                div { style: "display: flex; align-items: center; gap: 10px;",
                                    Music { size: "15px" }
                                    div { style: "display: flex; flex-direction: column;",
                                        span { class: "vlc-media-title", "{item.title}" }
                                        span { class: "vlc-media-sub", "{item.artist_or_studio} · {item.codec}" }
                                    }
                                }
                                span { class: "vlc-bidi-ltr vlc-media-sub", "{format_time(item.duration_secs)}" }
                            }
                        }
                    }
                }

                TabContent { value: "albums".to_string(), index: 1usize,
                    div { class: "vlc-album-rail",
                        for (idx, item) in audio_items.clone() {
                            button {
                                key: "alb-{item.id}",
                                r#type: "button",
                                class: "vlc-album-card",
                                onclick: move |_| {
                                    play_item_at(state, engine, idx, None);
                                },
                                div { class: "vlc-album-art", Disc3 { size: "32px" } }
                                span { class: "vlc-media-title", "{item.title}" }
                                span { class: "vlc-media-sub", "{item.artist_or_studio}" }
                            }
                        }
                    }
                }

                TabContent { value: "artists".to_string(), index: 2usize,
                    div { class: "vlc-track-list",
                        {
                            let mut seen_artists: Vec<(String, usize, usize)> = Vec::new();
                            for (idx, item) in &audio_items {
                                if let Some(entry) = seen_artists.iter_mut().find(|(name, _, _)| name == &item.artist_or_studio) {
                                    entry.2 += 1;
                                } else {
                                    seen_artists.push((item.artist_or_studio.clone(), *idx, 1));
                                }
                            }
                            rsx! {
                                for (artist_name, first_idx, count) in seen_artists {
                                    button {
                                        key: "art-{artist_name}",
                                        r#type: "button",
                                        class: "vlc-track-row",
                                        onclick: move |_| play_item_at(state, engine, first_idx, None),
                                        span { class: "vlc-media-title", "{artist_name}" }
                                        Badge { variant: BadgeVariant::Secondary, "{count} tracks" }
                                    }
                                }
                            }
                        }
                    }
                }

                TabContent { value: "genres".to_string(), index: 3usize,
                    div { class: "vlc-filter-group",
                        for genre in ["Synthwave", "Lo-Fi Beats", "Acoustic Live", "Hi-Res FLAC", "Soundtracks"] {
                            span { key: "{genre}", class: "vlc-chip vlc-chip-active", "{genre}" }
                        }
                    }
                }

                TabContent { value: "playlists".to_string(), index: 4usize,
                    div { class: "vlc-track-list",
                        for pl in state.playlists.read().clone() {
                            {
                                let first_id = pl.item_ids.first().cloned();
                                let track_count = pl.item_ids.len();
                                rsx! {
                                    button {
                                        key: "mpl-{pl.id}",
                                        r#type: "button",
                                        class: "vlc-track-row",
                                        onclick: move |_| {
                                            if let Some(ref fid) = first_id {
                                                if let Some(idx) = state.library.read().iter().position(|m| &m.id == fid) {
                                                    play_item_at(state, engine, idx, None);
                                                }
                                            }
                                        },
                                        span { class: "vlc-media-title", "{pl.name}" }
                                        span { class: "vlc-media-sub", "{track_count} tracks" }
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
