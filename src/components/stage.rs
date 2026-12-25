use crate::components::downloads_view::DownloadsView;
use crate::components::folders_view::FoldersView;
use crate::components::home_hub::HomeHub;
use crate::components::live_tv_view::LiveTvView;
use crate::components::music_view::MusicView;
use crate::components::playlists_view::PlaylistsView;
use crate::components::recent_view::RecentView;
use crate::components::settings_view::SettingsView;
use crate::components::video_stage::VideoStage;
use crate::components::videos_view::VideosView;
use crate::state::{use_player_state, NavSection};
use dioxus::prelude::*;
use dioxus_icons::lucide::{Eye, EyeOff};

#[component]
pub fn MainStage() -> Element {
    let mut state = use_player_state();
    let section = (state.active_section)();
    let stage_open = (state.stage_visible)();
    let is_settings = section == NavSection::Settings;

    // Keying the scroll container by active section resets scrollTop to 0
    // cleanly across both Web and Blitz Native whenever the user switches views.
    rsx! {
        main {
            key: "stage-{section.label()}",
            class: "vlc-stage",
            div { class: "vlc-stage-header",
                div { class: "vlc-stage-title-row",
                    h1 { class: "vlc-stage-title", "{section.label()}" }
                    if !is_settings {
                        span { class: "vlc-stage-crumb", "Library / {section.label()}" }
                    }
                }
                if !is_settings {
                    button {
                        class: if stage_open { "vlc-chip-btn vlc-chip-btn-active" } else { "vlc-chip-btn" },
                        r#type: "button",
                        "data-testid": "toggle-video-stage-btn",
                        onclick: move |_| state.stage_visible.toggle(),
                        if stage_open {
                            EyeOff { size: "13px" }
                            span { "Hide Player Stage" }
                        } else {
                            Eye { size: "13px" }
                            span { "Show Player Stage" }
                        }
                    }
                }
            }

            if !is_settings && stage_open {
                VideoStage {}
            }

            match section {
                NavSection::Home => rsx! { HomeHub {} },
                NavSection::Videos => rsx! { VideosView {} },
                NavSection::Music => rsx! { MusicView {} },
                NavSection::Playlists => rsx! { PlaylistsView {} },
                NavSection::Folders => rsx! { FoldersView {} },
                NavSection::Network => rsx! { LiveTvView {} },
                NavSection::Recent => rsx! { RecentView {} },
                NavSection::Downloads => rsx! { DownloadsView {} },
                NavSection::Settings => rsx! { SettingsView {} },
            }
        }
    }
}
