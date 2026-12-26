use crate::components::{
    command_palette::CommandPalette,
    cone_menu::ConeMenu,
    context_menu::ContextMenu,
    customize_player::CustomizePlayerModal,
    eq_popover::EqualizerPopover,
    mobile_nav::MobileNavAndSheets,
    onboarding_wizard::OnboardingWizard,
    perf_hud::PerfHud,
    player_bar::PlayerBar,
    queue_drawer::QueueDrawer,
    sidebar::LibrarySidebar,
    stage::MainStage,
    subtitles_panel::SubtitlesPanel,
    topbar::{TopBar, WindowResizeHandles},
    video_stage::VideoStage,
};
use crate::state::{format_time, NavSection, PlaybackEngine, PlayerState, RepeatMode, StageMode};
use dioxus::html::HasFileData;
use dioxus::prelude::*;
use dioxus_blitzplay::core::PlaybackStatus;
use dioxus_blitzplay::{use_player, Player};
use dioxus_icons::lucide::{Upload, X};

mod components;
mod effects;
mod state;
mod storage;
mod theme;
mod updater;
mod web_media;

#[cfg(not(target_arch = "wasm32"))]
fn register_bundled_bin_dir_on_path() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let current = std::env::var_os("PATH").unwrap_or_default();
            let mut paths: Vec<std::path::PathBuf> = std::env::split_paths(&current).collect();
            if !paths.iter().any(|p| p == dir) {
                paths.insert(0, dir.to_path_buf());
                if let Ok(joined) = std::env::join_paths(paths) {
                    std::env::set_var("PATH", joined);
                }
            }
        }
    }
}

#[cfg(all(target_os = "android", feature = "native"))]
#[no_mangle]
pub fn android_main(android_app: dioxus_native::AndroidApp) {
    dioxus_native::set_android_app(android_app);
    dioxus_native::launch(App);
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    register_bundled_bin_dir_on_path();

    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, WindowBuilder};
        let window = WindowBuilder::new()
            .with_title("BlitzPlay")
            .with_decorations(false)
            .with_resizable(true);
        let config = Config::new().with_window(window).with_menu(None);
        dioxus::LaunchBuilder::desktop()
            .with_cfg(config)
            .launch(App);
    }
    #[cfg(all(feature = "native", not(feature = "desktop")))]
    {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            use dioxus::native::{Config, WindowAttributes};
            let attrs = WindowAttributes::default()
                .with_title("BlitzPlay")
                .with_decorations(false)
                .with_resizable(true);
            let config = Config::new().with_window_attributes(attrs);
            dioxus::native::launch_cfg(App, vec![], vec![Box::new(config)]);
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            dioxus::native::launch(App);
        }
    }
    #[cfg(not(any(feature = "desktop", feature = "native")))]
    {
        dioxus::launch(App);
    }
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: dioxus_components::THEME }
        document::Stylesheet { href: asset!("/assets/vlc.css") }
        document::Stylesheet { href: asset!("/assets/blitz-compat.css") }
        document::Stylesheet { href: asset!("/assets/polish.css") }
        Player::Root { class: "vlc-engine-root",
            AppShell {}
        }
    }
}

