use crate::state::{
    set_language_with_dir, set_volume_with_engine, sync_control_bar_profile, to_engine_aspect,
    use_player_state, AspectMode, ControlBarProfile, SettingsState,
};
use crate::theme::{AccentPreset, LayoutDir, ThemeMode};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_icons::lucide::{
    Activity, ArrowLeft, AudioLines, Captions, ChevronRight, Disc, Film, Folder, Info, Keyboard,
    Monitor, Network, Palette, Puzzle, RotateCcw, Search, Settings, Shield, SlidersHorizontal,
    Sparkles, Video,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SettingsCategory {
    General,
    Interface,
    Privacy,
    Controls,
    Playback,
    Video,
    Audio,
    Subtitles,
    Library,
    Network,
    Performance,
    Recording,
    Extensions,
}

impl SettingsCategory {
    const fn title(self) -> &'static str {
        match self {
            Self::General => "Global Settings",
            Self::Interface => "Interface Settings",
            Self::Privacy => "Privacy Settings",
            Self::Controls => "Controls & Shortcuts",
            Self::Playback => "Playback Settings",
            Self::Video => "Video Settings",
            Self::Audio => "Audio Settings",
            Self::Subtitles => "Subtitles & OSD",
            Self::Library => "Library Settings",
            Self::Network => "Network Settings",
            Self::Performance => "Performance Settings",
            Self::Recording => "Recording Settings",
            Self::Extensions => "Extensions & Add-ons",
        }
    }

    const fn subtitle(self) -> &'static str {
        match self {
            Self::General => "Appearance, language, startup dialogs, and diagnostic logging.",
            Self::Interface => "Window behavior, player bar, volume style, and high-contrast mode.",
            Self::Privacy => "Playback history, resume position memory, and network metadata.",
            Self::Controls => "Mouse interactions and full BlitzPlay keyboard shortcut map.",
            Self::Playback => "Resume behavior, autoplay, ReplayGain, and per-show folder presets.",
            Self::Video => "Hardware decoding, deinterlacing, HDR tone mapping, and snapshots.",
            Self::Audio => "Output device, 200% volume boost cap, normalization, and language.",
            Self::Subtitles => "Auto-load rules, font scale, RTL/UTF-8 encoding, and title OSD.",
            Self::Library => "Media indexing, watched folders, hidden files, and click behavior.",
            Self::Network => "Stream caching buffer, proxy configuration, LAN & IPTV EPG sync.",
            Self::Performance => {
                "Decoder threads, GPU zero-copy compositing, and live telemetry HUD."
            }
            Self::Recording => "Output folder, container format, and subtitle muxing.",
            Self::Extensions => {
                "Built-in IPTV add-on, Radio Browser, OpenSubtitles, and Discord RPC."
            }
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Interface => "Interface",
            Self::Privacy => "Privacy",
            Self::Controls => "Controls",
            Self::Playback => "Playback",
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Subtitles => "Subtitles",
            Self::Library => "Library",
            Self::Network => "Network",
            Self::Performance => "Performance",
            Self::Recording => "Recording",
            Self::Extensions => "Extensions",
        }
    }
}

#[component]
fn JuxToggle(checked: bool, aria_label: &'static str, on_toggle: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: if checked { "vlc-jux-toggle vlc-jux-toggle-on" } else { "vlc-jux-toggle" },
            r#type: "button",
            role: "switch",
            aria_checked: if checked { "true" } else { "false" },
            aria_label: aria_label,
            onclick: move |_| on_toggle.call(()),
            if checked { "ON" } else { "OFF" }
        }
    }
}

#[component]
fn SettingLabel(
    id: &'static str,
    title: &'static str,
    info: &'static str,
    mut active_info: Signal<Option<&'static str>>,
) -> Element {
    let is_open = (active_info)() == Some(id);
    rsx! {
        div { class: "vlc-set-label-col",
            div { class: "vlc-set-label",
                span { "{title}" }
                button {
                    class: if is_open { "vlc-info-btn vlc-info-btn-active" } else { "vlc-info-btn" },
                    r#type: "button",
                    aria_label: "More info about {title}",
                    aria_expanded: if is_open { "true" } else { "false" },
                    onclick: move |_| {
                        if (active_info)() == Some(id) {
                            active_info.set(None);
                        } else {
                            active_info.set(Some(id));
                        }
                    },
                    Info { size: "13px" }
                }
            }
            if is_open {
                p { class: "vlc-info-popover", role: "note", "{info}" }
            }
        }
    }
}

