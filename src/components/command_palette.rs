use crate::state::{use_player_state, MediaKind, NavSection, PlaybackEngine};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use dioxus_icons::lucide::{
    Download, Film, Music, Play, Radio, Search, Settings, SlidersHorizontal, Wrench, X,
};

#[component]
pub fn CommandPalette() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.command_open)() {
        return rsx! {};
    }

    let items = state.library.read().clone();

    rsx! {
        div {
            class: "vlc-modal-backdrop",
            "data-testid": "command-palette-backdrop",
            onclick: move |_| state.command_open.set(false),
            div {
                class: "vlc-command-modal",
                "data-testid": "command-palette",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "vlc-sheet-grabber-wrap vlc-cone-sheet-chrome",
                    div { class: "vlc-sheet-grabber" }
                }
                div { class: "vlc-eq-row", style: "margin-bottom: 10px;",
                    strong { "Quick Search & Commands" }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Close search",
                        onclick: move |_| state.command_open.set(false),
                        X { size: "15px" }
                    }
                }
                Command {
                    div { class: "vlc-cmd-search-bar",
                        span { class: "vlc-cmd-search-icon",
                            Search { size: "15px" }
                        }
                        CommandInput { placeholder: "Search videos, music, streams, or commands..." }
                        span { class: "vlc-cmd-esc-hint vlc-mono", "ESC" }
                    }
                    CommandList {
                        CommandEmpty { "No matching media or command." }
                        CommandGroup {
                            for (idx, item) in items.into_iter().enumerate() {
                                {
                                    let is_video = item.kind == MediaKind::Video;
                                    let title = item.title.clone();
                                    let res = item.resolution.clone();
                                    rsx! {
                                        CommandItem {
                                            key: "cmd-{item.id}",
                                            value: format!("{} {}", item.title, item.codec),
                                            on_select: move |_| {
                                                state.active_index.set(idx);
                                                state.position_secs.set(0.0);
                                                state.is_playing.set(true);
                                                state.stage_visible.set(true);
                                                if let Some(eng) = engine {
                                                    eng.play();
                                                }
                                                state.command_open.set(false);
                                            },
                                            div { class: "vlc-cmd-row",
                                                span { class: "vlc-cmd-icon",
                                                    if is_video {
                                                        Film { size: "14px" }
                                                    } else {
                                                        Music { size: "14px" }
                                                    }
                                                }
                                                span { class: "vlc-cmd-label", "{title}" }
                                                span { class: "vlc-cmd-meta vlc-mono", "{res}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        CommandGroup {
                            CommandItem {
                                value: "toggle play pause".to_string(),
                                on_select: move |_| {
                                    state.toggle_play();
                                    if let Some(eng) = engine {
                                        eng.toggle_play();
                                    }
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", Play { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Toggle Play / Pause" }
                                    span { class: "vlc-cmd-meta vlc-mono", "Space" }
                                }
                            }
                            CommandItem {
                                value: "open equalizer audio effects".to_string(),
                                on_select: move |_| {
                                    state.eq_open.toggle();
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", SlidersHorizontal { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Equalizer & Video Effects" }
                                    span { class: "vlc-cmd-meta vlc-mono", "Ctrl+E" }
                                }
                            }
                            CommandItem {
                                value: "customize player profiles bar".to_string(),
                                on_select: move |_| {
                                    state.customize_open.set(true);
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", Wrench { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Customize Player & Profiles" }
                                    span { class: "vlc-cmd-meta", "Profiles" }
                                }
                            }
                            CommandItem {
                                value: "open downloader yt-dlp".to_string(),
                                on_select: move |_| {
                                    state.navigate_to(NavSection::Downloads);
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", Download { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Open Media Downloader" }
                                    span { class: "vlc-cmd-meta", "yt-dlp" }
                                }
                            }
                            CommandItem {
                                value: "open live tv network streams".to_string(),
                                on_select: move |_| {
                                    state.navigate_to(NavSection::Network);
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", Radio { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Open Live TV & Network Streams" }
                                    span { class: "vlc-cmd-meta vlc-mono", "Ctrl+N" }
                                }
                            }
                            CommandItem {
                                value: "open settings preferences".to_string(),
                                on_select: move |_| {
                                    state.navigate_to(NavSection::Settings);
                                    state.command_open.set(false);
                                },
                                div { class: "vlc-cmd-row",
                                    span { class: "vlc-cmd-icon", Settings { size: "14px" } }
                                    span { class: "vlc-cmd-label", "Go to Settings" }
                                    span { class: "vlc-cmd-meta vlc-mono", "Ctrl+P" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
