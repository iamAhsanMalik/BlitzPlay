use crate::state::{use_player_state, NavSection};
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bookmark, Clock, Download, Film, Folder, House, Languages, LayoutGrid, ListMusic, Moon, Music,
    Radio, Settings, Sparkles, Sun, Wrench, X,
};

#[component]
pub fn MobileNavAndSheets() -> Element {
    let mut state = use_player_state();
    let active = (state.active_section)();
    let more_open = (state.mobile_more_open)();
    let pinned = state.pinned_folders.read().clone();
    let theme_mode = (state.theme_mode)();
    let dir = (state.layout_dir)();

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
                        button {
                            class: if active == NavSection::Downloads { "vlc-mobile-sheet-tile vlc-mobile-sheet-tile-active" } else { "vlc-mobile-sheet-tile" },
                            r#type: "button",
                            onclick: move |_| {
                                state.navigate_to(NavSection::Downloads);
                                state.mobile_more_open.set(false);
                            },
                            Download { size: "18px" }
                            span { "Downloads" }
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
                LayoutGrid { size: "18px" }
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
