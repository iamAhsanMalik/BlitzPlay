use crate::state::{format_time, use_player_state, BookmarkItem, PlaybackEngine, StageMode};
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bookmark, Camera, Captions, EyeOff, FastForward, Maximize2, Play, Rewind, SlidersHorizontal,
    Square, Wrench,
};

#[component]
pub fn ContextMenu() -> Element {
    let mut state = use_player_state();
    if !(state.context_menu_open)() {
        return rsx! {};
    }

    let (mx, my) = (state.context_menu_pos)();
    let pos_style = format!(
        "left: clamp(8px, {mx:.0}px, calc(100vw - 292px)); top: clamp(8px, {my:.0}px, calc(100vh - 380px));"
    );

    rsx! {
        div {
            class: "vlc-menu-clickaway",
            onclick: move |_| state.context_menu_open.set(false),
            div {
                class: "vlc-context-menu",
                "data-testid": "vlc-context-menu",
                role: "menu",
                style: "{pos_style}",
                onclick: move |evt| evt.stop_propagation(),

                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.toggle_play();
                        state.show_osd("Space", if (state.is_playing)() { "Play" } else { "Pause" });
                        state.context_menu_open.set(false);
                    },
                    Play { size: "14px" }
                    span { class: "vlc-menu-text", if (state.is_playing)() { "Pause" } else { "Play" } }
                    span { class: "vlc-menu-kbd vlc-mono", "Space" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.is_playing.set(false);
                        state.position_secs.set(0.0);
                        state.show_osd("S", "Stopped");
                        state.context_menu_open.set(false);
                    },
                    Square { size: "14px" }
                    span { class: "vlc-menu-text", "Stop" }
                    span { class: "vlc-menu-kbd vlc-mono", "S" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.seek((state.position_secs)() - 10.0);
                        state.show_osd("←", "-10s");
                        state.context_menu_open.set(false);
                    },
                    Rewind { size: "14px" }
                    span { class: "vlc-menu-text", "Jump Backward 10s" }
                    span { class: "vlc-menu-kbd vlc-mono", "←" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.seek((state.position_secs)() + 10.0);
                        state.show_osd("→", "+10s");
                        state.context_menu_open.set(false);
                    },
                    FastForward { size: "14px" }
                    span { class: "vlc-menu-text", "Jump Forward 10s" }
                    span { class: "vlc-menu-kbd vlc-mono", "→" }
                }

                div { class: "vlc-menu-divider" }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.subtitles_open.set(true);
                        state.context_menu_open.set(false);
                    },
                    Captions { size: "14px" }
                    span { class: "vlc-menu-text", "Audio & Subtitle Tracks" }
                    span { class: "vlc-menu-kbd vlc-mono", "V" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.eq_open.set(true);
                        state.context_menu_open.set(false);
                    },
                    SlidersHorizontal { size: "14px" }
                    span { class: "vlc-menu-text", "Equalizer & Video Effects" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        let t = (state.position_secs)() as u32;
                        state.bookmarks.write().push(BookmarkItem {
                            label: format!("Bookmark {}", format_time(t)),
                            time_secs: t,
                        });
                        state.show_osd("Ctrl+B", format!("Bookmarked {}", format_time(t)));
                        state.context_menu_open.set(false);
                    },
                    Bookmark { size: "14px" }
                    span { class: "vlc-menu-text", "Add Bookmark Here" }
                    span { class: "vlc-menu-kbd vlc-mono", "Ctrl+B" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        let fmt = state.settings.read().snapshot_format.clone();
                        state.show_osd("Shift+S", format!("Snapshot ({fmt})"));
                        state.context_menu_open.set(false);
                    },
                    Camera { size: "14px" }
                    span { class: "vlc-menu-text", "Take Snapshot" }
                    span { class: "vlc-menu-kbd vlc-mono", "Shift+S" }
                }

                div { class: "vlc-menu-divider" }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.customize_open.set(true);
                        state.context_menu_open.set(false);
                    },
                    Wrench { size: "14px" }
                    span { class: "vlc-menu-text", "Customize Player..." }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.hide_ui.toggle();
                        state.context_menu_open.set(false);
                    },
                    EyeOff { size: "14px" }
                    span { class: "vlc-menu-text", if (state.hide_ui)() { "Show Interface" } else { "Hide Interface" } }
                    span { class: "vlc-menu-kbd vlc-mono", "Ctrl+\\" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        let next = if (state.stage_mode)() == StageMode::Fullscreen {
                            StageMode::Embedded
                        } else {
                            StageMode::Fullscreen
                        };
                        state.stage_mode.set(next);
                        state.context_menu_open.set(false);
                    },
                    Maximize2 { size: "14px" }
                    span { class: "vlc-menu-text", "Toggle Fullscreen" }
                    span { class: "vlc-menu-kbd vlc-mono", "F" }
                }
            }
        }
    }
}
