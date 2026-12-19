use crate::state::{use_player_state, NavSection};
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Film, Folder, House, ListMusic, Moon, Music, PanelLeft, Radio, Settings, Sun,
};

#[component]
pub fn LibrarySidebar() -> Element {
    let mut state = use_player_state();
    let collapsed = (state.sidebar_collapsed)();
    let active = (state.active_section)();
    let is_dark = (state.dark_mode)();

    let sections = [
        NavSection::Home,
        NavSection::Videos,
        NavSection::Music,
        NavSection::Playlists,
        NavSection::Folders,
        NavSection::Network,
        NavSection::Settings,
    ];

    rsx! {
        aside {
            class: if collapsed { "vlc-sidebar vlc-sidebar-collapsed" } else { "vlc-sidebar" },
            nav { aria_label: "Library navigation", style: "display: flex; flex-direction: column; gap: 4px; flex: 1;",
                div { class: "vlc-brand-row",
                    if !collapsed {
                        span { class: "vlc-brand",
                            span { class: "vlc-cone-dot" }
                            span { "VLC UI" }
                        }
                    }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Toggle sidebar",
                        onclick: move |_| state.sidebar_collapsed.toggle(),
                        PanelLeft { size: "16px" }
                    }
                }
                for section in sections {
                    button {
                        key: "{section.label()}",
                        class: if active == section { "vlc-nav-item vlc-nav-item-active" } else { "vlc-nav-item" },
                        r#type: "button",
                        onclick: move |_| state.active_section.set(section),
                        match section {
                            NavSection::Home => rsx! { House { size: "16px" } },
                            NavSection::Videos => rsx! { Film { size: "16px" } },
                            NavSection::Music => rsx! { Music { size: "16px" } },
                            NavSection::Playlists => rsx! { ListMusic { size: "16px" } },
                            NavSection::Folders => rsx! { Folder { size: "16px" } },
                            NavSection::Network => rsx! { Radio { size: "16px" } },
                            NavSection::Settings => rsx! { Settings { size: "16px" } },
                        }
                        if !collapsed {
                            span { "{section.label()}" }
                        }
                    }
                }
            }
            button {
                class: "vlc-nav-item",
                r#type: "button",
                aria_label: "Toggle color theme",
                onclick: move |_| state.dark_mode.toggle(),
                if is_dark {
                    Sun { size: "16px" }
                } else {
                    Moon { size: "16px" }
                }
                if !collapsed {
                    span {
                        if is_dark { "Light Theme" } else { "Dark Theme" }
                    }
                }
            }
        }
    }
}
