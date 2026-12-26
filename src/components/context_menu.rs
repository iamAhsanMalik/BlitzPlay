use crate::state::{
    format_time, play_next_item, play_prev_item, stop_playback_with_engine,
    toggle_mute_with_engine, toggle_play_current, use_player_state, BookmarkItem, PlaybackEngine,
    StageMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Bookmark, Camera, Captions, EyeOff, FastForward, Maximize2, Pause, Play, Rewind, SkipBack,
    SkipForward, SlidersHorizontal, Square, Volume2, VolumeX, Wrench,
};

#[component]
pub fn ContextMenu() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.context_menu_open)() {
        return rsx! {};
    }

    let (mx, my) = (state.context_menu_pos)();
    let pos_style = format!(
        "left: clamp(8px, {mx:.0}px, calc(100vw - 292px)); top: clamp(8px, {my:.0}px, calc(100vh - 460px));"
    );
    let playing = (state.is_playing)();
    let muted = (state.volume_pct)() <= 0.1;

    rsx! {
        div {
            class: "vlc-menu-clickaway",
            onclick: move |_| state.context_menu_open.set(false),
        }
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
                        let was_playing = (state.is_playing)();
                        toggle_play_current(state, engine);
                        let now_playing = (state.is_playing)();
                        if now_playing != was_playing {
                            state.show_osd("Space", if now_playing { "Play" } else { "Pause" });
                        }
                        state.context_menu_open.set(false);
                    },
                    if playing { Pause { size: "14px" } } else { Play { size: "14px" } }
                    span { class: "vlc-menu-text", if playing { "Pause" } else { "Play" } }
                    span { class: "vlc-menu-kbd vlc-mono", "Space" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        stop_playback_with_engine(state, engine);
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
                        play_prev_item(state, engine);
                        state.show_osd("P", "Previous Track");
                        state.context_menu_open.set(false);
                    },
                    SkipBack { size: "14px" }
                    span { class: "vlc-menu-text", "Previous Track" }
                    span { class: "vlc-menu-kbd vlc-mono", "P" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        play_next_item(state, engine);
                        state.show_osd("N", "Next Track");
                        state.context_menu_open.set(false);
                    },
                    SkipForward { size: "14px" }
                    span { class: "vlc-menu-text", "Next Track" }
                    span { class: "vlc-menu-kbd vlc-mono", "N" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        let target = ((state.position_secs)() - 10.0).max(0.0);
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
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
                        let dur = f64::from(state.current_item().duration_secs.max(1));
                        let target = ((state.position_secs)() + 10.0).min(dur);
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
                        state.show_osd("→", "+10s");
                        state.context_menu_open.set(false);
                    },
                    FastForward { size: "14px" }
                    span { class: "vlc-menu-text", "Jump Forward 10s" }
                    span { class: "vlc-menu-kbd vlc-mono", "→" }
                }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        let new_vol = toggle_mute_with_engine(state, engine);
                        state.show_osd("M", if new_vol <= 0.1 { "Muted".to_string() } else { format!("Volume {new_vol:.0}%") });
                        state.context_menu_open.set(false);
                    },
                    if muted { VolumeX { size: "14px" } } else { Volume2 { size: "14px" } }
                    span { class: "vlc-menu-text", if muted { "Unmute" } else { "Mute" } }
                    span { class: "vlc-menu-kbd vlc-mono", "M" }
                }

                div { class: "vlc-menu-divider" }
                button {
                    class: "vlc-menu-row",
                    r#type: "button",
                    onclick: move |_| {
                        state.subtitles_open.set(true);
                        state.eq_open.set(false);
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
                        state.subtitles_open.set(false);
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