#[component]
fn AppShell() -> Element {
    let mut state = use_context_provider(PlayerState::new);
    let engine = use_player();

    // Silently check GitHub Releases for a newer BlitzPlay player build on launch
    #[cfg(not(test))]
    use_future(move || async move {
        if state.settings.read().auto_updates {
            crate::state::trigger_update_check(state, false);
        }
    });

    // Hydrate persisted state from IndexedDB on Web/WASM (native hydrates synchronously in PlayerState::new)
    #[cfg(target_arch = "wasm32")]
    let mut storage_ready = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    use_future(move || async move {
        if let Some(saved) = crate::storage::load_web_state().await {
            state.apply_persisted_state(saved);
        }
        storage_ready.set(true);
    });

    // Persist library, Recent history, resume progress, saved streams, playlists, bookmarks & theme
    #[cfg(not(test))]
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        if !(storage_ready)() {
            return;
        }
        let snapshot = state.snapshot_persisted_state();
        #[cfg(target_arch = "wasm32")]
        {
            spawn(async move {
                crate::storage::save_web_state(snapshot).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            crate::storage::save_native_state(&snapshot);
        }
    });

    // Track previous engine status to edge-trigger PlaybackStatus::Ended auto-advance cleanly
    let mut prev_status = use_signal(|| PlaybackStatus::Idle);

    // Sync real engine telemetry (position, duration, resume_pct, status) on native mpv builds into UI state
    use_effect(move || {
        let eng_state = (engine.state)();
        if eng_state.source.is_some() {
            if eng_state.position_secs.is_finite() && eng_state.position_secs >= 0.0 {
                state.position_secs.set(eng_state.position_secs);
            }
            if eng_state.duration_secs.is_finite() && eng_state.duration_secs > 0.5 {
                let dur_u32 = eng_state.duration_secs.round() as u32;
                let idx = (state.active_index)();
                let pct =
                    (eng_state.position_secs / eng_state.duration_secs * 100.0).clamp(0.0, 100.0);
                let remember = state.settings.read().remember_playback_pos;
                let needs_update = state.library.read().get(idx).is_some_and(|m| {
                    m.duration_secs != dur_u32
                        || (remember && (m.resume_pct - pct).abs() >= 1.0)
                        || (pct >= 95.0 && !m.watched)
                });
                if needs_update {
                    if let Some(item) = state.library.write().get_mut(idx) {
                        item.duration_secs = dur_u32;
                        if remember {
                            item.resume_pct = pct;
                        }
                        if pct >= 95.0 {
                            item.watched = true;
                        }
                    }
                }
            }
            let was_ended = prev_status() == PlaybackStatus::Ended;
            let is_resolving = (state.stream_loading_status)()
                .as_deref()
                .is_some_and(|s| s.starts_with("Resolving"));
            match eng_state.status {
                PlaybackStatus::Playing => {
                    if !is_resolving && (state.stream_loading_status)().is_some() {
                        state.stream_loading_status.set(None);
                    }
                    if !(state.is_playing)() {
                        state.is_playing.set(true);
                    }
                }
                PlaybackStatus::Paused | PlaybackStatus::Idle | PlaybackStatus::Error => {
                    if !is_resolving
                        && eng_state.status != PlaybackStatus::Idle
                        && (state.stream_loading_status)().is_some()
                    {
                        state.stream_loading_status.set(None);
                    }
                    if (state.is_playing)() {
                        state.is_playing.set(false);
                    }
                }
                PlaybackStatus::Ended => {
                    if !was_ended {
                        let idx = (state.active_index)();
                        if let Some(item) = state.library.write().get_mut(idx) {
                            item.watched = true;
                            item.resume_pct = 100.0;
                        }
                        if (state.sleep_timer)() == "End of media" {
                            state.is_playing.set(false);
                            state.sleep_timer.set("Off".to_string());
                            state.sleep_timer_remaining_secs.set(None);
                            engine.pause();
                            state.show_osd("Sleep", "Playback paused at end of media");
                        } else {
                            match (state.repeat_mode)() {
                                RepeatMode::One => {
                                    state.position_secs.set(0.0);
                                    state.is_playing.set(true);
                                    engine.seek(0.0);
                                    engine.play();
                                }
                                RepeatMode::All => {
                                    crate::state::play_next_item(state, Some(engine));
                                }
                                RepeatMode::Off => {
                                    let autoplay = state.settings.read().autoplay_next;
                                    let total = state.library.read().len();
                                    let shuffle = (state.queue_shuffle)();
                                    if autoplay && total > 1 && (shuffle || idx + 1 < total) {
                                        crate::state::play_next_item(state, Some(engine));
                                    } else {
                                        state.is_playing.set(false);
                                    }
                                }
                            }
                        }
                    }
                }
                PlaybackStatus::Loading | PlaybackStatus::Buffering => {}
            }
            if prev_status() != eng_state.status {
                prev_status.set(eng_state.status);
            }
        }
    });

    // Native 1-second sleep timer ticker (single persistent background ticker thread)
    #[cfg(not(target_arch = "wasm32"))]
    use_future(move || async move {
        let mut ticker = NativeSecondTicker::start();
        loop {
            ticker.next_tick().await;
            if let Some(rem) = (state.sleep_timer_remaining_secs)() {
                if rem <= 1 {
                    state.sleep_timer_remaining_secs.set(None);
                    state.sleep_timer.set("Off".to_string());
                    state.is_playing.set(false);
                    engine.pause();
                    state.show_osd("Sleep", "Sleep timer expired — playback paused");
                } else {
                    state.sleep_timer_remaining_secs.set(Some(rem - 1));
                }
            }
        }
    });

    // Surface any libmpv / engine error directly in the OSD so playback issues are never silent
    use_effect(move || {
        if let Some(err) = (engine.last_error)() {
            state.show_osd("Engine Error", err);
        }
    });

    // Sync BlitzPlay playback controls -> HTML5 <video>/<audio> on Web/WASM
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let cur = state.current_item();
        let is_playing = (state.is_playing)();
        let vol = (state.volume_pct)();
        let muted = vol <= 0.1;
        let speed = (state.playback_speed)();
        let is_yt_embed = cur
            .source_uri
            .as_deref()
            .and_then(crate::web_media::web_embed_url)
            .is_some();
        let has_web_src = cur
            .source_uri
            .as_deref()
            .is_some_and(crate::web_media::is_web_playable_uri);
        if is_yt_embed {
            crate::web_media::sync_yt_embed(is_playing, vol, muted, speed);
        } else if has_web_src {
            let el_id = if cur.kind == crate::state::MediaKind::Audio {
                crate::web_media::WEB_AUDIO_ELEMENT_ID
            } else {
                crate::web_media::WEB_VIDEO_ELEMENT_ID
            };
            crate::web_media::sync_media_element(el_id, is_playing, vol, muted, speed);
        }
    });

    // Smooth playback timer (honoring playback_speed, A-B loop, RepeatMode) + active download progress tick on Web/WASM
    #[cfg(target_arch = "wasm32")]
    use_future(move || async move {
        let mut half_tick = false;
        loop {
            gloo_timers::future::TimeoutFuture::new(500).await;
            half_tick = !half_tick;
            if !half_tick {
                if let Some(rem) = (state.sleep_timer_remaining_secs)() {
                    if rem <= 1 {
                        state.sleep_timer_remaining_secs.set(None);
                        state.sleep_timer.set("Off".to_string());
                        state.is_playing.set(false);
                        engine.pause();
                        state.show_osd("Sleep", "Sleep timer expired — playback paused");
                    } else {
                        state.sleep_timer_remaining_secs.set(Some(rem - 1));
                    }
                }
            }
            let cur_item_peek = state.current_item();
            let is_yt_embed = cur_item_peek
                .source_uri
                .as_deref()
                .and_then(crate::web_media::web_embed_url)
                .is_some();
            if is_yt_embed {
                crate::web_media::ping_yt_listening_if_needed();
                if let Some((_, real_dur, _)) = crate::web_media::read_yt_telemetry() {
                    if real_dur > 0.5 {
                        let real_dur_u32 = real_dur.round() as u32;
                        let idx = (state.active_index)();
                        if state
                            .library
                            .read()
                            .get(idx)
                            .is_some_and(|m| m.duration_secs != real_dur_u32)
                        {
                            if let Some(m) = state.library.write().get_mut(idx) {
                                m.duration_secs = real_dur_u32;
                            }
                        }
                    }
                }
            }
            if (state.is_playing)() {
                let cur_item = cur_item_peek;
                let web_el_id = cur_item
                    .source_uri
                    .as_deref()
                    .filter(|u| crate::web_media::is_web_playable_uri(u))
                    .map(|_| {
                        if cur_item.kind == crate::state::MediaKind::Audio {
                            crate::web_media::WEB_AUDIO_ELEMENT_ID
                        } else {
                            crate::web_media::WEB_VIDEO_ELEMENT_ID
                        }
                    });
                let web_tel = if is_yt_embed {
                    crate::web_media::read_yt_telemetry()
                } else {
                    web_el_id.and_then(crate::web_media::read_media_telemetry)
                };
                if (web_el_id.is_some() || is_yt_embed) && web_tel.is_none() {
                    continue;
                }
                if let Some((_, real_dur, _)) = web_tel {
                    if real_dur > 0.5 {
                        let real_dur_u32 = real_dur.round() as u32;
                        let idx = (state.active_index)();
                        if state
                            .library
                            .read()
                            .get(idx)
                            .is_some_and(|m| m.duration_secs != real_dur_u32)
                        {
                            if let Some(m) = state.library.write().get_mut(idx) {
                                m.duration_secs = real_dur_u32;
                            }
                        }
                    }
                }
                let dur = web_tel
                    .map(|(_, d, _)| d)
                    .filter(|d| *d > 0.5)
                    .unwrap_or_else(|| f64::from(cur_item.duration_secs.max(1)));
                let speed = (state.playback_speed)();
                let mut next = web_tel
                    .map(|(t, _, _)| t)
                    .unwrap_or_else(|| (state.position_secs)() + 0.5 * speed);
                if let (Some(a), Some(b)) = ((state.loop_a)(), (state.loop_b)()) {
                    if next >= b {
                        next = a;
                        if is_yt_embed {
                            crate::web_media::seek_yt_embed(a);
                        } else if let Some(el_id) = web_el_id {
                            crate::web_media::seek_media_element(el_id, a);
                        }
                    }
                } else if next >= dur {
                    let idx = (state.active_index)();
                    if let Some(item) = state.library.write().get_mut(idx) {
                        item.watched = true;
                        item.resume_pct = 100.0;
                    }
                    if (state.sleep_timer)() == "End of media" {
                        next = dur;
                        state.is_playing.set(false);
                        state.sleep_timer.set("Off".to_string());
                        state.sleep_timer_remaining_secs.set(None);
                        state.show_osd("Sleep", "Playback paused at end of media");
                    } else {
                        match (state.repeat_mode)() {
                            RepeatMode::One => {
                                next = 0.0;
                                if is_yt_embed {
                                    crate::web_media::seek_yt_embed(0.0);
                                } else if let Some(el_id) = web_el_id {
                                    crate::web_media::seek_media_element(el_id, 0.0);
                                }
                            }
                            RepeatMode::All => {
                                crate::state::play_next_item(state, Some(engine));
                                next = 0.0;
                            }
                            RepeatMode::Off => {
                                let autoplay = state.settings.read().autoplay_next;
                                let total = state.library.read().len();
                                let shuffle = (state.queue_shuffle)();
                                if autoplay && total > 1 && (shuffle || idx + 1 < total) {
                                    crate::state::play_next_item(state, Some(engine));
                                    next = 0.0;
                                } else {
                                    next = dur;
                                    state.is_playing.set(false);
                                }
                            }
                        }
                    }
                }
                state.position_secs.set(next);
                let pct = (next / dur * 100.0).clamp(0.0, 100.0);
                let idx = (state.active_index)();
                if state.settings.read().remember_playback_pos {
                    let should_write = state.library.read().get(idx).is_some_and(|m| {
                        (m.resume_pct - pct).abs() >= 5.0 || (pct >= 95.0 && !m.watched)
                    });
                    if should_write {
                        if let Some(item) = state.library.write().get_mut(idx) {
                            item.resume_pct = pct;
                            if pct >= 95.0 {
                                item.watched = true;
                            }
                        }
                    }
                }
            }
        }
    });
    let theme_attr = (state.theme_mode)().as_attr();
    let accent_attr = (state.accent_preset)().as_attr();
    let dir_attr = (state.layout_dir)().as_attr();
    let high_contrast = if state.settings.read().high_contrast {
        "true"
    } else {
        "false"
    };
    let ui_scale = state.settings.read().interface_scale.clone();
    let hide_ui = (state.hide_ui)();
    let osd = (state.osd_message)();
    let current = state.current_item();
    let has_real_media =
        !state.library.read().is_empty() && current.id != "empty" && current.duration_secs >= 30;
    let resume_secs = ((f64::from(current.duration_secs) * current.resume_pct) / 100.0) as u32;
    let current_pos = (state.position_secs)();
    let show_resume_pill = has_real_media
        && (state.stage_visible)()
        && state.settings.read().resume_behavior == "Ask"
        && state.settings.read().remember_playback_pos
        && !(state.resume_pill_dismissed)()
        && current.resume_pct > 5.0
        && current.resume_pct < 95.0
        && resume_secs >= 15
        && current_pos < 5.0
        && (f64::from(resume_secs) - current_pos).abs() >= 15.0
        && (state.active_section)() != NavSection::Settings
        && !hide_ui;

    rsx! {
        div {
            class: if hide_ui { "vlc-shell vlc-root vlc-ui-hidden" } else { "vlc-shell vlc-root" },
            "data-testid": "vlc-root",
            "data-vlc-theme": theme_attr,
            "data-theme": theme_attr,
            "data-accent": accent_attr,
            "data-high-contrast": high_contrast,
            "data-ui-scale": "{ui_scale}",
            "data-engine-backend": engine.backend_name(),
            dir: dir_attr,
            tabindex: 0,
            ondragover: move |evt| {
                evt.prevent_default();
                if !(state.drag_active)() {
                    state.drag_active.set(true);
                }
            },
            ondragleave: move |_| {
                state.drag_active.set(false);
            },
            ondrop: move |evt| {
                evt.prevent_default();
                state.drag_active.set(false);
                #[cfg(target_arch = "wasm32")]
                {
                    crate::web_media::ingest_web_files(evt.files(), state, Some(engine));
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let paths: Vec<std::path::PathBuf> =
                        evt.files().into_iter().map(|f| f.path()).collect();
                    crate::state::open_and_play_paths(state, Some(engine), paths);
                }
            },
            oncontextmenu: move |evt| {
                evt.prevent_default();
                let coords = evt.client_coordinates();
                state.context_menu_pos.set((coords.x, coords.y));
                state.context_menu_open.set(true);
                state.cone_menu_open.set(false);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let mods = evt.modifiers();
                let key = evt.key();
                let ctrl_or_meta = mods.ctrl() || mods.meta();

                if mods.alt() && key == Key::Named(NamedKey::ArrowLeft) && state.can_go_back() {
                    evt.prevent_default();
                    state.go_back();
                } else if mods.alt() && key == Key::Named(NamedKey::ArrowRight) && state.can_go_forward() {
                    evt.prevent_default();
                    state.go_forward();
                } else if ctrl_or_meta && !(state.input_focused)() && key == Key::Named(NamedKey::ArrowRight) {
                    evt.prevent_default();
                    crate::state::seek_relative_with_engine(state, Some(engine), 30.0);
                } else if ctrl_or_meta && !(state.input_focused)() && key == Key::Named(NamedKey::ArrowLeft) {
                    evt.prevent_default();
                    crate::state::seek_relative_with_engine(state, Some(engine), -30.0);
                } else if ctrl_or_meta && mods.shift() && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("b")) {
                    evt.prevent_default();
                    state.perf_hud_open.toggle();
                    state.show_osd("Ctrl+Shift+B", "Benchmark HUD");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("k")) {
                    evt.prevent_default();
                    state.command_open.toggle();
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c == "\\") {
                    evt.prevent_default();
                    state.hide_ui.toggle();
                    state.show_osd("Ctrl+\\", if (state.hide_ui)() { "UI Hidden" } else { "UI Visible" });
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("p")) {
                    evt.prevent_default();
                    state.navigate_to(NavSection::Settings);
                    state.show_osd("Ctrl+P", "Settings");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("b")) {
                    evt.prevent_default();
                    state.queue_open.toggle();
                    state.show_osd("Ctrl+B", "Queue & Bookmarks");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("o")) {
                    evt.prevent_default();
                    state.navigate_to(NavSection::Folders);
                    state.show_osd("Ctrl+O", "Folders");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("n")) {
                    evt.prevent_default();
                    state.navigate_to(NavSection::Network);
                    state.show_osd("Ctrl+N", "Network Streams");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("e")) {
                    evt.prevent_default();
                    state.eq_open.toggle();
                    state.subtitles_open.set(false);
                    state.show_osd("Ctrl+E", "Equalizer & Effects");
                } else if ctrl_or_meta && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("h")) {
                    evt.prevent_default();
                    let next_mini = !(state.mini_player)();
                    state.mini_player.set(next_mini);
                    state.stage_mode.set(if next_mini {
                        StageMode::MiniPlayer
                    } else {
                        StageMode::Embedded
                    });
                    state.show_osd("Ctrl+H", if next_mini { "Mini Player" } else { "Standard View" });
                } else if key == Key::Named(NamedKey::Escape) {
                    let any_modal = (state.command_open)()
                        || (state.eq_open)()
                        || (state.subtitles_open)()
                        || (state.perf_hud_open)()
                        || (state.customize_open)()
                        || (state.cone_menu_open)()
                        || (state.context_menu_open)()
                        || (state.onboarding_open)()
                        || (state.hide_ui)()
                        || (state.mobile_more_open)();
                    state.command_open.set(false);
                    state.eq_open.set(false);
                    state.subtitles_open.set(false);
                    state.perf_hud_open.set(false);
                    state.customize_open.set(false);
                    state.cone_menu_open.set(false);
                    state.context_menu_open.set(false);
                    state.onboarding_open.set(false);
                    state.hide_ui.set(false);
                    state.mobile_more_open.set(false);
                    state.osd_message.set(None);
                    if !any_modal {
                        if (state.stage_mode)() == StageMode::Fullscreen {
                            crate::state::toggle_fullscreen(state);
                        } else if (state.stage_visible)() {
                            crate::state::exit_player_stage(state);
                        }
                    }
                } else if !ctrl_or_meta && !mods.alt() && !(state.command_open)() && !(state.input_focused)() {
                    match key {
                        Key::Character(ref c) if c == " " => {
                            evt.prevent_default();
                            crate::state::toggle_play_current(state, Some(engine));
                            state.show_osd("Space", if (state.is_playing)() { "Play" } else { "Pause" });
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("f") => {
                            let entered = crate::state::toggle_fullscreen(state);
                            state.show_osd("F", if entered { "Fullscreen" } else { "Windowed" });
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("m") => {
                            let new_vol = crate::state::toggle_mute_with_engine(state, Some(engine));
                            if new_vol <= 0.1 {
                                state.show_osd("M", "Muted");
                            } else {
                                state.show_osd("M", format!("Volume {new_vol:.0}%"));
                            }
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("v") => {
                            let cur = (state.subtitle_track)();
                            if cur != "off" {
                                state.subtitle_track.set("off".to_string());
                                engine.select_subtitle_track(None);
                                state.show_osd("V", "Subtitles: Off");
                            } else {
                                let loaded = state.loaded_subtitle_name.read().clone();
                                if let Some(ext) = loaded {
                                    state.subtitle_track.set(ext.clone());
                                    state.show_osd("V", format!("Subtitles: {ext}"));
                                } else {
                                    state.show_osd("V", "No subtitle file loaded (.srt/.vtt)");
                                }
                            }
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("b") => {
                            let next = match (state.audio_track)().as_str() {
                                "en-51" => "en-stereo",
                                "en-stereo" => "commentary",
                                _ => "en-51",
                            };
                            state.audio_track.set(next.to_string());
                            let eng_id = match next {
                                "en-51" => Some(1),
                                "en-stereo" => Some(2),
                                _ => Some(3),
                            };
                            engine.select_audio_track(eng_id);
                            state.show_osd("B", format!("Audio: {next}"));
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("g") => {
                            let next = (state.subtitle_delay_ms)() - 50;
                            state.subtitle_delay_ms.set(next);
                            engine.set_subtitle_delay_ms(next);
                            state.show_osd("G", format!("Sub Delay {next:+}ms"));
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("h") => {
                            let next = (state.subtitle_delay_ms)() + 50;
                            state.subtitle_delay_ms.set(next);
                            engine.set_subtitle_delay_ms(next);
                            state.show_osd("H", format!("Sub Delay {next:+}ms"));
                        }
                        Key::Character(ref c) if mods.shift() && c.eq_ignore_ascii_case("s") => {
                            let fmt = state.settings.read().snapshot_format.clone();
                            state.show_osd(
                                "Shift+S",
                                format!("Snapshot ({fmt}) at {}", format_time((state.position_secs)() as u32)),
                            );
                        }
                        Key::Character(ref c) if !mods.shift() && c.eq_ignore_ascii_case("s") => {
                            crate::state::stop_playback_with_engine(state, Some(engine));
                            state.show_osd("S", "Stopped");
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("e") => {
                            let dur = f64::from(state.current_item().duration_secs.max(1));
                            let next_pos = ((state.position_secs)() + 1.0).min(dur);
                            state.seek(next_pos);
                            engine.seek(next_pos);
                            state.show_osd("E", "Next Frame");
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("n") => {
                            crate::state::play_next_item(state, Some(engine));
                            state.show_osd("N", "Next Track");
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("p") => {
                            crate::state::play_prev_item(state, Some(engine));
                            state.show_osd("P", "Previous Track");
                        }
                        Key::Named(NamedKey::ArrowRight) => {
                            evt.prevent_default();
                            let step = if mods.shift() {
                                10.0
                            } else {
                                f64::from(state.settings.read().seek_step_secs.max(1))
                            };
                            crate::state::seek_relative_with_engine(state, Some(engine), step);
                        }
                        Key::Named(NamedKey::ArrowLeft) => {
                            evt.prevent_default();
                            let step = if mods.shift() {
                                10.0
                            } else {
                                f64::from(state.settings.read().seek_step_secs.max(1))
                            };
                            crate::state::seek_relative_with_engine(state, Some(engine), -step);
                        }
                        Key::Character(ref c) if c == "." => {
                            evt.prevent_default();
                            crate::state::seek_relative_with_engine(state, Some(engine), 0.04);
                        }
                        Key::Character(ref c) if c == "," => {
                            evt.prevent_default();
                            crate::state::seek_relative_with_engine(state, Some(engine), -0.04);
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            evt.prevent_default();
                            let max_v = f64::from(state.settings.read().max_volume_pct.max(100));
                            let next = ((state.volume_pct)() + 5.0).min(max_v);
                            crate::state::set_volume_with_engine(state, Some(engine), next);
                            state.show_osd("↑", format!("Vol {next:.0}%"));
                        }
                        Key::Named(NamedKey::ArrowDown) => {
                            evt.prevent_default();
                            let next = ((state.volume_pct)() - 5.0).max(0.0);
                            crate::state::set_volume_with_engine(state, Some(engine), next);
                            state.show_osd("↓", format!("Vol {next:.0}%"));
                        }
                        _ => {}
                    }
                }
            },

            // Full-window Drag & Drop Media Overlay
            if (state.drag_active)() {
                div {
                    class: "vlc-dropzone-overlay",
                    "data-testid": "media-dropzone-overlay",
                    div { class: "vlc-dropzone-card vlc-dropzone-modal-card",
                        div { class: "vlc-dropzone-icon",
                            Upload { size: "28px" }
                        }
                        h3 { "Drop media or subtitles to play" }
                        p { "Release anywhere to load instantly into BlitzPlay Engine" }
                        div { class: "vlc-dropzone-formats",
                            for fmt in ["MP4", "MKV", "WEBM", "FLAC", "MP3", "SRT / ASS"] {
                                span { key: "ovf-{fmt}", class: "vlc-format-pill vlc-mono", "{fmt}" }
                            }
                        }
                    }
                }
            }

            // Keypress OSD Pill (top-center, dismissible)
            if let Some((kbd, msg)) = osd {
                div {
                    class: "vlc-keypress-osd",
                    "data-testid": "keypress-osd",
                    onclick: move |_| state.osd_message.set(None),
                    span { class: "vlc-osd-key vlc-mono", "{kbd}" }
                    span { class: "vlc-osd-sep", "·" }
                    span { class: "vlc-osd-msg", "{msg}" }
                    button {
                        class: "vlc-osd-close",
                        r#type: "button",
                        aria_label: "Dismiss notification",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            state.osd_message.set(None);
                        },
                        X { size: "12px" }
                    }
                }
            }

            // "Continue from XX:XX?" Resume Pill
            if show_resume_pill {
                div {
                    class: "vlc-resume-pill",
                    "data-testid": "resume-pill",
                    span { class: "vlc-resume-text",
                        "Continue from "
                        strong { class: "vlc-mono", "{format_time(resume_secs)}" }
                        "?"
                    }
                    button {
                        class: "vlc-resume-yes",
                        r#type: "button",
                        onclick: move |_| {
                            state.seek(f64::from(resume_secs));
                            state.is_playing.set(true);
                            engine.seek(f64::from(resume_secs));
                            engine.play();
                            state.resume_pill_dismissed.set(true);
                            state.show_osd("Resume", format!("Jumped to {}", format_time(resume_secs)));
                        },
                        "Continue"
                    }
                    button {
                        class: "vlc-resume-no",
                        r#type: "button",
                        onclick: move |_| state.resume_pill_dismissed.set(true),
                        "Dismiss"
                    }
                }
            }

            {
                #[cfg(target_arch = "wasm32")]
                {
                    let cur = state.current_item();
                    let audio_src = cur
                        .source_uri
                        .as_deref()
                        .filter(|u| {
                            cur.kind == crate::state::MediaKind::Audio
                                && crate::web_media::is_web_playable_uri(u)
                        })
                        .map(str::to_string);
                    if let Some(src) = audio_src {
                        rsx! {
                            audio {
                                key: "webaud-{src}",
                                id: "{crate::web_media::WEB_AUDIO_ELEMENT_ID}",
                                src: "{src}",
                                autoplay: true,
                                style: "display: none;",
                            }
                        }
                    } else {
                        rsx! {}
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    rsx! {}
                }
            }

            WindowResizeHandles {}

            if hide_ui {
                div { class: "vlc-hide-ui-stage",
                    VideoStage {}
                    button {
                        class: "vlc-restore-ui-pill",
                        r#type: "button",
                        onclick: move |_| state.hide_ui.set(false),
                        "Show Interface (Ctrl+\\)"
                    }
                }
            } else if (state.mini_player)() {
                TopBar {}
                VideoStage {}
            } else if (state.stage_visible)() && (state.active_section)() != NavSection::Settings {
                div { class: "vlc-body vlc-player-theater-body",
                    VideoStage {}
                    QueueDrawer {}
                }
            } else {
                TopBar {}
                div { class: "vlc-body",
                    LibrarySidebar {}
                    MainStage {}
                    QueueDrawer {}
                }
            }

            CommandPalette {}
            if !hide_ui {
                ConeMenu {}
                ContextMenu {}
                OnboardingWizard {}
                EqualizerPopover {}
                SubtitlesPanel {}
                PerfHud {}
                CustomizePlayerModal {}
                PlayerBar {}
                MobileNavAndSheets {}
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct NativeSecondTicker {
    shared: std::sync::Arc<std::sync::Mutex<TickerShared>>,
    seen_tick: u64,
}

#[cfg(not(target_arch = "wasm32"))]
struct TickerShared {
    tick: u64,
    stopped: bool,
    waker: Option<std::task::Waker>,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeSecondTicker {
    fn start() -> Self {
        let shared = std::sync::Arc::new(std::sync::Mutex::new(TickerShared {
            tick: 0,
            stopped: false,
            waker: None,
        }));
        let bg = std::sync::Arc::clone(&shared);
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let mut st = bg.lock().unwrap_or_else(|e| e.into_inner());
            if st.stopped {
                break;
            }
            st.tick = st.tick.wrapping_add(1);
            if let Some(w) = st.waker.take() {
                w.wake();
            }
        });
        Self {
            shared,
            seen_tick: 0,
        }
    }

    fn next_tick(&mut self) -> impl std::future::Future<Output = ()> + '_ {
        struct NextTick<'a>(&'a mut NativeSecondTicker);
        impl std::future::Future for NextTick<'_> {
            type Output = ();
            fn poll(
                mut self: std::pin::Pin<&mut Self>,
                cx: &mut std::task::Context<'_>,
            ) -> std::task::Poll<()> {
                let this = &mut *self.0;
                let mut st = this.shared.lock().unwrap_or_else(|e| e.into_inner());
                if st.tick != this.seen_tick {
                    this.seen_tick = st.tick;
                    std::task::Poll::Ready(())
                } else {
                    st.waker = Some(cx.waker().clone());
                    std::task::Poll::Pending
                }
            }
        }
        NextTick(self)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for NativeSecondTicker {
    fn drop(&mut self) {
        let mut st = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        st.stopped = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{AccentPreset, LayoutDir, ThemeMode};

    #[test]
    fn vlc_shell_renders_with_dioxus_ui_via_ssr() {
        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("data-blitzplay-root=\"true\""));
        assert!(html.contains("vlc-topbar"));
        assert!(html.contains("nav-home"));
        assert!(html.contains("No media loaded"));
        assert!(html.contains("Playback controls"));
        assert!(html.contains("Drop media files or browse locally"));
        assert!(html.contains(r#"data-testid="vlc-topbar""#));
        assert!(html.contains(r#"data-testid="quick-open-dropzone""#));
    }

    #[test]
    fn theme_system_exposes_9_accents_and_rtl_toggle() {
        assert_eq!(AccentPreset::ALL.len(), 9);
        assert_eq!(ThemeMode::Dark.next(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.next(), ThemeMode::System);
        assert_eq!(ThemeMode::System.next(), ThemeMode::Dark);
        assert_eq!(LayoutDir::Ltr.toggle(), LayoutDir::Rtl);
    }

    #[test]
    fn waveform_path_is_deterministic_and_non_empty() {
        let p1 = crate::components::waveform::build_waveform_path("midnight-synth");
        let p2 = crate::components::waveform::build_waveform_path("midnight-synth");
        assert_eq!(p1, p2);
        assert!(p1.starts_with('M'));
    }

    #[test]
    fn video_effects_generates_blitz_safe_filter_and_transform() {
        let mut fx = crate::effects::VideoEffectsState::default();
        assert_eq!(fx.css_filter(), "none");
        fx.enabled = true;
        fx.brightness = 1.3;
        fx.rotation = crate::effects::VideoRotation::Deg90;
        fx.flip_h = true;
        assert!(fx.css_filter().contains("brightness(1.30)"));
        assert_eq!(fx.css_transform(), "rotate(90deg) scaleX(-1) scaleY(1)");
    }

    #[test]
    fn default_profiles_match_five_juxtopposed_presets() {
        let profiles = crate::state::default_player_profiles();
        assert_eq!(profiles.len(), 5);
        let names: Vec<&str> = profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Default", "Movies", "Shows", "Music", "Work"]);
    }

    #[test]
    fn settings_state_defaults_match_vlc_redesign_spec() {
        let cfg = crate::state::SettingsState::default();
        assert_eq!(cfg.max_volume_pct, 200);
        assert_eq!(cfg.resume_behavior, "Ask");
        assert!(cfg.show_keypress_osd);
        assert!(cfg.ext_iptv);
        assert!(!cfg.volume_bar_style);
    }

    #[test]
    fn nav_sections_include_recent_playlists_and_folders() {
        assert_eq!(NavSection::Recent.label(), "Recent");
        assert_eq!(NavSection::Playlists.label(), "Playlists");
        assert_eq!(NavSection::Folders.label(), "Folders");
        assert_eq!(NavSection::Settings.label(), "Settings");
    }

    #[test]
    fn settings_view_renders_all_13_categories_via_ssr() {
        #[component]
        fn SettingsHarness() -> Element {
            let mut st = use_context_provider(PlayerState::new);
            st.active_section.set(NavSection::Settings);
            rsx! { crate::components::settings_view::SettingsView {} }
        }
        let html = dioxus_ssr::render_element(rsx! { SettingsHarness {} });
        for cat in [
            "General",
            "Interface",
            "Privacy",
            "Controls",
            "Playback",
            "Video",
            "Audio",
            "Subtitles",
            "Library",
            "Network",
            "Performance",
            "Recording",
            "Extensions",
        ] {
            assert!(html.contains(cat), "Missing settings category: {cat}");
        }
    }

    #[test]
    fn downloads_view_renders_ytdlp_workspace_via_ssr() {
        #[component]
        fn DlHarness() -> Element {
            let mut st = use_context_provider(PlayerState::new);
            st.active_section.set(NavSection::Downloads);
            rsx! { crate::components::downloads_view::DownloadsView {} }
        }
        let html = dioxus_ssr::render_element(rsx! { DlHarness {} });
        assert!(html.contains("Media Downloader"));
        assert!(html.contains("yt-dlp"));
    }

    #[test]
    fn classify_local_file_detects_video_audio_and_subtitles() {
        use crate::state::{classify_local_file, LocalFileAction, MediaKind};

        match classify_local_file("interstellar_4k.mkv") {
            LocalFileAction::Media(item) => {
                assert_eq!(item.kind, MediaKind::Video);
                assert_eq!(item.title, "interstellar 4k");
                assert!(item.codec.contains("MKV"));
            }
            _ => panic!("expected video MediaItem"),
        }

        match classify_local_file("lofi-beats.flac") {
            LocalFileAction::Media(item) => {
                assert_eq!(item.kind, MediaKind::Audio);
                assert!(item.codec.contains("FLAC"));
            }
            _ => panic!("expected audio MediaItem"),
        }

        match classify_local_file("english.srt") {
            LocalFileAction::Subtitle(sub) => assert_eq!(sub, "english.srt"),
            _ => panic!("expected Subtitle action"),
        }
    }

    #[test]
    fn control_categories_cover_all_17_palette_controls() {
        use crate::state::{ControlCategory, PlayerControlId};

        let total: usize = ControlCategory::ALL
            .iter()
            .map(|cat| {
                PlayerControlId::PALETTE
                    .iter()
                    .filter(|ctrl| ctrl.category() == *cat)
                    .count()
            })
            .sum();
        assert_eq!(total, 17);
    }

    #[test]
    fn renders_back10_fwd10_seek_bar_loading_indicators_and_quality_selector() {
        #[component]
        fn StreamAndLoadingHarness() -> Element {
            let mut state = use_context_provider(PlayerState::new);
            state.library.write().push(crate::state::MediaItem {
                id: "yt-test-1".to_string(),
                title: "4K Test YouTube Stream".to_string(),
                subtitle: "YouTube · Direct Stream".to_string(),
                kind: crate::state::MediaKind::Video,
                duration_secs: 2081,
                resolution: "2160p".to_string(),
                codec: "Direct Stream".to_string(),
                artist_or_studio: "YouTube".to_string(),
                resume_pct: 12.0,
                watched: false,
                source_uri: Some("https://www.youtube.com/watch?v=tpPIIWItHlk".to_string()),
                thumbnail_url: None,
                last_played_at: 0,
            });
            state.active_index.set(0);
            state.position_secs.set(125.0);
            state.stage_visible.set(true);
            state
                .stream_loading_status
                .set(Some("Resolving stream (1080p) with yt-dlp...".to_string()));
            rsx! {
                div { class: "vlc-shell vlc-root", "data-theme": "dark",
                    TopBar {}
                    VideoStage {}
                    PlayerBar {}
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { StreamAndLoadingHarness {} });
        assert!(html.contains(r#"data-testid="player-btn-back10""#));
        assert!(html.contains(r#"data-testid="player-btn-fwd10""#));
        assert!(html.contains(r#"data-testid="player-seek-bar""#));
        assert!(html.contains(r#"data-testid="player-seek-input""#));
        assert!(html.contains(r#"data-testid="player-bar-loading-pill""#));
        assert!(html.contains(r#"data-testid="topbar-loading-badge""#));
        assert!(html.contains(r#"data-testid="player-bar-quality-btn""#));
        assert!(html.contains(r#"data-testid="stage-quality-selector""#));
        assert!(html.contains(r#"data-testid="quality-pill-2160p""#));
        assert!(html.contains(r#"data-testid="quality-pill-1080p""#));
        assert!(html.contains(r#"data-testid="quality-pill-Audio""#));
        let _ = std::fs::write("/tmp/blitzplay_ssr_harness.html", &html);
    }
}