#[component]
pub fn SettingsView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    let mut category = use_signal(|| SettingsCategory::General);
    let mut confirm_reset = use_signal(|| false);
    let mut confirm_clear_history = use_signal(|| false);
    let mut active_info = use_signal(|| Option::<&'static str>::None);
    let mut search_query = use_signal(String::new);
    let mut show_advanced = use_signal(|| false);
    let mut new_folder_input = use_signal(String::new);
    let mut history_cleared_msg = use_signal(|| false);
    let mut mobile_detail_open = use_signal(|| false);

    let active_theme = (state.theme_mode)();
    let active_accent = (state.accent_preset)();
    let active_dir = (state.layout_dir)();
    let active_aspect = (state.aspect_mode)();
    let cfg = (state.settings)();
    let cur_cat = (category)();
    let q = (search_query)().to_lowercase();

    let matches_q = |cat: SettingsCategory| -> bool {
        if q.is_empty() {
            return true;
        }
        cat.label().to_lowercase().contains(&q)
            || cat.title().to_lowercase().contains(&q)
            || cat.subtitle().to_lowercase().contains(&q)
    };

    let app_cats = [
        SettingsCategory::General,
        SettingsCategory::Interface,
        SettingsCategory::Privacy,
        SettingsCategory::Controls,
    ];
    let media_cats = [
        SettingsCategory::Playback,
        SettingsCategory::Video,
        SettingsCategory::Audio,
        SettingsCategory::Subtitles,
        SettingsCategory::Library,
    ];
    let sys_cats = [
        SettingsCategory::Network,
        SettingsCategory::Performance,
        SettingsCategory::Recording,
        SettingsCategory::Extensions,
    ];

    let shortcuts: [(&str, &str, &str); 14] = [
        ("Space", "Play / Pause", "Playback"),
        ("F", "Toggle Fullscreen", "Video"),
        ("M", "Mute / Unmute", "Audio"),
        ("V", "Cycle Subtitle Track", "Subtitles"),
        ("B", "Cycle Audio Track", "Audio"),
        ("G / H", "Subtitle Delay -50ms / +50ms", "Subtitles"),
        ("J / K", "Audio Delay -50ms / +50ms", "Audio"),
        ("N / P", "Next / Previous Item", "Playback"),
        ("S", "Stop Playback", "Playback"),
        ("E", "Next Frame Step", "Video"),
        ("Ctrl + K", "Command Palette & Library Search", "Navigation"),
        ("Ctrl + \\", "Hide / Show Interface Chrome", "Interface"),
        ("Ctrl + B", "Bookmarks & Chapters Drawer", "Playback"),
        ("Ctrl + Shift + B", "Toggle Live Benchmark HUD", "System"),
    ];

    rsx! {
        div {
            class: "vlc-jux-settings",
            "data-testid": "settings-view",
            "data-mobile-detail": if (mobile_detail_open)() { "true" } else { "false" },
            // Left 13-Category Navigation Rail
            aside { class: "vlc-set-nav", aria_label: "Settings categories",
                div { class: "vlc-set-search-box",
                    Search { size: "13px" }
                    input {
                        class: "vlc-set-search-input",
                        r#type: "text",
                        placeholder: "Filter 13 categories...",
                        value: "{search_query}",
                        onfocus: move |_| state.input_focused.set(true),
                        onblur: move |_| state.input_focused.set(false),
                        oninput: move |evt| search_query.set(evt.value()),
                    }
                }

                div { class: "vlc-set-nav-group",
                    span { class: "vlc-set-nav-heading", "App" }
                    for item in app_cats {
                        if matches_q(item) {
                            button {
                                key: "cat-{item.label()}",
                                class: if cur_cat == item { "vlc-set-nav-item vlc-set-nav-item-active" } else { "vlc-set-nav-item" },
                                r#type: "button",
                                "data-testid": "settings-cat-{item.label().to_lowercase()}",
                                onclick: move |_| {
                                    category.set(item);
                                    active_info.set(None);
                                    mobile_detail_open.set(true);
                                },
                                match item {
                                    SettingsCategory::General => rsx! { Settings { size: "15px" } },
                                    SettingsCategory::Interface => rsx! { Palette { size: "15px" } },
                                    SettingsCategory::Privacy => rsx! { Shield { size: "15px" } },
                                    _ => rsx! { Keyboard { size: "15px" } },
                                }
                                span { style: "flex: 1;", "{item.label()}" }
                                span { class: "vlc-mobile-only-chevron", ChevronRight { size: "14px" } }
                            }
                        }
                    }
                }

                div { class: "vlc-set-nav-group",
                    span { class: "vlc-set-nav-heading", "Media" }
                    for item in media_cats {
                        if matches_q(item) {
                            button {
                                key: "cat-{item.label()}",
                                class: if cur_cat == item { "vlc-set-nav-item vlc-set-nav-item-active" } else { "vlc-set-nav-item" },
                                r#type: "button",
                                "data-testid": "settings-cat-{item.label().to_lowercase()}",
                                onclick: move |_| {
                                    category.set(item);
                                    active_info.set(None);
                                    mobile_detail_open.set(true);
                                },
                                match item {
                                    SettingsCategory::Playback => rsx! { SlidersHorizontal { size: "15px" } },
                                    SettingsCategory::Video => rsx! { Video { size: "15px" } },
                                    SettingsCategory::Audio => rsx! { AudioLines { size: "15px" } },
                                    SettingsCategory::Subtitles => rsx! { Captions { size: "15px" } },
                                    _ => rsx! { Film { size: "15px" } },
                                }
                                span { style: "flex: 1;", "{item.label()}" }
                                span { class: "vlc-mobile-only-chevron", ChevronRight { size: "14px" } }
                            }
                        }
                    }
                }

                div { class: "vlc-set-nav-group",
                    span { class: "vlc-set-nav-heading", "System" }
                    for item in sys_cats {
                        if matches_q(item) {
                            button {
                                key: "cat-{item.label()}",
                                class: if cur_cat == item { "vlc-set-nav-item vlc-set-nav-item-active" } else { "vlc-set-nav-item" },
                                r#type: "button",
                                "data-testid": "settings-cat-{item.label().to_lowercase()}",
                                onclick: move |_| {
                                    category.set(item);
                                    active_info.set(None);
                                    mobile_detail_open.set(true);
                                },
                                match item {
                                    SettingsCategory::Network => rsx! { Network { size: "15px" } },
                                    SettingsCategory::Performance => rsx! { Activity { size: "15px" } },
                                    SettingsCategory::Recording => rsx! { Disc { size: "15px" } },
                                    _ => rsx! { Puzzle { size: "15px" } },
                                }
                                span { style: "flex: 1;", "{item.label()}" }
                                span { class: "vlc-mobile-only-chevron", ChevronRight { size: "14px" } }
                            }
                        }
                    }
                }
            }

            // Right Category Content Pane
            div { class: "vlc-set-content",
                button {
                    class: "vlc-mobile-back-bar",
                    r#type: "button",
                    "data-testid": "settings-mobile-back",
                    onclick: move |_| mobile_detail_open.set(false),
                    ArrowLeft { size: "15px" }
                    span { "All Settings" }
                }
                div { class: "vlc-set-header-row",
                    div {
                        h2 { class: "vlc-set-page-title", "{cur_cat.title()}" }
                        p { class: "vlc-set-page-sub", "{cur_cat.subtitle()}" }
                    }
                    button {
                        class: if (confirm_reset)() { "vlc-btn-danger" } else { "vlc-chip-btn" },
                        r#type: "button",
                        onclick: move |_| {
                            if state.settings.read().confirm_dialogs && !(confirm_reset)() {
                                confirm_reset.set(true);
                                return;
                            }
                            confirm_reset.set(false);
                            confirm_clear_history.set(false);
                            history_cleared_msg.set(false);
                            active_info.set(None);
                            state.settings.set(SettingsState::default());
                            state.theme_mode.set(ThemeMode::Dark);
                            state.accent_preset.set(AccentPreset::VlcOrange);
                            state.layout_dir.set(LayoutDir::Ltr);
                            state.aspect_mode.set(AspectMode::Ratio16x9);
                            state.audio_delay_ms.set(0);
                            state.subtitle_delay_ms.set(0);
                            sync_control_bar_profile(state, ControlBarProfile::Standard);
                            if let Some(eng) = engine {
                                eng.set_aspect(to_engine_aspect(AspectMode::Ratio16x9));
                                eng.set_audio_delay_ms(0);
                                eng.set_subtitle_delay_ms(0);
                            }
                            state.show_osd("Settings", "Reset to defaults");
                        },
                        RotateCcw { size: "13px" }
                        span { if (confirm_reset)() { "Confirm Reset?" } else { "Reset defaults" } }
                    }
                }

                match cur_cat {
                    SettingsCategory::General => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Appearance" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-lang",
                                    title: "Interface language",
                                    info: "Choose display language for menus, settings, and library labels.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for lang in ["English (US)", "Urdu (PK)", "Bahasa Melayu", "Arabic (RTL)"] {
                                        button {
                                            key: "lang-{lang}",
                                            class: if cfg.language == lang { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| {
                                                set_language_with_dir(state, lang);
                                            },
                                            "{lang}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-dir",
                                    title: "Layout direction",
                                    info: "Mirrors navigation, sidebar, and iconography for RTL scripts while keeping timecodes LTR.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    button {
                                        class: if active_dir == LayoutDir::Ltr { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                        r#type: "button",
                                        "data-testid": "rtl-toggle-ltr",
                                        onclick: move |_| state.layout_dir.set(LayoutDir::Ltr),
                                        "Left to Right"
                                    }
                                    button {
                                        class: if active_dir == LayoutDir::Rtl { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                        r#type: "button",
                                        "data-testid": "rtl-toggle",
                                        onclick: move |_| state.layout_dir.set(LayoutDir::Rtl),
                                        "Right to Left"
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-theme",
                                    title: "Theme",
                                    info: "Dark uses #0E0E0E canvas; Light uses #C2C2C1 / #DEDEDE chrome; System follows OS.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for mode in ThemeMode::ALL {
                                        button {
                                            key: "tm-{mode.as_attr()}",
                                            class: if active_theme == mode { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            "data-testid": "theme-mode-{mode.as_attr()}",
                                            onclick: move |_| state.theme_mode.set(mode),
                                            "{mode.label()}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-accent",
                                    title: "Accent color",
                                    info: "Select any of BlitzPlay's 9 accent swatches. Volume meter keeps a loudness gradient.",
                                    active_info,
                                }
                                div { class: "vlc-swatch-row",
                                    for preset in AccentPreset::ALL {
                                        button {
                                            key: "ac-{preset.as_attr()}",
                                            class: if active_accent == preset { "vlc-swatch vlc-swatch-active" } else { "vlc-swatch" },
                                            r#type: "button",
                                            "data-testid": "accent-{preset.as_attr()}",
                                            aria_label: "{preset.label()}",
                                            title: "{preset.label()} ({preset.hex()})",
                                            style: "background: {preset.hex()};",
                                            onclick: move |_| state.accent_preset.set(preset),
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Startup & Diagnostics" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-confirm",
                                    title: "Show confirmation and error dialogs",
                                    info: "Prompt before deleting playlists or resetting settings.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.confirm_dialogs,
                                    aria_label: "Show confirmation dialogs",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().confirm_dialogs;
                                        state.settings.write().confirm_dialogs = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-updates",
                                    title: "Check for updates automatically",
                                    info: "Silently check for new BlitzPlay releases at launch.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.auto_updates,
                                    aria_label: "Check for updates automatically",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().auto_updates;
                                        state.settings.write().auto_updates = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-update-now",
                                    title: "Update Player",
                                    info: "Checks GitHub Releases and downloads the latest BlitzPlay installer.",
                                    active_info,
                                }
                                {
                                    match (state.update_state)() {
                                        crate::updater::UpdateCheckState::Available(info) => {
                                            let tag = info.tag_name.clone();
                                            rsx! {
                                                button {
                                                    class: "vlc-btn-accent",
                                                    r#type: "button",
                                                    "data-testid": "settings-update-player-btn",
                                                    onclick: move |_| crate::state::trigger_update_download(state, info.clone()),
                                                    "Update Player ({tag})"
                                                }
                                            }
                                        }
                                        crate::updater::UpdateCheckState::Checking => rsx! {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                disabled: true,
                                                "Checking..."
                                            }
                                        },
                                        crate::updater::UpdateCheckState::Downloading(_) => rsx! {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                disabled: true,
                                                "Downloading update..."
                                            }
                                        },
                                        crate::updater::UpdateCheckState::ReadyToInstall(_) => rsx! {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                onclick: move |_| crate::state::trigger_update_check(state, true),
                                                "Installer Ready · Re-check"
                                            }
                                        },
                                        crate::updater::UpdateCheckState::UpToDate => rsx! {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                "data-testid": "settings-update-player-btn",
                                                onclick: move |_| crate::state::trigger_update_check(state, true),
                                                "Up to date (v{crate::updater::CURRENT_VERSION}) · Check again"
                                            }
                                        },
                                        _ => rsx! {
                                            button {
                                                class: "vlc-btn-secondary",
                                                r#type: "button",
                                                "data-testid": "settings-update-player-btn",
                                                onclick: move |_| crate::state::trigger_update_check(state, true),
                                                "Check for Updates (v{crate::updater::CURRENT_VERSION})"
                                            }
                                        },
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-single",
                                    title: "Allow only one instance",
                                    info: "Opening media from file explorer reuses this player window instead of spawning a new one.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.single_instance,
                                    aria_label: "Allow only one instance",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().single_instance;
                                        state.settings.write().single_instance = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-dev",
                                    title: "Developer mode & file logging",
                                    info: "Enables advanced diagnostics, log export, and Blitz/Web render profiler.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.developer_mode,
                                    aria_label: "Developer mode",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().developer_mode;
                                        state.settings.write().developer_mode = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "gen-welcome",
                                    title: "Welcome setup wizard",
                                    info: "Re-open the 4-step onboarding wizard (Theme, Accent, Library, Shortcuts).",
                                    active_info,
                                }
                                button {
                                    class: "vlc-btn-secondary",
                                    r#type: "button",
                                    "data-testid": "open-onboarding-btn",
                                    onclick: move |_| state.onboarding_open.set(true),
                                    Sparkles { size: "13px" }
                                    span { "Open Welcome Setup" }
                                }
                            }
                        }

                        section { class: "vlc-set-group",
                            button {
                                class: "vlc-adv-expander",
                                r#type: "button",
                                onclick: move |_| show_advanced.toggle(),
                                span { if (show_advanced)() { "▾ Advanced Options" } else { "▸ Advanced Options" } }
                            }
                            if (show_advanced)() {
                                div { class: "vlc-set-row",
                                    SettingLabel {
                                        id: "gen-logverb",
                                        title: "Log verbosity",
                                        info: "Controls diagnostic detail written to vlc-log.txt.",
                                        active_info,
                                    }
                                    div { class: "vlc-set-control",
                                        for level in ["Errors only", "Errors and warnings", "Everything (debug)"] {
                                            button {
                                                key: "lv-{level}",
                                                class: if cfg.log_verbosity == level { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                                r#type: "button",
                                                onclick: move |_| state.settings.write().log_verbosity = level.to_string(),
                                                "{level}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },

                    SettingsCategory::Interface => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Window & Player Chrome" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-scale",
                                    title: "Interface size",
                                    info: "UI density scaling across desktop and HiDPI monitors.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for scale in ["90%", "100%", "110%", "125%", "150%"] {
                                        button {
                                            key: "sc-{scale}",
                                            class: if cfg.interface_scale == scale { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().interface_scale = scale.to_string(),
                                            "{scale}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-volshape",
                                    title: "Volume slider style",
                                    info: "Switch between the tapered Cone wedge and a flat classic Bar volume slider.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    button {
                                        class: if !cfg.volume_bar_style { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                        r#type: "button",
                                        "data-testid": "vol-style-cone",
                                        onclick: move |_| state.settings.write().volume_bar_style = false,
                                        "Cone Wedge"
                                    }
                                    button {
                                        class: if cfg.volume_bar_style { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                        r#type: "button",
                                        "data-testid": "vol-style-bar",
                                        onclick: move |_| state.settings.write().volume_bar_style = true,
                                        "Classic Bar"
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-profile",
                                    title: "Control bar layout profile",
                                    info: "Switch between compact Minimal, balanced Standard, and full Pro control bar layouts.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for prof in ControlBarProfile::ALL {
                                        button {
                                            key: "cbp-{prof.label()}",
                                            class: if (state.control_bar_profile)() == prof { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| sync_control_bar_profile(state, prof),
                                            "{prof.label()}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-customize",
                                    title: "Customize player control bar",
                                    info: "Reorder, add, or remove transport controls and switch between Movies, Shows, Music, and Work profiles.",
                                    active_info,
                                }
                                button {
                                    class: "vlc-btn-secondary",
                                    r#type: "button",
                                    "data-testid": "open-customize-from-settings",
                                    onclick: move |_| state.customize_open.set(true),
                                    Monitor { size: "13px" }
                                    span { "Customize Player..." }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-osd",
                                    title: "Show keypress OSD badge",
                                    info: "Displays a crisp 44px top-center pill (e.g., Space · Play, F · Fullscreen) when shortcuts fire.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.show_keypress_osd,
                                    aria_label: "Show keypress OSD",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().show_keypress_osd;
                                        state.settings.write().show_keypress_osd = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-autohide",
                                    title: "Auto-hide controls in fullscreen",
                                    info: "Hides transport bar after mouse inactivity; moving the mouse or pressing Tab restores it.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.auto_hide_controls,
                                    aria_label: "Auto-hide controls",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().auto_hide_controls;
                                        state.settings.write().auto_hide_controls = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "int-contrast",
                                    title: "Increase text contrast (WCAG AA)",
                                    info: "Raises muted text luminance to 4.5:1+ contrast in both dark and light themes.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.high_contrast,
                                    aria_label: "Increase text contrast",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().high_contrast;
                                        state.settings.write().high_contrast = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Privacy => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Playback History" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-recent",
                                    title: "Save recently played items",
                                    info: "Populates the Recent library section and Home Continue Watching strip.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.save_recent_history,
                                    aria_label: "Save recently played items",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().save_recent_history;
                                        state.settings.write().save_recent_history = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-pos",
                                    title: "Remember playback position",
                                    info: "Stores exact timestamps per file to show the 'Continue from XX:XX?' resume pill.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.remember_playback_pos,
                                    aria_label: "Remember playback position",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().remember_playback_pos;
                                        state.settings.write().remember_playback_pos = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-regex",
                                    title: "Never remember items matching (regex)",
                                    info: "Case-insensitive pattern matched against file names and URIs to exclude from history.",
                                    active_info,
                                }
                                input {
                                    class: "vlc-set-text-input",
                                    r#type: "text",
                                    placeholder: "e.g. private|tmp|draft",
                                    value: "{cfg.history_ignore_regex}",
                                    onfocus: move |_| state.input_focused.set(true),
                                    onblur: move |_| state.input_focused.set(false),
                                    oninput: move |evt| state.settings.write().history_ignore_regex = evt.value(),
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-clear",
                                    title: "Clear playback history",
                                    info: "Resets resume progress across all library items immediately.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    button {
                                        class: "vlc-btn-danger",
                                        r#type: "button",
                                        onclick: move |_| {
                                            if state.settings.read().confirm_dialogs && !(confirm_clear_history)() {
                                                confirm_clear_history.set(true);
                                                return;
                                            }
                                            confirm_clear_history.set(false);
                                            for item in state.library.write().iter_mut() {
                                                item.resume_pct = 0.0;
                                                item.watched = false;
                                            }
                                            history_cleared_msg.set(true);
                                            state.show_osd("Privacy", "Playback history cleared");
                                        },
                                        if (confirm_clear_history)() { "Confirm Clear?" } else { "Clear history now" }
                                    }
                                    if (history_cleared_msg)() {
                                        span { class: "vlc-muted-inline", "Cleared." }
                                    }
                                }
                            }
                        }

                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Network & Metadata" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-meta",
                                    title: "Fetch titles and cover art from the internet",
                                    info: "Automatically resolves posters, album art, and EPG logos when online.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.fetch_metadata_online,
                                    aria_label: "Fetch metadata online",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().fetch_metadata_online;
                                        state.settings.write().fetch_metadata_online = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "priv-scrobble",
                                    title: "Submit played tracks to Last.fm",
                                    info: "Optional audio scrobbling for FLAC and local music sessions.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.scrobble_lastfm,
                                    aria_label: "Submit played tracks to Last.fm",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().scrobble_lastfm;
                                        state.settings.write().scrobble_lastfm = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Controls => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Mouse & Wheel" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ctrl-seek-step",
                                    title: "Arrow-key seek step",
                                    info: "Seconds jumped when pressing Left or Right arrow keys during playback.",
                                    active_info,
                                }
                                div { class: "vlc-seg-group",
                                    for step_s in [5u32, 10, 15, 30] {
                                        button {
                                            key: "seek-step-{step_s}",
                                            class: if cfg.seek_step_secs == step_s { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.settings.write().seek_step_secs = step_s;
                                                state.show_osd("Seek Step", format!("±{step_s}s"));
                                            },
                                            "{step_s}s"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ctrl-click",
                                    title: "Click on video to play/pause",
                                    info: "Single-click toggles playback; double-click toggles fullscreen.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.click_video_to_pause,
                                    aria_label: "Click video to pause",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().click_video_to_pause;
                                        state.settings.write().click_video_to_pause = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ctrl-wheel",
                                    title: "Scroll wheel action on video stage",
                                    info: "Choose whether vertical scrolling adjusts volume or scrubs timeline.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for act in ["Volume", "Seek ±5s", "Disabled"] {
                                        button {
                                            key: "wh-{act}",
                                            class: if cfg.scroll_wheel_action == act { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().scroll_wheel_action = act.to_string(),
                                            "{act}"
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Active BlitzPlay Keyboard Shortcuts" }
                            div { class: "vlc-shortcut-table",
                                for (keys, action, scope) in shortcuts {
                                    div { key: "sc-{keys}", class: "vlc-shortcut-row",
                                        span { class: "vlc-shortcut-action", "{action}" }
                                        span { class: "vlc-shortcut-scope", "{scope}" }
                                        kbd { class: "vlc-kbd-badge", "{keys}" }
                                    }
                                }
                            }
                        }
                    },

                    SettingsCategory::Playback => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Playback & Continuity" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "pb-resume",
                                    title: "Continue where you left off",
                                    info: "'Ask' displays the floating 'Continue from XX:XX?' resume pill.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for opt in ["Never", "Ask", "Always"] {
                                        button {
                                            key: "res-{opt}",
                                            class: if cfg.resume_behavior == opt { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().resume_behavior = opt.to_string(),
                                            "{opt}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "pb-next",
                                    title: "Auto-play next item in queue",
                                    info: "Advances automatically to the next episode or track when current media ends.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.autoplay_next,
                                    aria_label: "Auto-play next item",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().autoplay_next;
                                        state.settings.write().autoplay_next = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "pb-rg",
                                    title: "ReplayGain loudness mode",
                                    info: "Normalizes album or track volume tags during music playback.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for rg in ["Off", "Track", "Album"] {
                                        button {
                                            key: "rg-{rg}",
                                            class: if cfg.replay_gain == rg { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().replay_gain = rg.to_string(),
                                            "{rg}"
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Per-Show Folder Presets" }
                            p { class: "vlc-set-hint", "Automatically restores subtitle delay, audio track, and speed for every episode in the same folder." }
                            for preset in state.show_presets.read().clone() {
                                {
                                    let folder_key = preset.folder.clone();
                                    rsx! {
                                        div { key: "sp-{preset.folder}", class: "vlc-preset-card",
                                            div {
                                                div { class: "vlc-preset-name", "{preset.folder}" }
                                                div { class: "vlc-preset-meta vlc-mono",
                                                    "Sub: {preset.subtitle_track} ({preset.subtitle_delay_ms:+}ms, {preset.subtitle_font_px}px) · Audio: {preset.audio_track} ({preset.audio_delay_ms:+}ms) · {preset.playback_speed:.2}x"
                                                }
                                            }
                                            button {
                                                class: "vlc-chip-btn",
                                                r#type: "button",
                                                onclick: move |_| {
                                                    state.show_presets.write().retain(|p| p.folder != folder_key);
                                                },
                                                "Remove"
                                            }
                                        }
                                    }
                                }
                            }
                            button {
                                class: "vlc-btn-secondary",
                                r#type: "button",
                                onclick: move |_| {
                                    let folder = state.current_item().artist_or_studio.to_string();
                                    let p = crate::state::ShowPreset {
                                        folder: folder.clone(),
                                        subtitle_delay_ms: (state.subtitle_delay_ms)(),
                                        audio_delay_ms: (state.audio_delay_ms)(),
                                        subtitle_font_px: (state.subtitle_font_px)(),
                                        subtitle_track: (state.subtitle_track)(),
                                        audio_track: (state.audio_track)(),
                                        playback_speed: (state.playback_speed)(),
                                    };
                                    let mut presets = state.show_presets.write();
                                    if let Some(existing) = presets.iter_mut().find(|x| x.folder == folder) {
                                        *existing = p;
                                    } else {
                                        presets.push(p);
                                    }
                                },
                                "Save current settings as Show Preset"
                            }
                        }
                    },

                    SettingsCategory::Video => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Rendering & Decoding" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "vid-hw",
                                    title: "Hardware acceleration",
                                    info: "Offloads AV1/HEVC/H.264 decoding to GPU (VA-API, Metal, or D3D11).",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for hw in ["Auto (VA-API / Metal / D3D11)", "VA-API", "Metal", "Disabled"] {
                                        button {
                                            key: "hw-{hw}",
                                            class: if cfg.hw_accel == hw { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().hw_accel = hw.to_string(),
                                            "{hw}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "vid-aspect",
                                    title: "Default aspect ratio",
                                    info: "Applies immediately to the active VideoStage frame.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for ratio in AspectMode::ALL {
                                        button {
                                            key: "ar-{ratio.as_attr()}",
                                            class: if active_aspect == ratio { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.aspect_mode.set(ratio);
                                                if let Some(eng) = engine {
                                                    eng.set_aspect(to_engine_aspect(ratio));
                                                }
                                            },
                                            "{ratio.label()}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "vid-hdr",
                                    title: "HDR to SDR tone mapping",
                                    info: "Preserves highlight detail when playing 10-bit HDR10/HLG content on SDR displays.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.hdr_tonemap,
                                    aria_label: "HDR tone mapping",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().hdr_tonemap;
                                        state.settings.write().hdr_tonemap = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "vid-snap",
                                    title: "Video snapshot format",
                                    info: "File format used when capturing frames with Shift+S or the Snapshot button.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for fmt in ["PNG", "JPG", "TIFF"] {
                                        button {
                                            key: "sf-{fmt}",
                                            class: if cfg.snapshot_format == fmt { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().snapshot_format = fmt.to_string(),
                                            "{fmt}"
                                        }
                                    }
                                }
                            }
                        }
                    },

                    SettingsCategory::Audio => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Output & Loudness" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "aud-out",
                                    title: "Audio output module",
                                    info: "Select native OS audio backend.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for out in ["Auto", "PipeWire", "CoreAudio", "WASAPI"] {
                                        button {
                                            key: "ao-{out}",
                                            class: if cfg.audio_output == out { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().audio_output = out.to_string(),
                                            "{out}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "aud-max",
                                    title: "Maximum volume boost",
                                    info: "BlitzPlay supports up to 200% software amplification on quiet sources.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for cap in [100u32, 125, 150, 200] {
                                        button {
                                            key: "cap-{cap}",
                                            class: if cfg.max_volume_pct == cap { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| {
                                                state.settings.write().max_volume_pct = cap;
                                                let cur_vol = (state.volume_pct)();
                                                if cur_vol > f64::from(cap) {
                                                    set_volume_with_engine(state, engine, f64::from(cap));
                                                }
                                            },
                                            "{cap}%"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "aud-delay",
                                    title: "Audio synchronization delay",
                                    info: "Shifts audio timing in 50ms steps to fix Bluetooth or lip-sync drift.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    button {
                                        class: "vlc-seg-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let next = ((state.audio_delay_ms)() - 50).clamp(-2000, 2000);
                                            state.audio_delay_ms.set(next);
                                            if let Some(eng) = engine {
                                                eng.set_audio_delay_ms(next);
                                            }
                                        },
                                        "-50 ms"
                                    }
                                    span { class: "vlc-bidi-ltr vlc-mono", style: "padding: 0 8px;", "{(state.audio_delay_ms)():+} ms" }
                                    button {
                                        class: "vlc-seg-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let next = ((state.audio_delay_ms)() + 50).clamp(-2000, 2000);
                                            state.audio_delay_ms.set(next);
                                            if let Some(eng) = engine {
                                                eng.set_audio_delay_ms(next);
                                            }
                                        },
                                        "+50 ms"
                                    }
                                    button {
                                        class: "vlc-seg-btn",
                                        r#type: "button",
                                        onclick: move |_| {
                                            state.audio_delay_ms.set(0);
                                            if let Some(eng) = engine {
                                                eng.set_audio_delay_ms(0);
                                            }
                                        },
                                        "Reset"
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "aud-norm",
                                    title: "Volume normalizer",
                                    info: "Prevents sudden loud explosions during late-night movie playback.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.audio_normalize,
                                    aria_label: "Volume normalizer",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().audio_normalize;
                                        state.settings.write().audio_normalize = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "aud-stretch",
                                    title: "Enable audio time-stretching",
                                    info: "Keeps voices natural without chipmunk pitch shift when playing at 1.25x–2.0x speed.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.time_stretch,
                                    aria_label: "Audio time-stretching",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().time_stretch;
                                        state.settings.write().time_stretch = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Subtitles => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Subtitles & On-Screen Display" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "sub-auto",
                                    title: "Auto-load matching subtitle files",
                                    info: "Loads .srt, .ass, and .vtt sidecar files matching the video filename.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.auto_load_subs,
                                    aria_label: "Auto-load subtitles",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().auto_load_subs;
                                        state.settings.write().auto_load_subs = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "sub-size",
                                    title: "Subtitle font size",
                                    info: "Live-synced with the floating Subtitles panel and video stage preview.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for px in [14u32, 18, 22, 26] {
                                        button {
                                            key: "spx-{px}",
                                            class: if (state.subtitle_font_px)() == px { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.subtitle_font_px.set(px),
                                            "{px}px"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "sub-enc",
                                    title: "Default text encoding",
                                    info: "Use UTF-8 for modern multi-script subtitles including Urdu and Arabic.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for enc in ["UTF-8", "Windows-1256 (Arabic/Urdu)", "ISO-8859-1"] {
                                        button {
                                            key: "enc-{enc}",
                                            class: if cfg.sub_encoding == enc { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().sub_encoding = enc.to_string(),
                                            "{enc}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "sub-title",
                                    title: "Show media title on video start",
                                    info: "Briefly displays the movie or episode title at playback start.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.show_title_on_start,
                                    aria_label: "Show media title on start",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().show_title_on_start;
                                        state.settings.write().show_title_on_start = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Library => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Media Library & Watched Folders" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "lib-en",
                                    title: "Enable media library indexing",
                                    info: "Automatically scans watched folders for Videos, Music, and artwork.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.media_library_enabled,
                                    aria_label: "Enable media library",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().media_library_enabled;
                                        state.settings.write().media_library_enabled = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "lib-dbl",
                                    title: "Double-click to open items in Folders",
                                    info: "When enabled, single-click selects files and double-click opens them.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.double_click_folders,
                                    aria_label: "Double-click to open in folders",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().double_click_folders;
                                        state.settings.write().double_click_folders = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "lib-hidden",
                                    title: "Show hidden files and dot-folders",
                                    info: "Includes hidden system files inside the Folders browser.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.show_hidden_files,
                                    aria_label: "Show hidden files",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().show_hidden_files;
                                        state.settings.write().show_hidden_files = !v;
                                    },
                                }
                            }

                            div { class: "vlc-folder-list",
                                for folder in cfg.watched_folders.iter().cloned() {
                                    {
                                        let folder_key = folder.clone();
                                        rsx! {
                                            div { key: "wf-{folder}", class: "vlc-watched-folder-row",
                                                span { class: "vlc-watched-folder-path",
                                                    Folder { size: "13px" }
                                                    span { class: "vlc-mono", "{folder}" }
                                                }
                                                button {
                                                    class: "vlc-chip-btn",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        state.settings.write().watched_folders.retain(|f| f != &folder_key);
                                                    },
                                                    "Remove"
                                                }
                                            }
                                        }
                                    }
                                }
                                div { class: "vlc-add-folder-row",
                                    input {
                                        class: "vlc-set-text-input",
                                        r#type: "text",
                                        placeholder: "Add folder path (e.g. ~/Movies/4K)",
                                        value: "{new_folder_input}",
                                        onfocus: move |_| state.input_focused.set(true),
                                        onblur: move |_| state.input_focused.set(false),
                                        oninput: move |evt| new_folder_input.set(evt.value()),
                                    }
                                    button {
                                        class: "vlc-btn-secondary",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let val = (new_folder_input)().trim().to_string();
                                            if !val.is_empty() {
                                                let mut folders = state.settings.write();
                                                if !folders.watched_folders.iter().any(|f| f == &val) {
                                                    folders.watched_folders.push(val);
                                                }
                                                new_folder_input.set(String::new());
                                            }
                                        },
                                        "Add folder"
                                    }
                                }
                            }
                        }
                    },

                    SettingsCategory::Network => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Streaming & Discovery" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "net-cache",
                                    title: "Network stream caching",
                                    info: "Higher cache reduces buffering on HLS/IPTV streams at the cost of slower zapping.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for ms in [300u32, 1000, 3000] {
                                        button {
                                            key: "nc-{ms}",
                                            class: if cfg.network_cache_ms == ms { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().network_cache_ms = ms,
                                            "{ms} ms"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "net-proxy",
                                    title: "Proxy configuration",
                                    info: "Determines how HTTP/HTTPS streams and XMLTV EPG feeds connect.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for mode in ["System", "Manual", "None"] {
                                        button {
                                            key: "px-{mode}",
                                            class: if cfg.proxy_mode == mode { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().proxy_mode = mode.to_string(),
                                            "{mode}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "net-lan",
                                    title: "Local network discovery (SMB / UPnP / DLNA)",
                                    info: "Discovers NAS shares, Jellyfin, and Chromecast receivers on your LAN.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.enable_lan_discovery,
                                    aria_label: "Local network discovery",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().enable_lan_discovery;
                                        state.settings.write().enable_lan_discovery = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "net-epg",
                                    title: "Auto-match IPTV XMLTV guides",
                                    info: "Matches M3U playlists against XMLTV channel IDs automatically.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.auto_match_epg,
                                    aria_label: "Auto-match IPTV guides",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().auto_match_epg;
                                        state.settings.write().auto_match_epg = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Performance => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Decoding & Render Telemetry" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "perf-threads",
                                    title: "Software decoding threads",
                                    info: "Number of CPU threads allocated when hardware decoding is bypassed.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for t in ["Auto", "2", "4", "8"] {
                                        button {
                                            key: "th-{t}",
                                            class: if cfg.decode_threads == t { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().decode_threads = t.to_string(),
                                            "{t}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "perf-drop",
                                    title: "Drop late frames to preserve A/V sync",
                                    info: "Skips delayed frames under heavy CPU load instead of drifting audio.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.drop_late_frames,
                                    aria_label: "Drop late frames",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().drop_late_frames;
                                        state.settings.write().drop_late_frames = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "perf-zc",
                                    title: "GPU zero-copy compositing (Blitz / WebGPU)",
                                    info: "Keeps decoded video textures resident in GPU memory for 60fps+ UI overlays.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.gpu_zero_copy,
                                    aria_label: "GPU zero-copy compositing",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().gpu_zero_copy;
                                        state.settings.write().gpu_zero_copy = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "perf-hud",
                                    title: "Live Benchmark HUD (Ctrl+Shift+B)",
                                    info: "Shows frame budget, active renderer, live playback & frame metrics, and memory footprint.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: (state.perf_hud_open)(),
                                    aria_label: "Toggle Benchmark HUD",
                                    on_toggle: move |_| state.perf_hud_open.toggle(),
                                }
                            }
                        }
                    },

                    SettingsCategory::Recording => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Capture & Stream Recording" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "rec-dir",
                                    title: "Recording output folder",
                                    info: "Destination directory for Live TV DVR and manual stream recordings.",
                                    active_info,
                                }
                                input {
                                    class: "vlc-set-text-input vlc-mono",
                                    r#type: "text",
                                    value: "{cfg.record_dir}",
                                    onfocus: move |_| state.input_focused.set(true),
                                    onblur: move |_| state.input_focused.set(false),
                                    oninput: move |evt| state.settings.write().record_dir = evt.value(),
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "rec-fmt",
                                    title: "Container format",
                                    info: "MKV supports multiple audio and subtitle tracks without remuxing.",
                                    active_info,
                                }
                                div { class: "vlc-set-control",
                                    for fmt in ["MKV", "MP4", "TS"] {
                                        button {
                                            key: "rf-{fmt}",
                                            class: if cfg.record_format == fmt { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-seg-btn" },
                                            r#type: "button",
                                            onclick: move |_| state.settings.write().record_format = fmt.to_string(),
                                            "{fmt}"
                                        }
                                    }
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "rec-subs",
                                    title: "Include active subtitle track in recording",
                                    info: "Muxes selected closed captions or SRT subtitles into the recorded file.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.record_include_subs,
                                    aria_label: "Include subtitles in recording",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().record_include_subs;
                                        state.settings.write().record_include_subs = !v;
                                    },
                                }
                            }
                        }
                    },

                    SettingsCategory::Extensions => rsx! {
                        section { class: "vlc-set-group",
                            h3 { class: "vlc-set-group-title", "Built-In Add-ons & Plugins" }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ext-iptv",
                                    title: "Live TV & IPTV EPG (libiptv_plugin)",
                                    info: "Adds M3U/Xtream Codes channels, XMLTV timeline guide, and catch-up playback.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.ext_iptv,
                                    aria_label: "Enable IPTV add-on",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().ext_iptv;
                                        state.settings.write().ext_iptv = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ext-radio",
                                    title: "Radio Browser directory",
                                    info: "Browse community-maintained global internet radio stations in Network.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.ext_radio_browser,
                                    aria_label: "Enable Radio Browser",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().ext_radio_browser;
                                        state.settings.write().ext_radio_browser = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ext-osub",
                                    title: "OpenSubtitles hash lookup",
                                    info: "Search and download synchronized subtitles directly from the Subtitles panel.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.ext_opensubtitles,
                                    aria_label: "Enable OpenSubtitles",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().ext_opensubtitles;
                                        state.settings.write().ext_opensubtitles = !v;
                                    },
                                }
                            }

                            div { class: "vlc-set-row",
                                SettingLabel {
                                    id: "ext-discord",
                                    title: "Discord Rich Presence",
                                    info: "Displays current movie or music track status in your Discord profile.",
                                    active_info,
                                }
                                JuxToggle {
                                    checked: cfg.ext_discord_rpc,
                                    aria_label: "Enable Discord Rich Presence",
                                    on_toggle: move |_| {
                                        let v = state.settings.read().ext_discord_rpc;
                                        state.settings.write().ext_discord_rpc = !v;
                                    },
                                }
                            }
                        }
                    },
                }


            }
        }
    }
}
