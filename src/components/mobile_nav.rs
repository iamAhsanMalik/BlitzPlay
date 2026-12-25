use crate::state::{
    format_time, use_player_state, DownloadStatus, MediaKind, NavSection, PlaybackEngine,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Bookmark, Clock, Disc3, Download, Film, Folder, House, Languages, LayoutGrid, ListMusic,
    ListVideo, Moon, Music, Pause, Play, Radio, Settings, SkipForward, Sparkles, Sun, Wrench, X,
};

#[component]
pub fn MobileNavAndSheets() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let active = (state.active_section)();
    let more_open = (state.mobile_more_open)();
    let pinned = state.pinned_folders.read().clone();
    let theme_mode = (state.theme_mode)();
    let dir = (state.layout_dir)();

    let current = state.current_item();
    let playing = (state.is_playing)();
    let pos = (state.position_secs)();
    let dur = f64::from(current.duration_secs.max(1));
    let pct = (pos / dur * 100.0).clamp(0.0, 100.0);
    let total_items = state.library.read().len().max(1);
    let active_downloads = state
        .downloads
        .read()
        .iter()
        .filter(|d| {
            matches!(
                d.status,
                DownloadStatus::Downloading | DownloadStatus::Queued
            )
        })
        .count();

    let is_more_section = matches!(
        active,
        NavSection::Playlists
            | NavSection::Folders
            | NavSection::Network
            | NavSection::Recent
            | NavSection::Downloads
    );

    rsx! {
        // Mobile Native "More / Library" Bottom Sheet
        if more_open {
            div {
                class: "vlc-mobile-sheet-backdrop",
                "data-testid": "mobile-more-sheet",
                onclick: move |_| state.mobile_more_open.set(false),
                div {
                    class: "vlc-mobile-sheet",
                    onclick: move |evt| evt.stop_propagation(),
                    div { class: "vlc-sheet-grabber-wrap",
                        div { class: "vlc-sheet-grabber" }
                    }
                    div { class: "vlc-mobile-sheet-head",
                        span { class: "vlc-mobile-sheet-title", "Library & Tools" }
                        button {
                            class: "vlc-icon-btn",
                            r#type: "button",
                            aria_label: "Close Library sheet",
                            onclick: move |_| state.mobile_more_open.set(false),
                            X { size: "16px" }
                        }
                    }

                    div { class: "vlc-mobile-sheet-grid",
                        button {
                            class: if active == NavSection::Downloads { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Downloads);
                                state.mobile_more_open.set(false);
                            },
                            Download { size: "18px" }
                            span {
                                if active_downloads > 0 {
                                    "Downloads ({active_downloads})"
                                } else {
                                    "Downloads"
                                }
                            }
                        }
                        button {
                            class: if active == NavSection::Playlists { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Playlists);
                                state.mobile_more_open.set(false);
                            },
                            ListMusic { size: "18px" }
                            span { "Playlists" }
                        }
                        button {
                            class: if active == NavSection::Folders { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Folders);
                                state.mobile_more_open.set(false);
                            },
                            Folder { size: "18px" }
                            span { "Folders" }
                        }
                        button {
                            class: if active == NavSection::Network { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Network);
                                state.mobile_more_open.set(false);
                            },
                            Radio { size: "18px" }
                            span { "Live TV & Net" }
                        }
                        button {
                            class: if active == NavSection::Recent { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Recent);
                                state.mobile_more_open.set(false);
                            },
                            Clock { size: "18px" }
                            span { "Recent" }
                        }
                    }

                    if !pinned.is_empty() {
                        div { class: "vlc-mobile-sheet-section",
                            span { class: "vlc-menu-group-label", "Pinned Folders" }
                            div { class: "vlc-mobile-pin-row",
                                for folder in pinned {
                                    button {
                                        key: "mpin-{folder}",
                                        class: "vlc-chip-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            state.active_folder.set(folder.clone());
                                            state.navigate_to(NavSection::Folders);
                                            state.mobile_more_open.set(false);
                                        },
                                        Bookmark { size: "12px" }
                                        span { "{folder.rsplit('/').next().unwrap_or(&folder)}" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "vlc-mobile-sheet-section",
                        span { class: "vlc-menu-group-label", "Preferences & Tools" }
                        div { class: "vlc-mobile-pin-row",
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    let next = (state.theme_mode)().next();
                                    state.theme_mode.set(next);
                                },
                                if theme_mode == crate::theme::ThemeMode::Light {
                                    Sun { size: "13px" }
                                } else {
                                    Moon { size: "13px" }
                                }
                                span { "Theme: {theme_mode.label()}" }
                            }
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    let cur = state.settings.read().language.clone();
                                    let next = match cur.as_str() {
                                        "English (US)" => "Urdu (PK)",
                                        "Urdu (PK)" => "Bahasa Melayu",
                                        "Bahasa Melayu" => "Arabic (RTL)",
                                        _ => "English (US)",
                                    };
                                    state.settings.write().language = next.to_string();
                                    state.show_osd("Language", next);
                                },
                                Languages { size: "13px" }
                                span { "{state.settings.read().language}" }
                            }
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    let next = (state.layout_dir)().toggle();
                                    state.layout_dir.set(next);
                                },
                                span { if dir.as_attr() == "rtl" { "Dir: RTL" } else { "Dir: LTR" } }
                            }
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    state.mobile_more_open.set(false);
                                    state.customize_open.set(true);
                                },
                                Wrench { size: "13px" }
                                span { "Customize" }
                            }
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    state.mobile_more_open.set(false);
                                    state.onboarding_open.set(true);
                                },
                                Sparkles { size: "13px" }
                                span { "Setup" }
                            }
                        }
                    }
                }
            }
        }

        // Mobile App-Like Mini-Player Bar (docked above bottom tab bar on <= 768px)
        div {
            class: "vlc-mobile-miniplayer",
            "data-testid": "mobile-miniplayer",
            div { class: "vlc-mobile-mini-progress",
                div {
                    class: "vlc-mobile-mini-progress-fill",
                    style: "width: {pct:.1}%;",
                }
            }
            div { class: "vlc-mobile-mini-row",
                button {
                    class: "vlc-mobile-mini-info",
                    r#type: "button",
                    onclick: move |_| {
                        state.stage_visible.set(true);
                        if (state.active_section)() == NavSection::Settings {
                            state.navigate_to(NavSection::Home);
                        }
                    },
                    span { class: "vlc-mobile-mini-art",
                        if current.kind == MediaKind::Video {
                            Film { size: "15px" }
                        } else {
                            Disc3 { size: "15px" }
                        }
                    }
                    div { class: "vlc-mobile-mini-meta",
                        span { class: "vlc-mobile-mini-title", "{current.title}" }
                        span { class: "vlc-mobile-mini-sub vlc-mono",
                            "{format_time(pos as u32)} / {format_time(current.duration_secs)} · {current.resolution}"
                        }
                    }
                }
                div { class: "vlc-mobile-mini-controls",
                    button {
                        class: "vlc-mobile-mini-play",
                        r#type: "button",
                        aria_label: if playing { "Pause" } else { "Play" },
                        onclick: move |_| {
                            state.toggle_play();
                            if let Some(eng) = engine {
                                eng.toggle_play();
                            }
                        },
                        if playing { Pause { size: "16px" } } else { Play { size: "16px" } }
                    }
                    button {
                        class: "vlc-icon-btn vlc-mobile-mini-btn",
                        r#type: "button",
                        aria_label: "Next track",
                        onclick: move |_| {
                            let next = ((state.active_index)() + 1) % total_items;
                            state.active_index.set(next);
                            state.position_secs.set(0.0);
                            if let Some(eng) = engine {
                                eng.play_next();
                            }
                        },
                        SkipForward { size: "16px" }
                    }
                    button {
                        class: if (state.queue_open)() { "vlc-icon-btn vlc-icon-btn-active vlc-mobile-mini-btn" } else { "vlc-icon-btn vlc-mobile-mini-btn" },
                        r#type: "button",
                        aria_label: "Open playback queue",
                        onclick: move |_| state.queue_open.toggle(),
                        ListVideo { size: "16px" }
                    }
                }
            }
        }

        // Native Mobile Bottom Tab Bar (visible <= 768px)
        nav {
            class: "vlc-mobile-tabbar",
            "data-testid": "mobile-bottom-nav",
            aria_label: "Mobile navigation",
            button {
                class: if active == NavSection::Home { "vlc-mob-tab vlc-mob-tab-active" } else { "vlc-mob-tab" },
                r#type: "button",
                onclick: move |_| {
                    state.mobile_more_open.set(false);
                    state.navigate_to(NavSection::Home);
                },
                House { size: "18px" }
                span { "Home" }
            }
            button {
                class: if active == NavSection::Videos { "vlc-mob-tab vlc-mob-tab-active" } else { "vlc-mob-tab" },
                r#type: "button",
                onclick: move |_| {
                    state.mobile_more_open.set(false);
                    state.navigate_to(NavSection::Videos);
                },
                Film { size: "18px" }
                span { "Videos" }
            }
            button {
                class: if active == NavSection::Music { "vlc-mob-tab vlc-mob-tab-active" } else { "vlc-mob-tab" },
                r#type: "button",
                onclick: move |_| {
                    state.mobile_more_open.set(false);
                    state.navigate_to(NavSection::Music);
                },
                Music { size: "18px" }
                span { "Music" }
            }
            button {
                class: if more_open || is_more_section { "vlc-mob-tab vlc-mob-tab-active" } else { "vlc-mob-tab" },
                r#type: "button",
                "data-testid": "mobile-tab-more",
                onclick: move |_| state.mobile_more_open.toggle(),
                span { class: "vlc-mob-tab-icon-wrap",
                    LayoutGrid { size: "18px" }
                    if active_downloads > 0 {
                        span { class: "vlc-mob-badge", "{active_downloads}" }
                    }
                }
                span { "Library" }
            }
            button {
                class: if active == NavSection::Settings { "vlc-mob-tab vlc-mob-tab-active" } else { "vlc-mob-tab" },
                r#type: "button",
                onclick: move |_| {
                    state.mobile_more_open.set(false);
                    state.navigate_to(NavSection::Settings);
                },
                Settings { size: "18px" }
                span { "Settings" }
            }
        }
    }
}
