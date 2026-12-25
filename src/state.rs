use crate::effects::{EqPreset, SpatializerState, VideoEffectsState};
use crate::theme::{AccentPreset, LayoutDir, ThemeMode};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavSection {
    Home,
    Videos,
    Music,
    Playlists,
    Folders,
    Network,
    Recent,
    Downloads,
    Settings,
}

impl NavSection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Videos => "Videos",
            Self::Music => "Music",
            Self::Playlists => "Playlists",
            Self::Folders => "Folders",
            Self::Network => "Network",
            Self::Recent => "Recent",
            Self::Downloads => "Downloads",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StageMode {
    #[default]
    Library,
    Embedded,
    Fullscreen,
    MiniPlayer,
}

impl StageMode {
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Embedded => "embedded",
            Self::Fullscreen => "fullscreen",
            Self::MiniPlayer => "mini-player",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AspectMode {
    #[default]
    Ratio16x9,
    Ratio21x9,
    Ratio4x3,
    Fill,
}

impl AspectMode {
    pub const ALL: [Self; 4] = [Self::Ratio16x9, Self::Ratio21x9, Self::Ratio4x3, Self::Fill];
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Ratio16x9 => "16:9",
            Self::Ratio21x9 => "21:9",
            Self::Ratio4x3 => "4:3",
            Self::Fill => "fill",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ratio16x9 => "16:9",
            Self::Ratio21x9 => "21:9",
            Self::Ratio4x3 => "4:3",
            Self::Fill => "Fill",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MediaKind {
    Video,
    Audio,
}

#[derive(Clone, PartialEq, Debug)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub artist_or_studio: String,
    pub codec: String,
    pub duration_secs: u32,
    pub resume_pct: f64,
    pub watched: bool,
    pub kind: MediaKind,
    pub resolution: String,
    /// Optional local filesystem path or remote stream URI playable by `libmpv`.
    pub source_uri: Option<String>,
}

impl MediaItem {
    /// Converts `source_uri` into a `dioxus_blitzplay::core::MediaSource` if present.
    pub fn to_media_source(&self) -> Option<dioxus_blitzplay::core::MediaSource> {
        let uri = self.source_uri.as_deref()?.trim();
        if uri.is_empty() {
            return None;
        }
        if uri.contains("://") {
            Some(dioxus_blitzplay::core::MediaSource::Url(uri.to_string()))
        } else {
            Some(dioxus_blitzplay::core::MediaSource::LocalFile(
                std::path::PathBuf::from(uri),
            ))
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum LocalFileAction {
    Media(MediaItem),
    Subtitle(String),
}

fn basename_from_path(raw: &str) -> &str {
    raw.rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(raw)
}

pub fn classify_local_file(path_or_name: &str) -> LocalFileAction {
    let trimmed = path_or_name.trim();
    let display_name = basename_from_path(trimmed);
    let lower = display_name.to_ascii_lowercase();
    if lower.ends_with(".srt")
        || lower.ends_with(".vtt")
        || lower.ends_with(".ass")
        || lower.ends_with(".ssa")
    {
        return LocalFileAction::Subtitle(display_name.to_string());
    }
    let ext = display_name
        .rsplit('.')
        .next()
        .unwrap_or("MEDIA")
        .to_ascii_uppercase();
    let stem = display_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(display_name)
        .replace(['_', '-'], " ");
    let is_audio = matches!(
        lower.rsplit('.').next().unwrap_or(""),
        "mp3" | "flac" | "wav" | "ogg" | "aac" | "m4a" | "opus" | "alac" | "wma"
    );
    let kind = if is_audio {
        MediaKind::Audio
    } else {
        MediaKind::Video
    };
    let slug: String = stem
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(18)
        .collect::<String>()
        .to_ascii_lowercase();
    LocalFileAction::Media(MediaItem {
        id: format!("local-{slug}"),
        title: if stem.is_empty() {
            display_name.to_string()
        } else {
            stem
        },
        subtitle: format!("Local file · {display_name}"),
        artist_or_studio: "Local Device".to_string(),
        codec: if is_audio {
            format!("{ext} · Stereo")
        } else {
            format!("{ext} · Hardware")
        },
        duration_secs: if is_audio { 245 } else { 720 },
        resume_pct: 0.0,
        watched: false,
        kind,
        resolution: if is_audio {
            ext
        } else {
            format!("{ext} Local")
        },
        source_uri: Some(trimmed.to_string()),
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    One,
    All,
}

impl RepeatMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Repeat: Off",
            Self::One => "Repeat: One",
            Self::All => "Repeat: All",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BookmarkItem {
    pub label: String,
    pub time_secs: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ControlBarProfile {
    Minimal,
    #[default]
    Standard,
    Pro,
}

impl ControlBarProfile {
    pub const ALL: [Self; 3] = [Self::Minimal, Self::Standard, Self::Pro];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal",
            Self::Standard => "Standard",
            Self::Pro => "Pro",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct EqBand {
    pub freq: &'static str,
    pub gain_db: f64,
}

/// Platform-agnostic playback interface so Web, Desktop, and Blitz share
/// identical UI behavior without depending on `document::eval`.
pub trait PlaybackEngine {
    fn toggle_play(&mut self);
    fn seek(&mut self, seconds: f64);
    fn set_volume(&mut self, volume_pct: f64);
}

#[derive(Clone, PartialEq, Debug)]
pub struct ShowPreset {
    pub folder: String,
    pub subtitle_delay_ms: i32,
    pub audio_delay_ms: i32,
    pub subtitle_font_px: u32,
    pub subtitle_track: String,
    pub audio_track: String,
    pub playback_speed: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct SettingsState {
    // General
    pub language: String,
    pub confirm_dialogs: bool,
    pub auto_updates: bool,
    pub show_whats_new: bool,
    pub single_instance: bool,
    pub developer_mode: bool,
    pub save_log: bool,
    pub log_verbosity: String,
    // Interface
    pub interface_scale: String,
    pub embedded_video: bool,
    pub remember_window: bool,
    pub always_on_top: bool,
    pub auto_hide_controls: bool,
    pub hide_delay_ms: u32,
    pub show_keypress_osd: bool,
    pub volume_bar_style: bool,
    pub always_show_player_bar: bool,
    pub high_contrast: bool,
    // Privacy
    pub save_recent_history: bool,
    pub remember_playback_pos: bool,
    pub history_ignore_regex: String,
    pub fetch_metadata_online: bool,
    pub scrobble_lastfm: bool,
    // Controls
    pub click_video_to_pause: bool,
    pub scroll_wheel_action: String,
    // Playback
    pub resume_behavior: String,
    pub start_paused: bool,
    pub autoplay_next: bool,
    pub replay_gain: String,
    // Video
    pub hw_accel: String,
    pub deinterlace: String,
    pub hdr_tonemap: bool,
    pub snapshot_format: String,
    // Audio
    pub audio_output: String,
    pub max_volume_pct: u32,
    pub audio_normalize: bool,
    pub time_stretch: bool,
    pub preferred_audio_lang: String,
    // Subtitles
    pub auto_load_subs: bool,
    pub preferred_sub_lang: String,
    pub sub_encoding: String,
    pub show_title_on_start: bool,
    // Library
    pub media_library_enabled: bool,
    pub auto_scan_folders: bool,
    pub show_hidden_files: bool,
    pub double_click_folders: bool,
    pub watched_folders: Vec<String>,
    // Network
    pub network_cache_ms: u32,
    pub proxy_mode: String,
    pub enable_lan_discovery: bool,
    pub auto_match_epg: bool,
    // Performance
    pub decode_threads: String,
    pub drop_late_frames: bool,
    pub low_latency_stream: bool,
    pub gpu_zero_copy: bool,
    // Recording
    pub record_dir: String,
    pub record_format: String,
    pub record_include_subs: bool,
    // Extensions
    pub ext_iptv: bool,
    pub ext_radio_browser: bool,
    pub ext_opensubtitles: bool,
    pub ext_discord_rpc: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            language: "English (US)".to_string(),
            confirm_dialogs: true,
            auto_updates: true,
            show_whats_new: true,
            single_instance: true,
            developer_mode: false,
            save_log: false,
            log_verbosity: "Errors and warnings".to_string(),
            interface_scale: "100%".to_string(),
            embedded_video: true,
            remember_window: true,
            always_on_top: false,
            auto_hide_controls: true,
            hide_delay_ms: 1200,
            show_keypress_osd: true,
            volume_bar_style: false,
            always_show_player_bar: true,
            high_contrast: false,
            save_recent_history: true,
            remember_playback_pos: true,
            history_ignore_regex: String::new(),
            fetch_metadata_online: true,
            scrobble_lastfm: false,
            click_video_to_pause: true,
            scroll_wheel_action: "Volume".to_string(),
            resume_behavior: "Ask".to_string(),
            start_paused: false,
            autoplay_next: true,
            replay_gain: "Track".to_string(),
            hw_accel: "Auto (VA-API / Metal / D3D11)".to_string(),
            deinterlace: "Auto".to_string(),
            hdr_tonemap: true,
            snapshot_format: "PNG".to_string(),
            audio_output: "Auto".to_string(),
            max_volume_pct: 200,
            audio_normalize: false,
            time_stretch: true,
            preferred_audio_lang: "English".to_string(),
            auto_load_subs: true,
            preferred_sub_lang: "English".to_string(),
            sub_encoding: "UTF-8".to_string(),
            show_title_on_start: true,
            media_library_enabled: true,
            auto_scan_folders: true,
            show_hidden_files: false,
            double_click_folders: false,
            watched_folders: vec![
                "~/Videos/Open Movies".to_string(),
                "~/Music/FLAC Sessions".to_string(),
                "~/Downloads".to_string(),
            ],
            network_cache_ms: 1000,
            proxy_mode: "System".to_string(),
            enable_lan_discovery: true,
            auto_match_epg: true,
            decode_threads: "Auto".to_string(),
            drop_late_frames: true,
            low_latency_stream: false,
            gpu_zero_copy: true,
            record_dir: "~/Videos/BlitzPlay Recordings".to_string(),
            record_format: "MKV".to_string(),
            record_include_subs: true,
            ext_iptv: true,
            ext_radio_browser: true,
            ext_opensubtitles: true,
            ext_discord_rpc: false,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlaylistEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub item_ids: Vec<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerControlId {
    Prev,
    Back10,
    Play,
    Fwd10,
    Next,
    Stop,
    Shuffle,
    Repeat,
    Speed,
    AbLoop,
    Snapshot,
    Bookmark,
    Subtitles,
    Effects,
    Queue,
    MiniPlayer,
    Fullscreen,
}

impl PlayerControlId {
    pub const PALETTE: [Self; 17] = [
        Self::Prev,
        Self::Back10,
        Self::Play,
        Self::Fwd10,
        Self::Next,
        Self::Stop,
        Self::Shuffle,
        Self::Repeat,
        Self::Speed,
        Self::AbLoop,
        Self::Snapshot,
        Self::Bookmark,
        Self::Subtitles,
        Self::Effects,
        Self::Queue,
        Self::MiniPlayer,
        Self::Fullscreen,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Prev => "Previous",
            Self::Back10 => "Back 10s",
            Self::Play => "Play / Pause",
            Self::Fwd10 => "Forward 10s",
            Self::Next => "Next",
            Self::Stop => "Stop",
            Self::Shuffle => "Shuffle",
            Self::Repeat => "Repeat",
            Self::Speed => "Speed",
            Self::AbLoop => "A-B Loop",
            Self::Snapshot => "Snapshot",
            Self::Bookmark => "Bookmark",
            Self::Subtitles => "Subtitles",
            Self::Effects => "Effects / EQ",
            Self::Queue => "Play Queue",
            Self::MiniPlayer => "Mini Player",
            Self::Fullscreen => "Fullscreen",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Prev => "Prev",
            Self::Back10 => "-10s",
            Self::Play => "Play",
            Self::Fwd10 => "+10s",
            Self::Next => "Next",
            Self::Stop => "Stop",
            Self::Shuffle => "Shuf",
            Self::Repeat => "Rep",
            Self::Speed => "1.0x",
            Self::AbLoop => "A-B",
            Self::Snapshot => "Snap",
            Self::Bookmark => "Mark",
            Self::Subtitles => "Subs",
            Self::Effects => "EQ",
            Self::Queue => "Queue",
            Self::MiniPlayer => "Mini",
            Self::Fullscreen => "Full",
        }
    }

    pub const fn category(self) -> ControlCategory {
        match self {
            Self::Prev
            | Self::Back10
            | Self::Play
            | Self::Fwd10
            | Self::Next
            | Self::Stop
            | Self::Shuffle
            | Self::Repeat => ControlCategory::Transport,
            Self::Speed | Self::AbLoop | Self::Snapshot | Self::Bookmark => {
                ControlCategory::PlaybackAndTools
            }
            Self::Subtitles | Self::Effects | Self::Queue | Self::MiniPlayer | Self::Fullscreen => {
                ControlCategory::PanelsAndView
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ControlCategory {
    Transport,
    PlaybackAndTools,
    PanelsAndView,
}

impl ControlCategory {
    pub const ALL: [Self; 3] = [Self::Transport, Self::PlaybackAndTools, Self::PanelsAndView];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Transport => "Transport",
            Self::PlaybackAndTools => "Playback & Tools",
            Self::PanelsAndView => "Panels & View",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerProfile {
    pub name: String,
    pub left: Vec<PlayerControlId>,
    pub right: Vec<PlayerControlId>,
}

pub fn default_player_profiles() -> Vec<PlayerProfile> {
    use PlayerControlId::*;
    vec![
        PlayerProfile {
            name: "Default".to_string(),
            left: vec![Prev, Play, Next],
            right: vec![Subtitles, Effects, Queue, MiniPlayer, Fullscreen],
        },
        PlayerProfile {
            name: "Movies".to_string(),
            left: vec![Back10, Play, Fwd10],
            right: vec![Speed, Subtitles, Effects, Fullscreen],
        },
        PlayerProfile {
            name: "Shows".to_string(),
            left: vec![Prev, Back10, Play, Fwd10, Next],
            right: vec![Subtitles, Queue, Fullscreen],
        },
        PlayerProfile {
            name: "Music".to_string(),
            left: vec![Shuffle, Prev, Play, Next, Repeat],
            right: vec![Effects, Queue, MiniPlayer],
        },
        PlayerProfile {
            name: "Work".to_string(),
            left: vec![Back10, Play, Fwd10, Stop],
            right: vec![Speed, AbLoop, Snapshot, Bookmark, Fullscreen],
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DownloadStatus {
    Downloading,
    Paused,
    Queued,
    Completed,
    Failed,
}

impl DownloadStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Downloading => "Downloading",
            Self::Paused => "Paused",
            Self::Queued => "Queued",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct DownloadJob {
    pub id: String,
    pub title: String,
    pub url: String,
    pub format: String,
    pub quality: String,
    pub container: String,
    pub size_label: String,
    pub speed_label: String,
    pub eta_label: String,
    pub progress_pct: f64,
    pub embed_subs: bool,
    pub status: DownloadStatus,
    pub segments: u8,
    pub resumable: bool,
    pub category: String,
    pub added_at: String,
}

#[derive(Clone, Copy)]
pub struct PlayerState {
    pub theme_mode: Signal<ThemeMode>,
    pub accent_preset: Signal<AccentPreset>,
    pub layout_dir: Signal<LayoutDir>,
    pub sidebar_collapsed: Signal<bool>,
    pub active_section: Signal<NavSection>,
    pub nav_history: Signal<Vec<NavSection>>,
    pub nav_cursor: Signal<usize>,
    pub command_open: Signal<bool>,
    pub perf_hud_open: Signal<bool>,
    pub control_bar_profile: Signal<ControlBarProfile>,
    pub quick_open_notice: Signal<Option<String>>,
    pub queue_open: Signal<bool>,
    pub queue_shuffle: Signal<bool>,
    pub repeat_mode: Signal<RepeatMode>,
    pub bookmarks: Signal<Vec<BookmarkItem>>,
    pub eq_open: Signal<bool>,
    pub subtitles_open: Signal<bool>,
    pub subtitle_track: Signal<String>,
    pub subtitle_delay_ms: Signal<i32>,
    pub subtitle_font_px: Signal<u32>,
    pub audio_track: Signal<String>,
    pub sleep_timer: Signal<String>,
    pub mini_player: Signal<bool>,
    pub stage_mode: Signal<StageMode>,
    pub aspect_mode: Signal<AspectMode>,
    pub loop_a: Signal<Option<f64>>,
    pub loop_b: Signal<Option<f64>>,
    pub is_playing: Signal<bool>,
    pub position_secs: Signal<f64>,
    pub volume_pct: Signal<f64>,
    pub playback_speed: Signal<f64>,
    pub eq_enabled: Signal<bool>,
    pub eq_preset: Signal<EqPreset>,
    pub eq_preamp_db: Signal<f64>,
    pub video_effects: Signal<VideoEffectsState>,
    pub spatializer: Signal<SpatializerState>,
    pub eq_bands: Signal<Vec<EqBand>>,
    pub active_index: Signal<usize>,
    pub library: Signal<Vec<MediaItem>>,
    pub settings: Signal<SettingsState>,
    pub show_presets: Signal<Vec<ShowPreset>>,
    pub customize_open: Signal<bool>,
    pub onboarding_open: Signal<bool>,
    pub playlists: Signal<Vec<PlaylistEntry>>,
    pub pinned_folders: Signal<Vec<String>>,
    pub active_folder: Signal<String>,
    pub stage_visible: Signal<bool>,
    pub profiles: Signal<Vec<PlayerProfile>>,
    pub active_profile_idx: Signal<usize>,
    pub cone_menu_open: Signal<bool>,
    pub context_menu_open: Signal<bool>,
    pub hide_ui: Signal<bool>,
    pub osd_message: Signal<Option<(String, String)>>,
    pub resume_pill_dismissed: Signal<bool>,
    pub mobile_more_open: Signal<bool>,
    pub drag_active: Signal<bool>,
    pub context_menu_pos: Signal<(f64, f64)>,
    pub downloads: Signal<Vec<DownloadJob>>,
    pub dl_speed_limit_mbps: Signal<Option<u32>>,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            theme_mode: Signal::new(ThemeMode::Dark),
            accent_preset: Signal::new(AccentPreset::VlcOrange),
            layout_dir: Signal::new(LayoutDir::Ltr),
            sidebar_collapsed: Signal::new(false),
            active_section: Signal::new(NavSection::Home),
            nav_history: Signal::new(vec![NavSection::Home]),
            nav_cursor: Signal::new(0),
            command_open: Signal::new(false),
            perf_hud_open: Signal::new(false),
            control_bar_profile: Signal::new(ControlBarProfile::Standard),
            quick_open_notice: Signal::new(None),
            queue_open: Signal::new(false),
            queue_shuffle: Signal::new(false),
            repeat_mode: Signal::new(RepeatMode::Off),
            bookmarks: Signal::new(vec![
                BookmarkItem {
                    label: "Opening Panorama".to_string(),
                    time_secs: 45,
                },
                BookmarkItem {
                    label: "Key Action Beat".to_string(),
                    time_secs: 340,
                },
            ]),
            eq_open: Signal::new(false),
            subtitles_open: Signal::new(false),
            subtitle_track: Signal::new("en".to_string()),
            subtitle_delay_ms: Signal::new(0),
            subtitle_font_px: Signal::new(18),
            audio_track: Signal::new("en-51".to_string()),
            sleep_timer: Signal::new("Off".to_string()),
            mini_player: Signal::new(false),
            stage_mode: Signal::new(StageMode::Embedded),
            aspect_mode: Signal::new(AspectMode::Ratio16x9),
            loop_a: Signal::new(None),
            loop_b: Signal::new(None),
            is_playing: Signal::new(false),
            position_secs: Signal::new(142.0),
            volume_pct: Signal::new(100.0),
            playback_speed: Signal::new(1.0),
            eq_enabled: Signal::new(true),
            eq_preset: Signal::new(EqPreset::Flat),
            eq_preamp_db: Signal::new(0.0),
            video_effects: Signal::new(VideoEffectsState::default()),
            spatializer: Signal::new(SpatializerState::default()),
            eq_bands: Signal::new(default_eq_bands()),
            active_index: Signal::new(0),
            library: Signal::new(sample_library()),
            settings: Signal::new(SettingsState::default()),
            show_presets: Signal::new(vec![ShowPreset {
                folder: "Blender Open Movies".to_string(),
                subtitle_delay_ms: -150,
                audio_delay_ms: 0,
                subtitle_font_px: 20,
                subtitle_track: "en".to_string(),
                audio_track: "en-51".to_string(),
                playback_speed: 1.0,
            }]),
            customize_open: Signal::new(false),
            onboarding_open: Signal::new(false),
            playlists: Signal::new(vec![
                PlaylistEntry {
                    id: "favorites".to_string(),
                    name: "Favorites".to_string(),
                    description: "Starred movies & hi-res audio sessions".to_string(),
                    item_ids: vec!["sintel", "midnight-synth", "lofi-rain"],
                },
                PlaylistEntry {
                    id: "4k-hdr".to_string(),
                    name: "4K HDR Showcase".to_string(),
                    description: "Reference open movies for color & surround checks".to_string(),
                    item_ids: vec!["sintel", "tears-of-steel", "big-buck-bunny"],
                },
                PlaylistEntry {
                    id: "late-night-flac".to_string(),
                    name: "Late Night FLAC".to_string(),
                    description: "Lossless 24-bit & 96kHz chill queue".to_string(),
                    item_ids: vec!["midnight-synth", "lofi-rain", "acoustic-dawn"],
                },
            ]),
            pinned_folders: Signal::new(vec![
                "~/Videos/Open Movies".to_string(),
                "~/Music/FLAC Sessions".to_string(),
            ]),
            active_folder: Signal::new("~/Videos/Open Movies".to_string()),
            stage_visible: Signal::new(true),
            profiles: Signal::new(default_player_profiles()),
            active_profile_idx: Signal::new(0),
            cone_menu_open: Signal::new(false),
            context_menu_open: Signal::new(false),
            hide_ui: Signal::new(false),
            osd_message: Signal::new(None),
            resume_pill_dismissed: Signal::new(false),
            mobile_more_open: Signal::new(false),
            downloads: Signal::new(vec![
                DownloadJob {
                    id: "dl-1".to_string(),
                    title: "Sintel (4K HDR Remaster)".to_string(),
                    url: "https://media.blender.org/sintel-4k-hdr.m3u8".to_string(),
                    format: "Video + Audio".to_string(),
                    quality: "2160p 4K".to_string(),
                    container: "MKV".to_string(),
                    size_label: "1.18 GB / 1.84 GB".to_string(),
                    speed_label: "18.4 MB/s".to_string(),
                    eta_label: "00:36".to_string(),
                    progress_pct: 64.0,
                    embed_subs: true,
                    status: DownloadStatus::Downloading,
                    segments: 8,
                    resumable: true,
                    category: "Video".to_string(),
                    added_at: "14:18".to_string(),
                },
                DownloadJob {
                    id: "dl-2".to_string(),
                    title: "Kuala Lumpur Rain — Live Lo-Fi Stream".to_string(),
                    url: "https://youtu.be/kuala-lumpur-rain-flac".to_string(),
                    format: "Audio Only".to_string(),
                    quality: "FLAC 24-bit".to_string(),
                    container: "FLAC".to_string(),
                    size_label: "84.2 MB / 84.2 MB".to_string(),
                    speed_label: "Done".to_string(),
                    eta_label: "00:00".to_string(),
                    progress_pct: 100.0,
                    embed_subs: false,
                    status: DownloadStatus::Completed,
                    segments: 4,
                    resumable: true,
                    category: "Audio".to_string(),
                    added_at: "13:52".to_string(),
                },
                DownloadJob {
                    id: "dl-3".to_string(),
                    title: "Cosmos Laundromat (Director's Cut)".to_string(),
                    url: "https://vimeo.com/blender/cosmos-laundromat".to_string(),
                    format: "Video + Audio".to_string(),
                    quality: "1080p60".to_string(),
                    container: "MP4".to_string(),
                    size_label: "0 MB / 920 MB".to_string(),
                    speed_label: "Queued".to_string(),
                    eta_label: "--:--".to_string(),
                    progress_pct: 0.0,
                    embed_subs: true,
                    status: DownloadStatus::Queued,
                    segments: 8,
                    resumable: true,
                    category: "Video".to_string(),
                    added_at: "14:21".to_string(),
                },
            ]),
            dl_speed_limit_mbps: Signal::new(None),
            drag_active: Signal::new(false),
            context_menu_pos: Signal::new((160.0, 120.0)),
        }
    }

    pub fn navigate_to(&mut self, section: NavSection) {
        self.osd_message.set(None);
        if (self.active_section)() == section {
            return;
        }
        let cursor = (self.nav_cursor)();
        let mut hist = self.nav_history.write();
        hist.truncate(cursor + 1);
        hist.push(section);
        let new_cursor = hist.len() - 1;
        drop(hist);
        self.nav_cursor.set(new_cursor);
        self.active_section.set(section);
    }

    pub fn ingest_local_paths(&mut self, paths: Vec<std::path::PathBuf>) -> LocalIngestResult {
        let mut media_items: Vec<(MediaItem, std::path::PathBuf)> = Vec::new();
        let mut subtitle_paths: Vec<std::path::PathBuf> = Vec::new();
        let mut loaded_sub: Option<String> = None;

        for path in paths {
            let raw = path.to_string_lossy().to_string();
            if raw.trim().is_empty() {
                continue;
            }
            match classify_local_file(&raw) {
                LocalFileAction::Subtitle(sub) => {
                    self.subtitle_track.set(sub.clone());
                    loaded_sub = Some(sub);
                    subtitle_paths.push(path);
                }
                LocalFileAction::Media(item) => {
                    media_items.push((item, path));
                }
            }
        }

        let added_media = media_items.len();
        let first_media_path = media_items.first().map(|(_, p)| p.clone());
        let first_is_video = media_items
            .first()
            .is_some_and(|(m, _)| m.kind == MediaKind::Video);

        if added_media > 0 {
            // Insert in reverse so the first selected file lands at index 0.
            let mut lib = self.library.write();
            for (item, _) in media_items.into_iter().rev() {
                lib.insert(0, item);
            }
            drop(lib);

            self.active_index.set(0);
            self.position_secs.set(0.0);
            self.is_playing.set(true);
            if first_is_video {
                self.stage_visible.set(true);
                if (self.stage_mode)() == StageMode::Library {
                    self.stage_mode.set(StageMode::Embedded);
                }
            }
            let title = self.current_item().title;
            let msg = if added_media == 1 {
                format!("Playing {title}")
            } else {
                format!("Added {added_media} files · Playing {title}")
            };
            self.show_osd("Media", msg);
        } else if let Some(sub) = loaded_sub {
            self.show_osd("Subtitles", format!("Loaded {sub}"));
        }

        LocalIngestResult {
            added_media,
            first_media_path,
            subtitle_paths,
        }
    }

    pub fn can_go_back(&self) -> bool {
        (self.nav_cursor)() > 0
    }

    pub fn can_go_forward(&self) -> bool {
        let cursor = (self.nav_cursor)();
        cursor + 1 < self.nav_history.read().len()
    }

    pub fn go_back(&mut self) {
        let cursor = (self.nav_cursor)();
        if cursor > 0 {
            let next_cursor = cursor - 1;
            let section = self.nav_history.read()[next_cursor];
            self.nav_cursor.set(next_cursor);
            self.active_section.set(section);
            self.osd_message.set(None);
        }
    }

    pub fn go_forward(&mut self) {
        let cursor = (self.nav_cursor)();
        let len = self.nav_history.read().len();
        if cursor + 1 < len {
            let next_cursor = cursor + 1;
            let section = self.nav_history.read()[next_cursor];
            self.nav_cursor.set(next_cursor);
            self.active_section.set(section);
            self.osd_message.set(None);
        }
    }

    pub fn show_osd(&mut self, key_label: &str, action_label: impl Into<String>) {
        if self.settings.read().show_keypress_osd {
            self.osd_message
                .set(Some((key_label.to_string(), action_label.into())));
        }
    }

    pub fn current_item(&self) -> MediaItem {
        let items = self.library.read();
        let idx = (*self.active_index.read()).min(items.len().saturating_sub(1));
        items[idx].clone()
    }
}

impl PlaybackEngine for PlayerState {
    fn toggle_play(&mut self) {
        self.is_playing.toggle();
    }

    fn seek(&mut self, seconds: f64) {
        let max_secs = f64::from(self.current_item().duration_secs);
        self.position_secs.set(seconds.clamp(0.0, max_secs));
    }

    fn set_volume(&mut self, volume_pct: f64) {
        self.volume_pct.set(volume_pct.clamp(0.0, 200.0));
    }
}

#[derive(Clone, Debug, Default)]
pub struct LocalIngestResult {
    pub added_media: usize,
    pub first_media_path: Option<std::path::PathBuf>,
    pub subtitle_paths: Vec<std::path::PathBuf>,
}

/// Loads and starts playing the library item at `idx` in both UI state and `PlayerContext` (`libmpv`).
pub fn play_item_at(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    idx: usize,
    seek_secs: Option<f64>,
) {
    let item = {
        let lib = state.library.read();
        if lib.is_empty() {
            return;
        }
        lib[idx.min(lib.len() - 1)].clone()
    };

    let start_pos = seek_secs.unwrap_or(0.0).max(0.0);
    state.active_index.set(idx);
    state.position_secs.set(start_pos);
    state.is_playing.set(true);
    if item.kind == MediaKind::Video {
        state.stage_visible.set(true);
        if (state.stage_mode)() == StageMode::Library {
            state.stage_mode.set(StageMode::Embedded);
        }
    }

    if let Some(eng) = engine {
        if let Some(src) = item.to_media_source() {
            let vol = (state.volume_pct)();
            let speed = (state.playback_speed)();
            eng.load(src);
            eng.set_volume(vol);
            if (eng.state)().muted != (vol <= 0.1) {
                eng.toggle_mute();
            }
            eng.set_speed(speed);
            eng.play();
            if start_pos > 0.5 {
                eng.seek(start_pos);
            }
        } else if !cfg!(target_arch = "wasm32") {
            state.is_playing.set(false);
            state.show_osd(
                "Demo Item",
                "Click Open (Ctrl+O) or drop a local video/music file to play",
            );
        } else {
            eng.play();
            if start_pos > 0.5 {
                eng.seek(start_pos);
            }
        }
    }
}

/// Toggles playback on the currently active library item, automatically loading its `MediaSource`
/// into `libmpv` if the engine hasn't loaded it yet.
pub fn toggle_play_current(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) {
    let currently_playing = (state.is_playing)();
    if let Some(eng) = engine {
        if currently_playing {
            eng.pause();
            state.is_playing.set(false);
            return;
        }
        let item = state.current_item();
        let eng_uri = (eng.state)().source.as_ref().map(|s| s.as_uri());
        if let Some(src) = item.to_media_source() {
            let needs_load = eng_uri.as_deref() != Some(src.as_uri().as_str());
            if needs_load {
                let vol = (state.volume_pct)();
                let speed = (state.playback_speed)();
                eng.load(src);
                eng.set_volume(vol);
                if (eng.state)().muted != (vol <= 0.1) {
                    eng.toggle_mute();
                }
                eng.set_speed(speed);
            }
            eng.play();
            state.is_playing.set(true);
        } else if eng_uri.is_some() {
            // A network stream or live TV channel is already loaded in the engine.
            eng.play();
            state.is_playing.set(true);
        } else if !cfg!(target_arch = "wasm32") {
            state.is_playing.set(false);
            state.show_osd(
                "No Media",
                "Click Open (Ctrl+O) or drop a local video/music file to play",
            );
        } else {
            eng.toggle_play();
            state.toggle_play();
        }
    } else {
        state.toggle_play();
    }
}

/// Advances to the next item in the library and loads/plays it in `PlayerContext`.
pub fn play_next_item(state: PlayerState, engine: Option<dioxus_blitzplay::PlayerContext>) {
    let total = state.library.read().len();
    if total == 0 {
        return;
    }
    let next = ((state.active_index)() + 1) % total;
    play_item_at(state, engine, next, None);
}

/// Moves to the previous item in the library and loads/plays it in `PlayerContext`.
pub fn play_prev_item(state: PlayerState, engine: Option<dioxus_blitzplay::PlayerContext>) {
    let total = state.library.read().len();
    if total == 0 {
        return;
    }
    let cur = (state.active_index)();
    let prev = if cur == 0 { total - 1 } else { cur - 1 };
    play_item_at(state, engine, prev, None);
}

/// Updates volume in both UI state and `PlayerContext` (syncing mute state when volume hits 0).
pub fn set_volume_with_engine(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    volume_pct: f64,
) {
    let clamped = volume_pct.clamp(0.0, 200.0);
    state.set_volume(clamped);
    if let Some(eng) = engine {
        eng.set_volume(clamped);
        if (eng.state)().muted != (clamped <= 0.1) {
            eng.toggle_mute();
        }
    }
}

/// Ingests local filesystem paths into the library and immediately loads/plays the first media file
/// (plus any external subtitle files) in `PlayerContext`.
pub fn open_and_play_paths(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    paths: Vec<std::path::PathBuf>,
) -> usize {
    let res = state.ingest_local_paths(paths);
    if let Some(eng) = engine {
        if let Some(first_media) = res.first_media_path {
            let vol = (state.volume_pct)();
            let speed = (state.playback_speed)();
            eng.load(dioxus_blitzplay::core::MediaSource::LocalFile(first_media));
            eng.set_volume(vol);
            if (eng.state)().muted != (vol <= 0.1) {
                eng.toggle_mute();
            }
            eng.set_speed(speed);
            eng.play();
        }
        for sub_path in res.subtitle_paths {
            eng.add_subtitle_file(&sub_path);
        }
    }
    res.added_media
}

pub fn use_player_state() -> PlayerState {
    use_context::<PlayerState>()
}

pub fn format_time(secs: u32) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

fn default_eq_bands() -> Vec<EqBand> {
    vec![
        EqBand {
            freq: "60 Hz",
            gain_db: 2.0,
        },
        EqBand {
            freq: "170 Hz",
            gain_db: 1.5,
        },
        EqBand {
            freq: "310 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "600 Hz",
            gain_db: -0.5,
        },
        EqBand {
            freq: "1 kHz",
            gain_db: 0.5,
        },
        EqBand {
            freq: "3 kHz",
            gain_db: 1.5,
        },
        EqBand {
            freq: "6 kHz",
            gain_db: 2.5,
        },
        EqBand {
            freq: "12 kHz",
            gain_db: 3.0,
        },
        EqBand {
            freq: "14 kHz",
            gain_db: 2.0,
        },
        EqBand {
            freq: "16 kHz",
            gain_db: 1.0,
        },
    ]
}

fn sample_library() -> Vec<MediaItem> {
    vec![
        MediaItem {
            id: "sintel".to_string(),
            title: "Sintel (Open Movie)".to_string(),
            subtitle: "Blender Foundation · 4K HDR".to_string().to_string(),
            artist_or_studio: "Blender Studio".to_string(),
            codec: "AV1 · Opus 5.1".to_string(),
            duration_secs: 888,
            resume_pct: 64.0,
            watched: false,
            kind: MediaKind::Video,
            resolution: "4K HDR".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "big-buck-bunny".to_string(),
            title: "Big Buck Bunny".to_string(),
            subtitle: "Blender Foundation · 60fps".to_string().to_string(),
            artist_or_studio: "Blender Studio".to_string(),
            codec: "H.265 · AAC".to_string(),
            duration_secs: 596,
            resume_pct: 28.0,
            watched: false,
            kind: MediaKind::Video,
            resolution: "1080p60".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "tears-of-steel".to_string(),
            title: "Tears of Steel".to_string(),
            subtitle: "Sci-Fi Short · Surround 5.1".to_string().to_string(),
            artist_or_studio: "Mango Project".to_string(),
            codec: "HEVC · AC3".to_string(),
            duration_secs: 734,
            resume_pct: 100.0,
            watched: true,
            kind: MediaKind::Video,
            resolution: "4K".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "cosmos-laundromat".to_string(),
            title: "Cosmos Laundromat".to_string(),
            subtitle: "Blender Institute · 4K Dolby Vision"
                .to_string()
                .to_string(),
            artist_or_studio: "Blender Studio".to_string(),
            codec: "AV1 · Atmos 7.1".to_string(),
            duration_secs: 730,
            resume_pct: 42.0,
            watched: false,
            kind: MediaKind::Video,
            resolution: "4K DV".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "spring-open-movie".to_string(),
            title: "Spring (Open Movie)".to_string(),
            subtitle: "Blender Studio · 4K 60fps".to_string().to_string(),
            artist_or_studio: "Blender Studio".to_string(),
            codec: "HEVC · Opus 5.1".to_string(),
            duration_secs: 464,
            resume_pct: 15.0,
            watched: false,
            kind: MediaKind::Video,
            resolution: "4K60".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "midnight-synth".to_string(),
            title: "Midnight Analog".to_string(),
            subtitle: "Synthwave Sessions · FLAC".to_string().to_string(),
            artist_or_studio: "Neon Tape Collective".to_string(),
            codec: "FLAC 24-bit".to_string(),
            duration_secs: 248,
            resume_pct: 0.0,
            watched: false,
            kind: MediaKind::Audio,
            resolution: "24-bit FLAC".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "lofi-rain".to_string(),
            title: "Kuala Lumpur Rain".to_string(),
            subtitle: "Late Night Beats · Hi-Res".to_string().to_string(),
            artist_or_studio: "Petaling Sound Lab".to_string(),
            codec: "FLAC 96kHz".to_string(),
            duration_secs: 214,
            resume_pct: 0.0,
            watched: false,
            kind: MediaKind::Audio,
            resolution: "96kHz FLAC".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "acoustic-dawn".to_string(),
            title: "Acoustic Dawn".to_string(),
            subtitle: "Unplugged Live · Opus".to_string().to_string(),
            artist_or_studio: "Studio Session".to_string(),
            codec: "Opus 256k".to_string(),
            duration_secs: 302,
            resume_pct: 0.0,
            watched: false,
            kind: MediaKind::Audio,
            resolution: "Opus Hi-Fi".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "tokyo-tape".to_string(),
            title: "Tokyo Midnight Tape".to_string(),
            subtitle: "Analog Cassette · FLAC".to_string().to_string(),
            artist_or_studio: "Shibuya Lo-Fi Lab".to_string(),
            codec: "FLAC 24-bit".to_string(),
            duration_secs: 268,
            resume_pct: 0.0,
            watched: false,
            kind: MediaKind::Audio,
            resolution: "24-bit FLAC".to_string(),
            source_uri: None,
        },
        MediaItem {
            id: "analog-horizon".to_string(),
            title: "Analog Horizon".to_string(),
            subtitle: "Ambient Modular · Hi-Res".to_string().to_string(),
            artist_or_studio: "Nordic Modular".to_string(),
            codec: "FLAC 96kHz".to_string(),
            duration_secs: 344,
            resume_pct: 0.0,
            watched: false,
            kind: MediaKind::Audio,
            resolution: "96kHz FLAC".to_string(),
            source_uri: None,
        },
    ]
}

#[cfg(test)]
mod playback_source_tests {
    use super::*;
    use dioxus_blitzplay::core::MediaSource;

    #[test]
    fn classify_windows_video_path_preserves_full_source_uri_and_clean_title() {
        let raw = r"C:\Users\AhsanMalik\Videos\1080P_4000K_453619511.mp4";
        match classify_local_file(raw) {
            LocalFileAction::Media(item) => {
                assert_eq!(item.title, "1080P 4000K 453619511");
                assert_eq!(item.kind, MediaKind::Video);
                assert_eq!(item.source_uri.as_deref(), Some(raw));
                assert_eq!(
                    item.to_media_source(),
                    Some(MediaSource::LocalFile(std::path::PathBuf::from(raw)))
                );
            }
            _ => panic!("expected video media item"),
        }
    }

    #[test]
    fn classify_posix_audio_path_marks_audio_and_resolves_media_source() {
        let raw = "/home/ahsan/Music/midnight-analog.flac";
        match classify_local_file(raw) {
            LocalFileAction::Media(item) => {
                assert_eq!(item.title, "midnight analog");
                assert_eq!(item.kind, MediaKind::Audio);
                assert_eq!(item.source_uri.as_deref(), Some(raw));
                assert!(matches!(
                    item.to_media_source(),
                    Some(MediaSource::LocalFile(_))
                ));
            }
            _ => panic!("expected audio media item"),
        }
    }

    #[test]
    fn classify_subtitle_extracts_basename() {
        let raw = r"D:\Subtitles\sintel_en.srt";
        assert_eq!(
            classify_local_file(raw),
            LocalFileAction::Subtitle("sintel_en.srt".to_string())
        );
    }

    #[test]
    fn sample_catalog_items_have_no_fake_local_path() {
        let items = sample_library();
        assert!(!items.is_empty());
        assert!(items
            .iter()
            .all(|m| m.source_uri.is_none() && m.to_media_source().is_none()));
    }
}
