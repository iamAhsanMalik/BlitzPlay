use crate::state::{
    compute_seek_target, default_player_profiles, effective_duration_secs, format_time,
    normalize_ab_loop, play_next_item, play_prev_item, seek_relative_with_engine,
    set_volume_with_engine, stop_playback_with_engine, switch_stream_quality,
    toggle_mute_with_engine, toggle_play_current, use_player_state, BookmarkItem, PlaybackEngine,
    PlayerControlId, StageMode,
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
    let mut vol_bar_rect = use_signal(|| (0.0_f64, 96.0_f64));
    let mut vol_bar_el: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);
    let mut seek_scrubbing = use_signal(|| false);
    let mut seek_bar_rect = use_signal(|| (0.0_f64, 420.0_f64));
    let mut seek_bar_el: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);
    let current = state.current_item();
    let is_network_stream = current.is_network_stream();
    let playing = (state.is_playing)();
    let pos = (state.position_secs)();
    let dur = effective_duration_secs(state, engine).max(1.0);
    let pct = (pos / dur * 100.0).clamp(0.0, 100.0);
    let active_quality = (state.stream_quality)();
    let eng_status = engine.map(|e| (e.state)().status);
    let bg_loading_msg: Option<String> = if let Some(msg) = (state.stream_loading_status)() {
        Some(msg)
    } else if matches!(
        eng_status,
        Some(dioxus_blitzplay::core::PlaybackStatus::Buffering)
    ) {
        Some("Buffering stream...".to_string())
    } else if matches!(
        eng_status,
        Some(dioxus_blitzplay::core::PlaybackStatus::Loading)
    ) {
        Some("Loading stream...".to_string())
    } else {
        None
    };
    let vol = (state.volume_pct)();
    let max_vol = f64::from(state.settings.read().max_volume_pct.max(100));
    let bar_style = state.settings.read().volume_bar_style;
    let bookmarks = state.bookmarks.read().clone();
    let profiles = state.profiles.read().clone();
    let active_prof = profiles
        .get((state.active_profile_idx)())
        .cloned()
        .unwrap_or_else(|| {
            profiles
                .first()
                .cloned()
                .unwrap_or_else(|| default_player_profiles().remove(0))
        });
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
                        play_prev_item(state, engine);
                    },
                    SkipBack { size: "15px" }
                }
            },
            PlayerControlId::Back10 => rsx! {
                button {
                    class: "vlc-icon-btn vlc-seek-step-btn",
                    r#type: "button",
                    "data-testid": "player-btn-back10",
                    aria_label: "Backward 10 seconds",
                    title: "Back 10s (Shift+←, ← for -5s)",
                    onclick: move |_| {
                        seek_relative_with_engine(state, engine, -10.0);
                    },
                    Rewind { size: "13px" }
                    span { class: "vlc-seek-step-tag vlc-mono", "10" }
                }
            },
            PlayerControlId::Play => rsx! {
                button {
                    class: "vlc-play-btn",
                    r#type: "button",
                    aria_label: if playing { "Pause" } else { "Play" },
                    onclick: move |_| {
                        toggle_play_current(state, engine);
                    },
                    if playing { Pause { size: "16px" } } else { Play { size: "16px" } }
                }
            },
            PlayerControlId::Fwd10 => rsx! {
                button {
                    class: "vlc-icon-btn vlc-seek-step-btn",
                    r#type: "button",
                    "data-testid": "player-btn-fwd10",
                    aria_label: "Forward 10 seconds",
                    title: "Forward 10s (Shift+→, → for +5s)",
                    onclick: move |_| {
                        seek_relative_with_engine(state, engine, 10.0);
                    },
                    FastForward { size: "13px" }
                    span { class: "vlc-seek-step-tag vlc-mono", "10" }
                }
            },
            PlayerControlId::Next => rsx! {
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Next track",
                    onclick: move |_| {
                        play_next_item(state, engine);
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
                        stop_playback_with_engine(state, engine);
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
                        let cur_pos = (state.position_secs)();
                        let cur_dur = f64::from(state.current_item().duration_secs.max(1));
                        let (next_a, next_b) = match ((state.loop_a)(), (state.loop_b)()) {
                            (None, _) => normalize_ab_loop(Some(cur_pos), None, cur_dur),
                            (Some(a), None) => normalize_ab_loop(Some(a), Some(cur_pos), cur_dur),
                            (Some(_), Some(_)) => (None, None),
                        };
                        state.loop_a.set(next_a);
                        state.loop_b.set(next_b);
                        if let Some(eng) = engine {
                            eng.set_ab_loop(AbLoop {
                                a_secs: next_a,
                                b_secs: next_b,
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
                            state.stage_visible.set(true);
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
                        let entered = crate::state::toggle_fullscreen(state);
                        state.show_osd("F", if entered { "Fullscreen" } else { "Windowed" });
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
                    "data-testid": "player-seek-bar",
                    onmounted: move |evt| {
                        let mounted = evt.data();
                        seek_bar_el.set(Some(mounted.clone()));
                        spawn(async move {
                            if let Ok(rect) = mounted.get_client_rect().await {
                                if rect.width() > 20.0 {
                                    seek_bar_rect.set((rect.origin.x, rect.width()));
                                }
                            }
                        });
                    },
                    onresize: move |_| {
                        if let Some(el) = seek_bar_el.read().clone() {
                            spawn(async move {
                                if let Ok(rect) = el.get_client_rect().await {
                                    if rect.width() > 20.0 {
                                        seek_bar_rect.set((rect.origin.x, rect.width()));
                                    }
                                }
                            });
                        }
                    },
                    onmousedown: move |evt| {
                        seek_scrubbing.set(true);
                        let client_x = evt.client_coordinates().x;
                        let elem_x = evt.element_coordinates().x;
                        let live_dur = effective_duration_secs(state, engine).max(1.0);
                        if let Some(el) = seek_bar_el.read().clone() {
                            spawn(async move {
                                let (origin_x, w) = match el.get_client_rect().await {
                                    Ok(rect) if rect.width() > 20.0 => {
                                        seek_bar_rect.set((rect.origin.x, rect.width()));
                                        (rect.origin.x, rect.width())
                                    }
                                    _ => (seek_bar_rect)(),
                                };
                                let local_x = if origin_x > 0.0 || client_x >= origin_x {
                                    client_x - origin_x
                                } else {
                                    elem_x
                                };
                                let target = compute_seek_target(local_x, w.max(1.0), live_dur);
                                state.seek(target);
                                if let Some(eng) = engine {
                                    eng.seek(target);
                                }
                            });
                        } else {
                            let (origin_x, w) = (seek_bar_rect)();
                            let local_x = if origin_x > 0.0 { client_x - origin_x } else { elem_x };
                            let target = compute_seek_target(local_x, w.max(1.0), live_dur);
                            state.seek(target);
                            if let Some(eng) = engine {
                                eng.seek(target);
                            }
                        }
                    },
                    onmousemove: move |evt| {
                        if (seek_scrubbing)() {
                            let (origin_x, w) = (seek_bar_rect)();
                            let client_x = evt.client_coordinates().x;
                            let local_x = if origin_x > 0.0 {
                                client_x - origin_x
                            } else {
                                evt.element_coordinates().x
                            };
                            let live_dur = effective_duration_secs(state, engine).max(1.0);
                            let target = compute_seek_target(local_x, w.max(1.0), live_dur);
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
                        "data-testid": "player-seek-input",
                        r#type: "range",
                        min: "0",
                        max: "{dur.round() as u32}",
                        step: "1",
                        value: "{pos as u32}",
                        aria_label: "Seek position",
                        onmousedown: move |evt| evt.stop_propagation(),
                        onmousemove: move |evt| evt.stop_propagation(),
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f64>() {
                                let live_dur = effective_duration_secs(state, engine).max(1.0);
                                let safe = if live_dur > 0.5 {
                                    v.clamp(0.0, (live_dur - 0.25).max(0.0))
                                } else {
                                    v.max(0.0)
                                };
                                state.seek(safe);
                                if let Some(eng) = engine {
                                    eng.seek(safe);
                                }
                            }
                        },
                    }
                }
                span { class: "vlc-bidi-ltr vlc-seek-time vlc-mono", "data-testid": "player-duration",
                    "{format_time(dur.round() as u32)}"
                }
                if let Some(msg) = bg_loading_msg {
                    button {
                        class: "vlc-player-loading-pill",
                        r#type: "button",
                        "data-testid": "player-bar-loading-pill",
                        title: "Click to view Now Playing stage",
                        onclick: move |_| {
                            state.stage_visible.set(true);
                            if (state.stage_mode)() == StageMode::Library {
                                state.stage_mode.set(StageMode::Embedded);
                            }
                        },
                        span { class: "vlc-spinner-sm" }
                        span { class: "vlc-player-loading-text", "{msg}" }
                    }
                }
            }

            // Right Zone: Continuous Cone/Bar Volume + Profile Tools + Customize Trigger
            div { class: "vlc-right-controls",
                div { class: "vlc-cone-vol-wrap",
                    button {
                        class: "vlc-icon-btn vlc-vol-mute-btn",
                        r#type: "button",
                        aria_label: "Mute toggle",
                        title: if vol <= 0.1 { "Unmute (M)" } else { "Mute (M)" },
                        onclick: move |_| {
                            toggle_mute_with_engine(state, engine);
                        },
                        if vol <= 0.1 { VolumeX { size: "15px" } } else { Volume2 { size: "15px" } }
                    }
                    div {
                        class: "vlc-cone-vol-slider-box",
                        "data-testid": "cone-volume-slider",
                        onmounted: move |evt| {
                            let mounted = evt.data();
                            vol_bar_el.set(Some(mounted.clone()));
                            spawn(async move {
                                if let Ok(rect) = mounted.get_client_rect().await {
                                    if rect.width() > 24.0 {
                                        vol_bar_rect.set((rect.origin.x, rect.width()));
                                    }
                                }
                            });
                        },
                        onresize: move |_| {
                            if let Some(el) = vol_bar_el.read().clone() {
                                spawn(async move {
                                    if let Ok(rect) = el.get_client_rect().await {
                                        if rect.width() > 24.0 {
                                            vol_bar_rect.set((rect.origin.x, rect.width()));
                                        }
                                    }
                                });
                            }
                        },
                        onmousedown: move |evt| {
                            vol_scrubbing.set(true);
                            let client_x = evt.client_coordinates().x;
                            let elem_x = evt.element_coordinates().x;
                            let (origin_x, w) = (vol_bar_rect)();
                            let local_x = if origin_x > 0.0 { client_x - origin_x } else { elem_x };
                            let ratio = (local_x / w.max(1.0)).clamp(0.0, 1.0);
                            let next = (ratio * max_vol).round();
                            if next > 0.1 {
                                state.last_nonzero_vol.set(next);
                            }
                            set_volume_with_engine(state, engine, next);
                        },
                        onmousemove: move |evt| {
                            if (vol_scrubbing)() {
                                let (origin_x, w) = (vol_bar_rect)();
                                let local_x = if origin_x > 0.0 {
                                    evt.client_coordinates().x - origin_x
                                } else {
                                    evt.element_coordinates().x
                                };
                                let ratio = (local_x / w.max(1.0)).clamp(0.0, 1.0);
                                let next = (ratio * max_vol).round();
                                if next > 0.1 {
                                    state.last_nonzero_vol.set(next);
                                }
                                set_volume_with_engine(state, engine, next);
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
                                state.last_nonzero_vol.set(next);
                            }
                            set_volume_with_engine(state, engine, next);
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
                                        let height_px = 4 + (i - 1) * 12 / 11;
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
                                        state.last_nonzero_vol.set(v);
                                    }
                                    set_volume_with_engine(state, engine, v);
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

                if is_network_stream {
                    button {
                        class: "vlc-chip-btn vlc-mono",
                        r#type: "button",
                        "data-testid": "player-bar-quality-btn",
                        aria_label: "Cycle stream quality",
                        title: "Stream quality: {active_quality} (click to cycle)",
                        onclick: move |_| {
                            let cur = (state.stream_quality)();
                            let presets = crate::web_media::STREAM_QUALITY_PRESETS;
                            let idx = presets.iter().position(|(id, _)| *id == cur).unwrap_or(0);
                            let next = presets[(idx + 1) % presets.len()].0;
                            switch_stream_quality(state, engine, next);
                        },
                        "{active_quality}"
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
