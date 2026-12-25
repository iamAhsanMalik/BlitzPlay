use crate::state::{
    format_time, use_player_state, BookmarkItem, PlaybackEngine, PlayerControlId, StageMode,
};
use dioxus::prelude::*;
use dioxus_blitzplay::core::AbLoop;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Bookmark, Camera, Captions, FastForward, Gauge, ListVideo, Maximize2, Minimize2, Pause, Play,
    Repeat, Rewind, Shuffle, SkipBack, SkipForward, SlidersHorizontal, Square, Volume2, VolumeX,
    Wrench,
};

#[component]
pub fn PlayerBar() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut vol_scrubbing = use_signal(|| false);
    let mut last_nonzero_vol = use_signal(|| 100.0_f64);
    let mut vol_bar_width = use_signal(|| 96.0_f64);
    let mut seek_scrubbing = use_signal(|| false);
    let mut seek_bar_width = use_signal(|| 420.0_f64);
    let current = state.current_item();
    let playing = (state.is_playing)();
    let pos = (state.position_secs)();
    let dur = f64::from(current.duration_secs.max(1));
    let pct = (pos / dur * 100.0).clamp(0.0, 100.0);
    let vol = (state.volume_pct)();
    let max_vol = f64::from(state.settings.read().max_volume_pct.max(100));
    let bar_style = state.settings.read().volume_bar_style;
    let total_items = state.library.read().len();
    let bookmarks = state.bookmarks.read().clone();
    let profiles = state.profiles.read().clone();
    let active_prof = profiles
        .get((state.active_profile_idx)())
        .cloned()
        .unwrap_or_else(|| profiles[0].clone());
    // Blitz (dioxus-native) does not dispatch pointer-drag `oninput` on transparent
    // `<input type="range">` overlays. Pass pointer events through to the host box
    // on `native` so pointer scrubbing handles clicks and drags seamlessly.
    let range_overlay_class = if cfg!(feature = "native") {
        "vlc-range-overlay vlc-range-overlay-native-passthrough"
    } else {
        "vlc-range-overlay"
    };

    let render_control = move |ctrl: PlayerControlId| -> Element {
        match ctrl {
            PlayerControlId::Prev => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Previous track",
                    onclick: move |_| {
                        let cur = (state.active_index)();
                        let prev = if cur == 0 { total_items.saturating_sub(1) } else { cur - 1 };
                        state.active_index.set(prev);
                        state.position_secs.set(0.0);
                        if let Some(eng) = engine {
                            eng.play_prev();
                        }
                    },
                    SkipBack { size: "15px" }
                }
            },
            PlayerControlId::Back10 => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Backward 10 seconds",
                    title: "Back 10s",
                    onclick: move |_| {
                        let target = ((state.position_secs)() - 10.0).max(0.0);
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
                    },
                    Rewind { size: "14px" }
                }
            },
            PlayerControlId::Play => rsx! {
                button {
                    class: "vlc-play-btn",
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
            },
            PlayerControlId::Fwd10 => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Forward 10 seconds",
                    title: "Forward 10s",
                    onclick: move |_| {
                        let target = ((state.position_secs)() + 10.0).min(dur);
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
                    },
                    FastForward { size: "14px" }
                }
            },
            PlayerControlId::Next => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Next track",
                    onclick: move |_| {
                        let next = ((state.active_index)() + 1) % total_items.max(1);
                        state.active_index.set(next);
                        state.position_secs.set(0.0);
                        if let Some(eng) = engine {
                            eng.play_next();
                        }
                    },
                    SkipForward { size: "15px" }
                }
            },
            PlayerControlId::Stop => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Stop playback",
                    onclick: move |_| {
                        state.is_playing.set(false);
                        state.position_secs.set(0.0);
                        if let Some(eng) = engine {
                            eng.stop();
                        }
                    },
                    Square { size: "13px" }
                }
            },
            PlayerControlId::Shuffle => rsx! {
                button {
                    class: if (state.queue_shuffle)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Toggle shuffle",
                    onclick: move |_| state.queue_shuffle.toggle(),
                    Shuffle { size: "14px" }
                }
            },
            PlayerControlId::Repeat => rsx! {
                button {
                    class: if (state.repeat_mode)() != crate::state::RepeatMode::Off { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Cycle repeat mode",
                    title: "{(state.repeat_mode)().label()}",
                    onclick: move |_| {
                        let next = (state.repeat_mode)().next();
                        state.repeat_mode.set(next);
                        if let Some(eng) = engine {
                            eng.cycle_repeat();
                        }
                    },
                    Repeat { size: "14px" }
                }
            },
            PlayerControlId::Speed => rsx! {
                button {
                    class: "vlc-chip-btn vlc-mono",
                    r#type: "button",
                    aria_label: "Cycle playback speed",
                    onclick: move |_| {
                        let cur = (state.playback_speed)();
                        let next = if cur < 1.2 { 1.25 } else if cur < 1.45 { 1.5 } else if cur < 1.9 { 2.0 } else { 1.0 };
                        state.playback_speed.set(next);
                        if let Some(eng) = engine {
                            eng.set_speed(next);
                        }
                    },
                    Gauge { size: "12px" }
                    span { "{(state.playback_speed)():.2}x" }
                }
            },
            PlayerControlId::AbLoop => rsx! {
                button {
                    class: if (state.loop_a)().is_some() { "vlc-chip-btn vlc-chip-btn-active vlc-mono" } else { "vlc-chip-btn vlc-mono" },
                    r#type: "button",
                    aria_label: "Toggle A-B Loop",
                    onclick: move |_| {
                        if (state.loop_a)().is_none() {
                            state.loop_a.set(Some((state.position_secs)()));
                        } else if (state.loop_b)().is_none() {
                            state.loop_b.set(Some(((state.position_secs)() + 30.0).min(dur)));
                        } else {
                            state.loop_a.set(None);
                            state.loop_b.set(None);
                        }
                        if let Some(eng) = engine {
                            eng.set_ab_loop(AbLoop {
                                a_secs: (state.loop_a)(),
                                b_secs: (state.loop_b)(),
                            });
                        }
                    },
                    "A-B"
                }
            },
            PlayerControlId::Snapshot => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Take video snapshot",
                    onclick: move |_| {
                        let fmt = state.settings.read().snapshot_format.clone();
                        state.show_osd(
                            "Snapshot",
                            format!("Saved ({fmt}) at {}", format_time((state.position_secs)() as u32)),
                        );
                    },
                    Camera { size: "14px" }
                }
            },
            PlayerControlId::Bookmark => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Add bookmark at current time",
                    onclick: move |_| {
                        let t = (state.position_secs)() as u32;
                        state.bookmarks.write().push(BookmarkItem {
                            label: format!("Bookmark {}", format_time(t)),
                            time_secs: t,
                        });
                    },
                    Bookmark { size: "14px" }
                }
            },
            PlayerControlId::Subtitles => rsx! {
                button {
                    class: if (state.subtitles_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    "data-testid": "player-btn-subtitles",
                    aria_label: "Subtitles and Audio",
                    onclick: move |_| {
                        state.subtitles_open.toggle();
                        if (state.subtitles_open)() {
                            state.eq_open.set(false);
                        }
                    },
                    Captions { size: "15px" }
                }
            },
            PlayerControlId::Effects => rsx! {
                button {
                    class: if (state.eq_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    "data-testid": "player-btn-effects",
                    aria_label: "Equalizer",
                    onclick: move |_| {
                        state.eq_open.toggle();
                        if (state.eq_open)() {
                            state.subtitles_open.set(false);
                        }
                    },
                    SlidersHorizontal { size: "15px" }
                }
            },
            PlayerControlId::Queue => rsx! {
                button {
                    class: if (state.queue_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Toggle Queue",
                    onclick: move |_| {
                        state.queue_open.toggle();
                        if (state.queue_open)() {
                            state.eq_open.set(false);
                            state.subtitles_open.set(false);
                        }
                    },
                    ListVideo { size: "15px" }
                }
            },
            PlayerControlId::MiniPlayer => rsx! {
                button {
                    class: if (state.mini_player)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Mini player",
                    onclick: move |_| {
                        state.mini_player.toggle();
                        if (state.mini_player)() {
                            state.stage_mode.set(StageMode::MiniPlayer);
                        } else {
                            state.stage_mode.set(StageMode::Embedded);
                        }
                    },
                    Minimize2 { size: "14px" }
                }
            },
            PlayerControlId::Fullscreen => rsx! {
                button {
                    class: if (state.stage_mode)() == StageMode::Fullscreen { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    aria_label: "Fullscreen",
                    onclick: move |_| {
                        let next = if (state.stage_mode)() == StageMode::Fullscreen {
                            StageMode::Embedded
                        } else {
                            StageMode::Fullscreen
                        };
                        state.stage_mode.set(next);
                    },
                    Maximize2 { size: "14px" }
                }
            },
        }
    };

    rsx! {
        footer {
            class: "vlc-player-bar",
            "data-testid": "player-control-bar",
            aria_label: "Playback controls",

            // Left Zone (driven by active Juxtopposed Profile)
            div { class: "vlc-jux-transport-left",
                for ctrl in active_prof.left.iter().copied() {
                    {render_control(ctrl)}
                }
            }

            // Center: Continuous Scrubbable Seek Bar with DM Mono timecodes & bookmark ticks
            div { class: "vlc-jux-seek-wrap",
                span { class: "vlc-bidi-ltr vlc-seek-time vlc-mono", "data-testid": "player-timecode",
                    "{format_time(pos as u32)}"
                }
                div {
                    class: "vlc-jux-seek-bar",
                    onmounted: move |evt| {
                        spawn(async move {
                            if let Ok(rect) = evt.get_client_rect().await {
                                let w = rect.width();
                                if w > 20.0 {
                                    seek_bar_width.set(w);
                                }
                            }
                        });
                    },
                    onmousedown: move |evt| {
                        seek_scrubbing.set(true);
                        let w = (seek_bar_width)().max(1.0);
                        let ratio = (evt.element_coordinates().x / w).clamp(0.0, 1.0);
                        let target = ratio * dur;
                        state.seek(target);
                        if let Some(eng) = engine {
                            eng.seek(target);
                        }
                    },
                    onmousemove: move |evt| {
                        if (seek_scrubbing)() {
                            let w = (seek_bar_width)().max(1.0);
                            let ratio = (evt.element_coordinates().x / w).clamp(0.0, 1.0);
                            let target = ratio * dur;
                            state.seek(target);
                            if let Some(eng) = engine {
                                eng.seek(target);
                            }
                        }
                    },
                    onmouseup: move |_| seek_scrubbing.set(false),
                    onmouseleave: move |_| seek_scrubbing.set(false),
                    div {
                        class: "vlc-jux-seek-fill",
                        style: "width: {pct:.2}%;",
                    }
                    div {
                        class: "vlc-jux-seek-playhead",
                        style: "left: {pct:.2}%;",
                    }
                    for bm in bookmarks {
                        div {
                            key: "sbm-{bm.time_secs}",
                            class: "vlc-jux-seek-tick",
                            style: "left: {(f64::from(bm.time_secs) / dur * 100.0).clamp(0.0, 100.0):.2}%;",
                            title: "{bm.label}",
                        }
                    }
                    input {
                        class: "{range_overlay_class}",
                        r#type: "range",
                        min: "0",
                        max: "{current.duration_secs}",
                        step: "1",
                        value: "{pos as u32}",
                        aria_label: "Seek position",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                state.seek(v);
                                if let Some(eng) = engine {
                                    eng.seek(v);
                                }
                            }
                        },
                    }
                }
                span { class: "vlc-bidi-ltr vlc-seek-time vlc-mono",
                    "{format_time(current.duration_secs)}"
                }
            }

            // Right Zone: Continuous Cone/Bar Volume + Profile Tools + Customize Trigger
            div { class: "vlc-right-controls",
                div { class: "vlc-cone-vol-wrap",
                    button {
                        class: "vlc-icon-btn vlc-vol-mute-btn",
                        r#type: "button",
                        aria_label: if vol <= 0.1 { "Unmute" } else { "Mute" },
                        title: if vol <= 0.1 { "Unmute (M)" } else { "Mute (M)" },
                        onclick: move |_| {
                            let next = if (state.volume_pct)() > 0.1 {
                                last_nonzero_vol.set((state.volume_pct)());
                                0.0
                            } else {
                                (last_nonzero_vol)().max(10.0)
                            };
                            state.set_volume(next);
                            if let Some(eng) = engine {
                                eng.set_volume(next);
                            }
                        },
                        if vol <= 0.1 { VolumeX { size: "15px" } } else { Volume2 { size: "15px" } }
                    }
                    div {
                        class: "vlc-cone-vol-slider-box",
                        "data-testid": "cone-volume-slider",
                        onmounted: move |evt| {
                            spawn(async move {
                                if let Ok(rect) = evt.get_client_rect().await {
                                    let w = rect.width();
                                    if w > 24.0 {
                                        vol_bar_width.set(w);
                                    }
                                }
                            });
                        },
                        onmousedown: move |evt| {
                            vol_scrubbing.set(true);
                            let w = (vol_bar_width)().max(1.0);
                            let ratio = (evt.element_coordinates().x / w).clamp(0.0, 1.0);
                            let next = (ratio * max_vol).round();
                            if next > 0.1 {
                                last_nonzero_vol.set(next);
                            }
                            state.set_volume(next);
                            if let Some(eng) = engine {
                                eng.set_volume(next);
                            }
                        },
                        onmousemove: move |evt| {
                            if (vol_scrubbing)() {
                                let w = (vol_bar_width)().max(1.0);
                                let ratio = (evt.element_coordinates().x / w).clamp(0.0, 1.0);
                                let next = (ratio * max_vol).round();
                                if next > 0.1 {
                                    last_nonzero_vol.set(next);
                                }
                                state.set_volume(next);
                                if let Some(eng) = engine {
                                    eng.set_volume(next);
                                }
                            }
                        },
                        onmouseup: move |_| vol_scrubbing.set(false),
                        onmouseleave: move |_| vol_scrubbing.set(false),
                        onwheel: move |evt| {
                            evt.prevent_default();
                            let dy = evt.delta().strip_units().y;
                            let step = if dy < 0.0 { 5.0 } else { -5.0 };
                            let next = ((state.volume_pct)() + step).clamp(0.0, max_vol).round();
                            if next > 0.1 {
                                last_nonzero_vol.set(next);
                            }
                            state.set_volume(next);
                            if let Some(eng) = engine {
                                eng.set_volume(next);
                            }
                        },
                        if bar_style {
                            div { class: "vlc-vol-flat-track",
                                div {
                                    class: if vol > 150.0 {
                                        "vlc-vol-flat-fill vlc-vol-danger"
                                    } else if vol > 100.0 {
                                        "vlc-vol-flat-fill vlc-vol-boost"
                                    } else {
                                        "vlc-vol-flat-fill"
                                    },
                                    style: "width: {(vol / max_vol * 100.0).clamp(0.0, 100.0):.1}%;",
                                }
                                div {
                                    class: "vlc-vol-unity-tick",
                                    style: "left: {(100.0 / max_vol * 100.0):.1}%;",
                                }
                            }
                        } else {
                            div { class: "vlc-vol-ramp",
                                for i in 1..=12usize {
                                    {
                                        let bar_pct = (i as f64 / 12.0) * max_vol;
                                        let active = vol + 0.5 >= bar_pct;
                                        let height_px = 6 + (i - 1) * 16 / 11;
                                        let zone_class = if !active {
                                            "vlc-vol-ramp-bar"
                                        } else if bar_pct > 150.0 {
                                            "vlc-vol-ramp-bar vlc-vol-ramp-danger"
                                        } else if bar_pct > 100.0 {
                                            "vlc-vol-ramp-bar vlc-vol-ramp-boost"
                                        } else {
                                            "vlc-vol-ramp-bar vlc-vol-ramp-normal"
                                        };
                                        rsx! {
                                            span {
                                                key: "vb-{i}",
                                                class: "{zone_class}",
                                                style: "height: {height_px}px;",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        input {
                            class: "{range_overlay_class}",
                            r#type: "range",
                            min: "0",
                            max: "{max_vol as u32}",
                            step: "1",
                            value: "{vol as u32}",
                            aria_label: "Volume level",
                            oninput: move |evt| {
                                if let Ok(v) = evt.value().parse::<f64>() {
                                    if v > 0.1 {
                                        last_nonzero_vol.set(v);
                                    }
                                    state.set_volume(v);
                                    if let Some(eng) = engine {
                                        eng.set_volume(v);
                                    }
                                }
                            },
                        }
                    }
                    span {
                        class: if vol > 150.0 {
                            "vlc-bidi-ltr vlc-vol-readout vlc-mono vlc-vol-text-danger"
                        } else if vol > 100.0 {
                            "vlc-bidi-ltr vlc-vol-readout vlc-mono vlc-vol-text-boost"
                        } else {
                            "vlc-bidi-ltr vlc-vol-readout vlc-mono"
                        },
                        "{vol:.0}%"
                    }
                }

                for ctrl in active_prof.right.iter().copied() {
                    {render_control(ctrl)}
                }

                button {
                    class: if (state.customize_open)() { "vlc-icon-btn vlc-icon-btn-active" } else { "vlc-icon-btn" },
                    r#type: "button",
                    "data-testid": "player-btn-customize",
                    aria_label: "Customize Player",
                    title: "Customize Player ({active_prof.name})",
                    onclick: move |_| state.customize_open.toggle(),
                    Wrench { size: "13px" }
                }
            }
        }
    }
}
