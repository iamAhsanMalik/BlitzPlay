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
use crate::state::{format_time, NavSection, PlaybackEngine, PlayerState, StageMode};
#[cfg(target_arch = "wasm32")]
use crate::state::{DownloadStatus, RepeatMode};
use dioxus::html::HasFileData;
use dioxus::prelude::*;
use dioxus_blitzplay::core::PlaybackStatus;
use dioxus_blitzplay::{use_player, Player};
use dioxus_icons::lucide::{Upload, X};

mod components;
mod effects;
mod state;
mod theme;

fn main() {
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
        use dioxus::native::{Config, WindowAttributes};
        let attrs = WindowAttributes::default()
            .with_title("BlitzPlay")
            .with_decorations(false)
            .with_resizable(true);
        let config = Config::new().with_window_attributes(attrs);
        dioxus::native::launch_cfg(App, vec![], vec![Box::new(config)]);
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

    // Sync real engine telemetry (position, duration, status) on native mpv builds into UI state
    use_effect(move || {
        let eng_state = (engine.state)();
        if eng_state.source.is_some() {
            if eng_state.position_secs.is_finite() && eng_state.position_secs >= 0.0 {
                state.position_secs.set(eng_state.position_secs);
            }
            if eng_state.duration_secs.is_finite() && eng_state.duration_secs > 0.5 {
                let dur_u32 = eng_state.duration_secs.round() as u32;
                let idx = (state.active_index)();
                let needs_update = state
                    .library
                    .read()
                    .get(idx)
                    .is_some_and(|m| m.duration_secs != dur_u32);
                if needs_update {
                    if let Some(item) = state.library.write().get_mut(idx) {
                        item.duration_secs = dur_u32;
                    }
                }
            }
            match eng_state.status {
                PlaybackStatus::Playing => {
                    if !(state.is_playing)() {
                        state.is_playing.set(true);
                    }
                }
                PlaybackStatus::Paused | PlaybackStatus::Idle => {
                    if (state.is_playing)() {
                        state.is_playing.set(false);
                    }
                }
                PlaybackStatus::Ended | PlaybackStatus::Error => {
                    if (state.is_playing)() {
                        state.is_playing.set(false);
                    }
                }
                PlaybackStatus::Loading | PlaybackStatus::Buffering => {}
            }
        }
    });

    // Surface any libmpv / engine error directly in the OSD so playback issues are never silent
    use_effect(move || {
        if let Some(err) = (engine.last_error)() {
            state.show_osd("Engine Error", err);
        }
    });

    // Smooth playback timer (honoring playback_speed, A-B loop, RepeatMode) + active download progress tick on Web/WASM
    #[cfg(target_arch = "wasm32")]
    use_future(move || async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(500).await;
            if (state.is_playing)() {
                let dur = f64::from(state.current_item().duration_secs.max(1));
                let speed = (state.playback_speed)();
                let mut next = (state.position_secs)() + 0.5 * speed;
                if let (Some(a), Some(b)) = ((state.loop_a)(), (state.loop_b)()) {
                    if next >= b {
                        next = a;
                    }
                } else if next >= dur {
                    match (state.repeat_mode)() {
                        RepeatMode::One => next = 0.0,
                        RepeatMode::All => {
                            let len = state.library.read().len().max(1);
                            state.active_index.set(((state.active_index)() + 1) % len);
                            next = 0.0;
                        }
                        RepeatMode::Off => {
                            next = dur;
                            state.is_playing.set(false);
                        }
                    }
                }
                state.position_secs.set(next);
            }
            // Gently advance active Web showcase downloads so the IDM tracker feels alive
            let has_active_dl = state
                .downloads
                .read()
                .iter()
                .any(|j| j.status == DownloadStatus::Downloading);
            if has_active_dl {
                let speed_cap = (state.dl_speed_limit_mbps)();
                let step = match speed_cap {
                    Some(5) => 0.4,
                    Some(10) => 0.8,
                    Some(25) => 1.3,
                    _ => 1.6,
                };
                for job in state.downloads.write().iter_mut() {
                    if job.status == DownloadStatus::Downloading {
                        job.progress_pct = (job.progress_pct + step).min(100.0);
                        if job.progress_pct >= 100.0 {
                            job.status = DownloadStatus::Completed;
                            job.speed_label = "Done".to_string();
                            job.eta_label = "00:00".to_string();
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
    let hide_ui = (state.hide_ui)();
    let osd = (state.osd_message)();
    let current = state.current_item();
    let resume_secs = ((f64::from(current.duration_secs) * current.resume_pct) / 100.0) as u32;
    let show_resume_pill = state.settings.read().resume_behavior == "Ask"
        && state.settings.read().remember_playback_pos
        && !(state.resume_pill_dismissed)()
        && current.resume_pct > 5.0
        && current.resume_pct < 95.0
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
                let paths: Vec<std::path::PathBuf> =
                    evt.files().into_iter().map(|f| f.path()).collect();
                crate::state::open_and_play_paths(state, Some(engine), paths);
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
                } else if !ctrl_or_meta && !(state.command_open)() {
                    match key {
                        Key::Character(ref c) if c == " " => {
                            evt.prevent_default();
                            crate::state::toggle_play_current(state, Some(engine));
                            state.show_osd("Space", if (state.is_playing)() { "Play" } else { "Pause" });
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("f") => {
                            let next = if (state.stage_mode)() == StageMode::Fullscreen {
                                StageMode::Embedded
                            } else {
                                StageMode::Fullscreen
                            };
                            state.stage_mode.set(next);
                            state.show_osd("F", if next == StageMode::Fullscreen { "Fullscreen" } else { "Windowed" });
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("m") => {
                            if (state.volume_pct)() > 0.1 {
                                crate::state::set_volume_with_engine(state, Some(engine), 0.0);
                                state.show_osd("M", "Muted");
                            } else {
                                crate::state::set_volume_with_engine(state, Some(engine), 100.0);
                                state.show_osd("M", "Volume 100%");
                            }
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("v") => {
                            let next = match (state.subtitle_track)().as_str() {
                                "en" => "ur",
                                "ur" => "ar",
                                "ar" => "off",
                                _ => "en",
                            };
                            state.subtitle_track.set(next.to_string());
                            state.show_osd("V", format!("Subtitles: {next}"));
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("b") => {
                            let next = match (state.audio_track)().as_str() {
                                "en-51" => "en-stereo",
                                "en-stereo" => "commentary",
                                _ => "en-51",
                            };
                            state.audio_track.set(next.to_string());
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
                        Key::Character(ref c) if c.eq_ignore_ascii_case("s") => {
                            state.is_playing.set(false);
                            state.position_secs.set(0.0);
                            engine.stop();
                            state.show_osd("S", "Stopped");
                        }
                        Key::Character(ref c) if c.eq_ignore_ascii_case("e") => {
                            let next_pos = (state.position_secs)() + 1.0;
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
                            let dur = f64::from(state.current_item().duration_secs.max(1));
                            let target = ((state.position_secs)() + 5.0).min(dur);
                            state.seek(target);
                            engine.seek(target);
                            state.show_osd("→", "+5s");
                        }
                        Key::Named(NamedKey::ArrowLeft) => {
                            evt.prevent_default();
                            let target = ((state.position_secs)() - 5.0).max(0.0);
                            state.seek(target);
                            engine.seek(target);
                            state.show_osd("←", "-5s");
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
            } else {
                TopBar {}
                div { class: "vlc-body",
                    LibrarySidebar {}
                    MainStage {}
                    QueueDrawer {}
                }
            }

            ConeMenu {}
            ContextMenu {}
            OnboardingWizard {}
            CommandPalette {}
            EqualizerPopover {}
            SubtitlesPanel {}
            PerfHud {}
            CustomizePlayerModal {}
            if !hide_ui {
                PlayerBar {}
                MobileNavAndSheets {}
            }
        }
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
        assert!(html.contains("Sintel (Open Movie)"));
        assert!(html.contains("Playback controls"));
        assert!(html.contains("Continue Watching"));
        assert!(html.contains("Listen Again"));
        assert!(html.contains(r#"data-testid="vlc-topbar""#));
        assert!(html.contains(r#"data-testid="resume-pill""#));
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
        assert!(html.contains("Sintel (4K HDR Remaster)"));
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
}
