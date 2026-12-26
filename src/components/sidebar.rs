use crate::state::{use_player_state, NavSection};
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bookmark, Clock, Download, Film, Folder, House, ListMusic, Music, Radio, Settings,
};

#[component]
pub fn LibrarySidebar() -> Element {
    let mut state = use_player_state();
    let collapsed = (state.sidebar_collapsed)();
    let active = (state.active_section)();
    let pinned = state.pinned_folders.read().clone();

    let sections = [
        NavSection::Home,
        NavSection::Videos,
        NavSection::Music,
        NavSection::Playlists,
        NavSection::Folders,
        NavSection::Network,
        NavSection::Recent,
        NavSection::Downloads,
        NavSection::Settings,
    ];

    #[cfg(all(
        feature = "native",
        not(feature = "desktop"),
        not(any(target_os = "android", target_os = "ios"))
    ))]
    let native_win = dioxus::native::use_window();

    rsx! {
        aside {
            class: if collapsed { "vlc-sidebar vlc-sidebar-collapsed" } else { "vlc-sidebar" },
            "data-testid": "vlc-sidebar",
            onmousedown: move |_| {
                #[cfg(feature = "desktop")]
                {
                    dioxus::desktop::window().drag();
                }
                #[cfg(all(feature = "native", not(feature = "desktop"), not(any(target_os = "android", target_os = "ios"))))]
                {
                    let _ = native_win.drag_window();
                }
            },
            nav { aria_label: "Library navigation", class: "vlc-sidebar-nav",
                onmousedown: move |evt| evt.stop_propagation(),
                for section in sections {
                    button {
                        key: "{section.label()}",
                        class: if active == section { "vlc-nav-item vlc-nav-item-active" } else { "vlc-nav-item" },
                        r#type: "button",
                        "data-testid": "nav-{section.label().to_lowercase()}",
                        title: "{section.label()}",
                        onclick: move |_| state.navigate_to(section),
                        match section {
                            NavSection::Home => rsx! { House { size: "16px" } },
                            NavSection::Videos => rsx! { Film { size: "16px" } },
                            NavSection::Music => rsx! { Music { size: "16px" } },
                            NavSection::Playlists => rsx! { ListMusic { size: "16px" } },
                            NavSection::Folders => rsx! { Folder { size: "16px" } },
                            NavSection::Network => rsx! { Radio { size: "16px" } },
                            NavSection::Recent => rsx! { Clock { size: "16px" } },
                            NavSection::Downloads => rsx! { Download { size: "16px" } },
                            NavSection::Settings => rsx! { Settings { size: "16px" } },
                        }
                        if !collapsed {
                            span { "{section.label()}" }
                        }
                    }
                }

                if !collapsed && !pinned.is_empty() {
                    div { class: "vlc-sidebar-pins",
                        span { class: "vlc-sidebar-pins-label", "Pinned" }
                        for folder in pinned {
                            button {
                                key: "pin-{folder}",
                                class: "vlc-nav-item vlc-pin-item",
                        onmousedown: move |evt| evt.stop_propagation(),
                                r#type: "button",
                                onclick: move |_| {
                                    state.active_folder.set(folder.clone());
                                    state.navigate_to(NavSection::Folders);
                                },
                                Bookmark { size: "13px" }
                                span { class: "vlc-pin-text", "{folder.rsplit('/').next().unwrap_or(&folder)}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
