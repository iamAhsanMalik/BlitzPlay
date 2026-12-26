use crate::effects::{EqPreset, SpatializerState, VideoEffectsState};
use crate::theme::{AccentPreset, LayoutDir, ThemeMode};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MediaKind {
    Video,
    Audio,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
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
    /// Unix epoch timestamp (seconds) when this item was last played or opened.
    #[serde(default)]
    pub last_played_at: u64,
    /// Optional thumbnail URL (e.g. YouTube `hqdefault.jpg` or local JPEG `data:` URI).
    #[serde(default)]
    pub thumbnail_url: Option<String>,
}

/// Returns the current Unix epoch timestamp in seconds across Native and Web.
pub fn current_epoch_secs() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (js_sys::Date::now() / 1000.0).max(0.0) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

impl MediaItem {
    /// Returns the explicit thumbnail URL/data-URI or auto-derives a YouTube thumbnail when possible.
    pub fn resolved_thumbnail(&self) -> Option<String> {
        if let Some(ref thumb) = self.thumbnail_url {
            if !thumb.trim().is_empty() {
                return Some(thumb.clone());
            }
        }
        self.source_uri
            .as_deref()
            .and_then(crate::web_media::youtube_thumbnail_url)
    }

    /// Returns true if this item represents a remote network / YouTube / IPTV stream.
    pub fn is_network_stream(&self) -> bool {
        if let Some(uri) = self.source_uri.as_deref() {
            let lower = uri.trim().to_ascii_lowercase();
            if lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("rtsp://")
                || lower.starts_with("rtmp://")
                || lower.starts_with("edl://")
            {
                return true;
            }
        }
        self.id.starts_with("stream-item-")
            || self.artist_or_studio.eq_ignore_ascii_case("YouTube")
            || self.artist_or_studio.eq_ignore_ascii_case("Network")
    }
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
        last_played_at: 0,
        thumbnail_url: None,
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

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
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
    pub seek_step_secs: u32,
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
            seek_step_secs: 5,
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

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlaylistEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub item_ids: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SavedStream {
    pub id: String,
    pub name: String,
    pub url: String,
    pub group: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SmartPlaylist {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub item_ids: Vec<String>,
}

/// Computes dynamic auto-organized smart playlists from the current library.
pub fn compute_smart_playlists(library: &[MediaItem]) -> Vec<SmartPlaylist> {
    let mut continue_watching: Vec<(u64, String)> = library
        .iter()
        .filter(|m| m.resume_pct > 1.0 && m.resume_pct < 95.0 && !m.watched)
        .map(|m| (m.last_played_at, m.id.clone()))
        .collect();
    continue_watching.sort_by_key(|a| std::cmp::Reverse(a.0));

    let mut recently_played: Vec<(u64, String)> = library
        .iter()
        .filter(|m| m.last_played_at > 0 || m.resume_pct > 0.0 || m.watched)
        .map(|m| (m.last_played_at, m.id.clone()))
        .collect();
    recently_played.sort_by_key(|a| std::cmp::Reverse(a.0));

    let network_ids: Vec<String> = library
        .iter()
        .filter(|m| m.is_network_stream())
        .map(|m| m.id.clone())
        .collect();

    let local_video_ids: Vec<String> = library
        .iter()
        .filter(|m| m.kind == MediaKind::Video && !m.is_network_stream())
        .map(|m| m.id.clone())
        .collect();

    let audio_ids: Vec<String> = library
        .iter()
        .filter(|m| m.kind == MediaKind::Audio)
        .map(|m| m.id.clone())
        .collect();

    let unwatched_ids: Vec<String> = library
        .iter()
        .filter(|m| !m.watched && m.resume_pct <= 1.0)
        .map(|m| m.id.clone())
        .collect();

    vec![
        SmartPlaylist {
            id: "smart-continue",
            name: "Continue Watching",
            description: "In-progress videos and streams ready to resume",
            item_ids: continue_watching.into_iter().map(|(_, id)| id).collect(),
        },
        SmartPlaylist {
            id: "smart-recent",
            name: "Recently Played",
            description: "Latest local files and network streams in chronological order",
            item_ids: recently_played.into_iter().map(|(_, id)| id).collect(),
        },
        SmartPlaylist {
            id: "smart-network",
            name: "YouTube & Network",
            description: "All YouTube videos, HLS/DASH streams, and IPTV links",
            item_ids: network_ids,
        },
        SmartPlaylist {
            id: "smart-local-videos",
            name: "Local Videos",
            description: "Videos opened from your local device",
            item_ids: local_video_ids,
        },
        SmartPlaylist {
            id: "smart-audio",
            name: "Music & Audio",
            description: "All FLAC, MP3, Opus, and audio tracks in your library",
            item_ids: audio_ids,
        },
        SmartPlaylist {
            id: "smart-unwatched",
            name: "Unwatched",
            description: "Queued items you have not started yet",
            item_ids: unwatched_ids,
        },
    ]
}

/// Auto-organizes the current library into reusable grouped custom playlists
/// (updating existing auto-organized playlists in-place without duplicating).
pub fn auto_organize_playlists(mut state: PlayerState) -> usize {
    let library = state.library.read().clone();
    if library.is_empty() {
        state.show_osd(
            "Playlists",
            "Add local files or streams first to auto-organize",
        );
        return 0;
    }

    let smart = compute_smart_playlists(&library);
    let mut created_or_updated = 0usize;
    {
        let mut playlists = state.playlists.write();
        for group in smart {
            if group.item_ids.is_empty() {
                continue;
            }
            let auto_id = format!("auto-{}", group.id);
            let entry = PlaylistEntry {
                id: auto_id.clone(),
                name: format!("Auto: {}", group.name),
                description: group.description.to_string(),
                item_ids: group.item_ids,
            };
            if let Some(existing) = playlists.iter_mut().find(|p| p.id == auto_id) {
                *existing = entry;
            } else {
                playlists.push(entry);
            }
            created_or_updated += 1;
        }
    }
    state.show_osd(
        "Playlists",
        format!("Auto-organized {created_or_updated} playlists"),
    );
    created_or_updated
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
            left: vec![Prev, Back10, Play, Fwd10, Next],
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

#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleCue {
    pub start_secs: f64,
    pub end_secs: f64,
    pub text: String,
}

#[allow(dead_code)]
fn parse_subtitle_timestamp(raw: &str) -> Option<f64> {
    let cleaned = raw.trim().replace(',', ".");
    let parts: Vec<&str> = cleaned.split(':').collect();
    match parts.as_slice() {
        [h, m, s] => {
            let hh: f64 = h.trim().parse().ok()?;
            let mm: f64 = m.trim().parse().ok()?;
            let ss: f64 = s.trim().parse().ok()?;
            Some(hh * 3600.0 + mm * 60.0 + ss)
        }
        [m, s] => {
            let mm: f64 = m.trim().parse().ok()?;
            let ss: f64 = s.trim().parse().ok()?;
            Some(mm * 60.0 + ss)
        }
        _ => None,
    }
}

#[allow(dead_code)]
fn strip_simple_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Parses standard `.srt` and `.vtt` subtitle text into timed cues.
#[allow(dead_code)]
pub fn parse_srt_vtt(content: &str) -> Vec<SubtitleCue> {
    let normalized = content.replace("\r\n", "\n").replace('\r', "\n");
    let mut cues = Vec::new();
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let Some(ts_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let ts_line = lines[ts_idx];
        let Some((left, right_raw)) = ts_line.split_once("-->") else {
            continue;
        };
        let right = right_raw.split_whitespace().next().unwrap_or(right_raw);
        let (Some(start_secs), Some(end_secs)) = (
            parse_subtitle_timestamp(left),
            parse_subtitle_timestamp(right),
        ) else {
            continue;
        };
        let text = lines[ts_idx + 1..]
            .iter()
            .map(|l| strip_simple_tags(l))
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !text.is_empty() && end_secs > start_secs {
            cues.push(SubtitleCue {
                start_secs,
                end_secs,
                text,
            });
        }
    }
    cues
}

pub fn active_subtitle_cue(
    cues: &[SubtitleCue],
    position_secs: f64,
    delay_ms: i32,
) -> Option<&str> {
    let adjusted = position_secs - (f64::from(delay_ms) / 1000.0);
    cues.iter()
        .find(|c| adjusted >= c.start_secs && adjusted <= c.end_secs)
        .map(|c| c.text.as_str())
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
    pub loaded_subtitle_name: Signal<Option<String>>,
    pub subtitle_cues: Signal<Vec<SubtitleCue>>,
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
    pub saved_streams: Signal<Vec<SavedStream>>,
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
    pub input_focused: Signal<bool>,
    pub last_nonzero_vol: Signal<f64>,
    pub audio_delay_ms: Signal<i32>,
    pub sleep_timer_remaining_secs: Signal<Option<u32>>,
    pub update_state: Signal<crate::updater::UpdateCheckState>,
    pub stream_loading_status: Signal<Option<String>>,
    pub stream_quality: Signal<String>,
}

impl PlayerState {
    pub fn new() -> Self {
        #[allow(unused_mut)]
        let mut state = Self {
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
            bookmarks: Signal::new(Vec::new()),
            eq_open: Signal::new(false),
            subtitles_open: Signal::new(false),
            subtitle_track: Signal::new("off".to_string()),
            loaded_subtitle_name: Signal::new(None),
            subtitle_cues: Signal::new(Vec::new()),
            subtitle_delay_ms: Signal::new(0),
            subtitle_font_px: Signal::new(18),
            audio_track: Signal::new("default".to_string()),
            sleep_timer: Signal::new("Off".to_string()),
            mini_player: Signal::new(false),
            stage_mode: Signal::new(StageMode::Embedded),
            aspect_mode: Signal::new(AspectMode::Ratio16x9),
            loop_a: Signal::new(None),
            loop_b: Signal::new(None),
            is_playing: Signal::new(false),
            position_secs: Signal::new(0.0),
            volume_pct: Signal::new(100.0),
            playback_speed: Signal::new(1.0),
            eq_enabled: Signal::new(true),
            eq_preset: Signal::new(EqPreset::Flat),
            eq_preamp_db: Signal::new(0.0),
            video_effects: Signal::new(VideoEffectsState::default()),
            spatializer: Signal::new(SpatializerState::default()),
            eq_bands: Signal::new(default_eq_bands()),
            active_index: Signal::new(0),
            library: Signal::new(Vec::new()),
            settings: Signal::new(SettingsState::default()),
            show_presets: Signal::new(Vec::new()),
            customize_open: Signal::new(false),
            onboarding_open: Signal::new(false),
            playlists: Signal::new(Vec::new()),
            saved_streams: Signal::new(Vec::new()),
            pinned_folders: Signal::new(Vec::new()),
            active_folder: Signal::new(String::new()),
            stage_visible: Signal::new(false),
            profiles: Signal::new(default_player_profiles()),
            active_profile_idx: Signal::new(0),
            cone_menu_open: Signal::new(false),
            context_menu_open: Signal::new(false),
            hide_ui: Signal::new(false),
            osd_message: Signal::new(None),
            resume_pill_dismissed: Signal::new(false),
            mobile_more_open: Signal::new(false),
            downloads: Signal::new(Vec::new()),
            dl_speed_limit_mbps: Signal::new(None),
            drag_active: Signal::new(false),
            context_menu_pos: Signal::new((160.0, 120.0)),
            input_focused: Signal::new(false),
            last_nonzero_vol: Signal::new(100.0),
            audio_delay_ms: Signal::new(0),
            sleep_timer_remaining_secs: Signal::new(None),
            update_state: Signal::new(crate::updater::UpdateCheckState::Idle),
            stream_loading_status: Signal::new(None),
            stream_quality: Signal::new("Auto".to_string()),
        };
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        {
            if let Some(saved) = crate::storage::load_native_state() {
                state.apply_persisted_state(saved);
            }
        }
        state
    }

    #[allow(dead_code)]
    pub fn snapshot_persisted_state(&self) -> crate::storage::PersistedAppState {
        crate::storage::PersistedAppState {
            version: crate::storage::PERSISTED_SCHEMA_VERSION,
            library: self.library.read().clone(),
            playlists: self.playlists.read().clone(),
            saved_streams: self.saved_streams.read().clone(),
            bookmarks: self.bookmarks.read().clone(),
            volume_pct: (self.volume_pct)(),
            playback_speed: (self.playback_speed)(),
            theme_mode: (self.theme_mode)().as_attr().to_string(),
            accent_preset: (self.accent_preset)().as_attr().to_string(),
        }
    }

    #[allow(dead_code)]
    pub fn apply_persisted_state(&mut self, saved: crate::storage::PersistedAppState) {
        if !saved.library.is_empty() {
            self.library.set(saved.library);
        }
        if !saved.playlists.is_empty() {
            self.playlists.set(saved.playlists);
        }
        if !saved.saved_streams.is_empty() {
            self.saved_streams.set(saved.saved_streams);
        }
        if !saved.bookmarks.is_empty() {
            self.bookmarks.set(saved.bookmarks);
        }
        if saved.volume_pct.is_finite() {
            let v = saved.volume_pct.clamp(0.0, 200.0);
            self.volume_pct.set(v);
            if v > 0.1 {
                self.last_nonzero_vol.set(v);
            }
        }
        if saved.playback_speed.is_finite() {
            self.playback_speed
                .set(saved.playback_speed.clamp(0.25, 4.0));
        }
        if let Some(mode) = ThemeMode::ALL
            .into_iter()
            .find(|m| m.as_attr() == saved.theme_mode.as_str())
        {
            self.theme_mode.set(mode);
        }
        if let Some(accent) = AccentPreset::ALL
            .into_iter()
            .find(|a| a.as_attr() == saved.accent_preset.as_str())
        {
            self.accent_preset.set(accent);
        }
    }

    pub fn navigate_to(&mut self, section: NavSection) {
        self.osd_message.set(None);
        if (self.stage_visible)() {
            self.stage_visible.set(false);
            self.stage_mode.set(StageMode::Embedded);
            crate::web_media::set_browser_fullscreen(false);
        }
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
            let now = if self.settings.read().save_recent_history {
                current_epoch_secs()
            } else {
                0
            };
            // Insert in reverse so the first selected file lands at index 0.
            let mut lib = self.library.write();
            for (mut item, _) in media_items.into_iter().rev() {
                if now > 0 {
                    item.last_played_at = now;
                }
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
        if items.is_empty() {
            return MediaItem::empty_placeholder();
        }
        let idx = (*self.active_index.read()).min(items.len().saturating_sub(1));
        items[idx].clone()
    }
}

impl PlaybackEngine for PlayerState {
    fn toggle_play(&mut self) {
        self.is_playing.toggle();
    }

    fn seek(&mut self, seconds: f64) {
        let cur = self.current_item();
        let max_secs = f64::from(cur.duration_secs);
        let target = if max_secs > 0.0 {
            seconds.clamp(0.0, max_secs)
        } else {
            seconds.max(0.0)
        };
        self.position_secs.set(target);
        if cur
            .source_uri
            .as_deref()
            .and_then(crate::web_media::web_embed_url)
            .is_some()
        {
            crate::web_media::seek_yt_embed(target);
        } else if cur
            .source_uri
            .as_deref()
            .is_some_and(crate::web_media::is_web_playable_uri)
        {
            let el_id = if cur.kind == MediaKind::Audio {
                crate::web_media::WEB_AUDIO_ELEMENT_ID
            } else {
                crate::web_media::WEB_VIDEO_ELEMENT_ID
            };
            crate::web_media::seek_media_element(el_id, target);
        }
    }

    fn set_volume(&mut self, volume_pct: f64) {
        let max_v = f64::from(self.settings.read().max_volume_pct.max(100));
        let clamped = volume_pct.clamp(0.0, max_v);
        if clamped > 0.1 {
            self.last_nonzero_vol.set(clamped);
        }
        self.volume_pct.set(clamped);
    }
}

#[derive(Clone, Debug, Default)]
pub struct LocalIngestResult {
    pub added_media: usize,
    pub first_media_path: Option<std::path::PathBuf>,
    pub subtitle_paths: Vec<std::path::PathBuf>,
}

/// Expands a leading `~` (e.g. `~/Videos/BlitzPlay Recordings` or `~\Videos`) into the user's home directory.
#[allow(dead_code)]
pub fn expand_tilde_path(raw: &str) -> std::path::PathBuf {
    let trimmed = raw.trim();
    if trimmed == "~" || trimmed.starts_with("~/") || trimmed.starts_with("~\\") {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from);
        if let Some(base) = home {
            let rest = trimmed
                .strip_prefix("~/")
                .or_else(|| trimmed.strip_prefix("~\\"))
                .unwrap_or("");
            if rest.is_empty() {
                return base;
            }
            return base.join(rest);
        }
    }
    std::path::PathBuf::from(trimmed)
}

/// Converts UI `AspectMode` into the `dioxus_blitzplay` engine `AspectMode`.
pub fn to_engine_aspect(aspect: AspectMode) -> dioxus_blitzplay::core::AspectMode {
    match aspect {
        AspectMode::Ratio16x9 => dioxus_blitzplay::core::AspectMode::Ratio16x9,
        AspectMode::Ratio21x9 => dioxus_blitzplay::core::AspectMode::Ratio21x9,
        AspectMode::Ratio4x3 => dioxus_blitzplay::core::AspectMode::Ratio4x3,
        AspectMode::Fill => dioxus_blitzplay::core::AspectMode::Fill,
    }
}

/// Sets interface language and updates `layout_dir` automatically for RTL locales.
pub fn set_language_with_dir(mut state: PlayerState, lang: impl Into<String>) {
    let lang = lang.into();
    let is_rtl = lang.starts_with("Urdu")
        || lang.starts_with("Arabic")
        || lang.starts_with("Farsi")
        || lang.starts_with("Persian")
        || lang.starts_with("Hebrew");
    state.settings.write().language = lang;
    state.layout_dir.set(if is_rtl {
        LayoutDir::Rtl
    } else {
        LayoutDir::Ltr
    });
}

/// Configures the sleep timer label and initializes the countdown seconds when timed.
pub fn set_sleep_timer(mut state: PlayerState, choice: &str) {
    state.sleep_timer.set(choice.to_string());
    let secs = match choice {
        "15 min" => Some(15 * 60),
        "30 min" => Some(30 * 60),
        "60 min" => Some(60 * 60),
        _ => None,
    };
    state.sleep_timer_remaining_secs.set(secs);
}

/// Clamps and normalizes an A-B loop pair so `b > a` within `[0.0, duration_secs]`.
pub fn normalize_ab_loop(
    a: Option<f64>,
    b: Option<f64>,
    duration_secs: f64,
) -> (Option<f64>, Option<f64>) {
    let dur = duration_secs.max(1.0);
    match (a, b) {
        (None, _) => (None, None),
        (Some(av), None) => (Some(av.clamp(0.0, dur)), None),
        (Some(av), Some(bv)) => {
            let ca = av.clamp(0.0, dur);
            let cb = bv.clamp(0.0, dur);
            if (cb - ca).abs() < 0.25 {
                let bumped = (ca + 5.0).min(dur);
                if bumped > ca + 0.1 {
                    (Some(ca), Some(bumped))
                } else {
                    (Some(ca), None)
                }
            } else if cb < ca {
                (Some(cb), Some(ca))
            } else {
                (Some(ca), Some(cb))
            }
        }
    }
}

/// Keeps `control_bar_profile` (Minimal/Standard/Pro) in sync with `active_profile_idx`.
pub fn sync_control_bar_profile(mut state: PlayerState, profile: ControlBarProfile) {
    state.control_bar_profile.set(profile);
    let len = state.profiles.read().len();
    if len == 0 {
        return;
    }
    let idx = match profile {
        ControlBarProfile::Standard => 0,
        ControlBarProfile::Minimal => 1.min(len - 1),
        ControlBarProfile::Pro => 4.min(len - 1),
    };
    state.active_profile_idx.set(idx);
}

/// Keeps `active_profile_idx` in sync with `control_bar_profile` (two-way sync).
pub fn set_active_profile_idx_synced(mut state: PlayerState, idx: usize) {
    let len = state.profiles.read().len();
    let safe_idx = idx.min(len.saturating_sub(1));
    state.active_profile_idx.set(safe_idx);
    let bar_prof = match safe_idx {
        1 => ControlBarProfile::Minimal,
        4 => ControlBarProfile::Pro,
        _ => ControlBarProfile::Standard,
    };
    state.control_bar_profile.set(bar_prof);
}

/// Toggles mute using shared `last_nonzero_vol` and synchronizes with `PlayerContext`.
pub fn toggle_mute_with_engine(
    state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) -> f64 {
    if (state.volume_pct)() > 0.1 {
        set_volume_with_engine(state, engine, 0.0);
        0.0
    } else {
        let max_v = f64::from(state.settings.read().max_volume_pct.max(100));
        let restore = (state.last_nonzero_vol)().clamp(10.0, max_v);
        set_volume_with_engine(state, engine, restore);
        restore
    }
}

/// Stops playback, clears any active A-B loop, and resets position to 0 in both UI and engine.
pub fn stop_playback_with_engine(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) {
    state.is_playing.set(false);
    state.position_secs.set(0.0);
    state.loop_a.set(None);
    state.loop_b.set(None);
    if let Some(eng) = engine {
        eng.set_ab_loop(dioxus_blitzplay::core::AbLoop {
            a_secs: None,
            b_secs: None,
        });
        eng.stop();
    }
}

/// Computes the next track index honoring `shuffle` (avoids repeating the same track when `total > 1`).
pub fn compute_next_index(cur: usize, total: usize, shuffle: bool, forward: bool) -> usize {
    if total <= 1 {
        return 0;
    }
    if shuffle {
        let step = (total / 2).max(1) + usize::from(forward);
        let candidate = (cur + step) % total;
        if candidate == cur {
            (cur + 1) % total
        } else {
            candidate
        }
    } else if forward {
        (cur + 1) % total
    } else if cur == 0 {
        total - 1
    } else {
        cur - 1
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run_blocking_task<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> impl std::future::Future<Output = T> {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Waker};

    struct BlockingFuture<T> {
        shared: Arc<Mutex<(Option<T>, Option<Waker>)>>,
    }

    impl<T> Future for BlockingFuture<T> {
        type Output = T;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let mut guard = self.shared.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(val) = guard.0.take() {
                Poll::Ready(val)
            } else {
                guard.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }

    let shared = Arc::new(Mutex::new((None, None::<Waker>)));
    let shared_bg = Arc::clone(&shared);
    std::thread::spawn(move || {
        let out = f();
        let waker = {
            let mut guard = shared_bg.lock().unwrap_or_else(|e| e.into_inner());
            guard.0 = Some(out);
            guard.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    });
    BlockingFuture { shared }
}

/// Loads and starts playing the library item at `idx` in both UI state and `PlayerContext` (`libmpv`).
pub fn play_item_at(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    idx: usize,
    seek_secs: Option<f64>,
) {
    let (safe_idx, item) = {
        let lib = state.library.read();
        if lib.is_empty() {
            return;
        }
        let clamped = idx.min(lib.len() - 1);
        (clamped, lib[clamped].clone())
    };

    // Clear any A-B loop from the previous track
    state.loop_a.set(None);
    state.loop_b.set(None);
    state.resume_pill_dismissed.set(false);

    // Apply matching Show Preset if configured for this item's folder/studio/subtitle
    let matched_preset = state
        .show_presets
        .read()
        .iter()
        .find(|p| {
            let needle = p.folder.trim().to_ascii_lowercase();
            if needle.is_empty() {
                return false;
            }
            item.source_uri
                .as_deref()
                .is_some_and(|u| u.to_ascii_lowercase().contains(&needle))
                || item.subtitle.to_ascii_lowercase().contains(&needle)
                || item.artist_or_studio.to_ascii_lowercase().contains(&needle)
                || item.title.to_ascii_lowercase().contains(&needle)
        })
        .cloned();

    if let Some(preset) = matched_preset {
        state.subtitle_delay_ms.set(preset.subtitle_delay_ms);
        state.audio_delay_ms.set(preset.audio_delay_ms);
        state.subtitle_font_px.set(preset.subtitle_font_px);
        state.subtitle_track.set(preset.subtitle_track);
        state.audio_track.set(preset.audio_track);
        state.playback_speed.set(preset.playback_speed);
    }

    let (resume_always, remember_pos, start_paused) = {
        let cfg = state.settings.read();
        (
            cfg.resume_behavior == "Always",
            cfg.remember_playback_pos,
            cfg.start_paused,
        )
    };

    let auto_resume = if seek_secs.is_none()
        && resume_always
        && remember_pos
        && item.resume_pct > 1.0
        && item.resume_pct < 95.0
    {
        Some((f64::from(item.duration_secs) * item.resume_pct / 100.0).max(0.0))
    } else {
        None
    };

    let start_pos = seek_secs.or(auto_resume).unwrap_or(0.0).max(0.0);
    let should_play = !(start_paused && seek_secs.is_none());

    if state.settings.read().save_recent_history {
        let now = current_epoch_secs();
        if let Some(entry) = state.library.write().get_mut(safe_idx) {
            entry.last_played_at = now;
        }
    }

    crate::web_media::reset_yt_bridge();
    state.active_index.set(safe_idx);
    state.position_secs.set(start_pos);
    state.is_playing.set(should_play);
    state.stream_loading_status.set(None);

    // Populate real frame thumbnails asynchronously for local videos without blocking playback.
    #[cfg(not(target_arch = "wasm32"))]
    if item.kind == MediaKind::Video && item.thumbnail_url.is_none() {
        if let Some(path_str) = item.source_uri.clone() {
            if !path_str.contains("://") {
                let thumb_item_id = item.id.clone();
                spawn(async move {
                    if let Some(data_uri) = run_blocking_task(move || {
                        crate::web_media::extract_local_video_thumbnail_data_uri(&path_str)
                    })
                    .await
                    {
                        if let Some(entry) = state
                            .library
                            .write()
                            .iter_mut()
                            .find(|m| m.id == thumb_item_id)
                        {
                            entry.thumbnail_url = Some(data_uri);
                        }
                    }
                });
            }
        }
    }
    if item.kind == MediaKind::Video {
        state.stage_visible.set(true);
        if (state.stage_mode)() == StageMode::Library {
            state.stage_mode.set(StageMode::Embedded);
        }
    }

    if let Some(eng) = engine {
        eng.set_ab_loop(dioxus_blitzplay::core::AbLoop {
            a_secs: None,
            b_secs: None,
        });
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(raw_uri) = item
            .source_uri
            .as_deref()
            .filter(|u| crate::web_media::needs_desktop_ytdlp_resolve(u))
            .map(str::to_string)
        {
            let vol = (state.volume_pct)();
            let speed = (state.playback_speed)();
            let sub_delay = (state.subtitle_delay_ms)();
            let aud_delay = (state.audio_delay_ms)();
            let aspect = (state.aspect_mode)();
            let item_id = item.id.clone();
            let quality_pref = (state.stream_quality)();
            eng.stop();
            state.stream_loading_status.set(Some(format!(
                "Resolving stream ({quality_pref}) with yt-dlp..."
            )));
            state.show_osd("Stream", format!("Resolving {quality_pref} stream..."));
            spawn(async move {
                let ytdlp_bin = crate::web_media::ensure_ytdlp_for_playback().await;
                let resolved = run_blocking_task(move || {
                    crate::web_media::resolve_desktop_direct_stream_with_bin(
                        &raw_uri,
                        ytdlp_bin,
                        &quality_pref,
                    )
                })
                .await;
                if state.current_item().id != item_id {
                    return;
                }
                match resolved {
                    Ok(info) => {
                        let mut display_title = info.title.clone();
                        let res_label = info.resolution.clone().unwrap_or_else(|| "HD".to_string());
                        {
                            let mut lib = state.library.write();
                            if let Some(entry) = lib.iter_mut().find(|m| m.id == item_id) {
                                if let Some(ref t) = info.title {
                                    if entry.title.is_empty()
                                        || entry.title == "watch"
                                        || entry.title == "YouTube Video"
                                        || entry.title == "YouTube Live"
                                        || entry.title == "Network Stream"
                                    {
                                        entry.title = t.clone();
                                    }
                                    display_title = Some(entry.title.clone());
                                }
                                if let Some(d) = info.duration_secs {
                                    entry.duration_secs = d;
                                }
                                if let Some(ref r) = info.resolution {
                                    entry.resolution = r.clone();
                                }
                                entry.codec = "Direct Stream".to_string();
                                if entry.thumbnail_url.is_none() {
                                    entry.thumbnail_url = entry
                                        .source_uri
                                        .as_deref()
                                        .and_then(crate::web_media::youtube_thumbnail_url);
                                }
                            }
                        }
                        state
                            .stream_loading_status
                            .set(Some(format!("Buffering stream ({res_label})...")));
                        eng.load(dioxus_blitzplay::core::MediaSource::Url(info.direct_url));
                        eng.set_volume(vol);
                        if (eng.state)().muted != (vol <= 0.1) {
                            eng.toggle_mute();
                        }
                        eng.set_speed(speed);
                        eng.set_aspect(to_engine_aspect(aspect));
                        eng.set_subtitle_delay_ms(sub_delay);
                        eng.set_audio_delay_ms(aud_delay);
                        if should_play {
                            eng.play();
                        } else {
                            eng.pause();
                        }
                        if start_pos > 0.5 {
                            eng.seek(start_pos);
                        }
                        let label = display_title.unwrap_or_else(|| "Stream".to_string());
                        state.show_osd("Direct Stream", format!("{label} ({res_label})"));
                    }
                    Err(err_msg) => {
                        state.stream_loading_status.set(None);
                        if let Some(src) = state.current_item().to_media_source() {
                            if item.is_network_stream() {
                                state
                                    .stream_loading_status
                                    .set(Some("Connecting to network stream...".to_string()));
                            }
                            eng.load(src);
                            eng.set_volume(vol);
                            if (eng.state)().muted != (vol <= 0.1) {
                                eng.toggle_mute();
                            }
                            eng.set_speed(speed);
                            eng.set_aspect(to_engine_aspect(aspect));
                            eng.set_subtitle_delay_ms(sub_delay);
                            eng.set_audio_delay_ms(aud_delay);
                            if should_play {
                                eng.play();
                            } else {
                                eng.pause();
                            }
                            if start_pos > 0.5 {
                                eng.seek(start_pos);
                            }
                        }
                        let short_err: String = err_msg
                            .lines()
                            .next()
                            .unwrap_or("yt-dlp error")
                            .chars()
                            .take(72)
                            .collect();
                        state.show_osd("Stream", format!("Fallback ({short_err})"));
                    }
                }
            });
            return;
        }
        if let Some(src) = item.to_media_source() {
            let vol = (state.volume_pct)();
            let speed = (state.playback_speed)();
            let sub_delay = (state.subtitle_delay_ms)();
            let aud_delay = (state.audio_delay_ms)();
            let aspect = (state.aspect_mode)();
            eng.load(src);
            eng.set_volume(vol);
            if (eng.state)().muted != (vol <= 0.1) {
                eng.toggle_mute();
            }
            eng.set_speed(speed);
            eng.set_aspect(to_engine_aspect(aspect));
            eng.set_subtitle_delay_ms(sub_delay);
            eng.set_audio_delay_ms(aud_delay);
            if should_play {
                eng.play();
            } else {
                eng.pause();
            }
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
            if should_play {
                eng.play();
            } else {
                eng.pause();
            }
            if start_pos > 0.5 {
                eng.seek(start_pos);
            }
        }
    }
}

/// Toggles playback on the currently active library item, automatically loading its `MediaSource`
/// into `libmpv` if the engine hasn't loaded it yet.
/// Toggles fullscreen video playback cleanly from any button, double-click, or `F` hotkey.
/// Always opens full-view player mode when entering fullscreen and syncs Browser Fullscreen API on Web.
pub fn toggle_fullscreen(mut state: PlayerState) -> bool {
    if (state.stage_mode)() == StageMode::Fullscreen {
        state.stage_mode.set(StageMode::Embedded);
        crate::web_media::set_browser_fullscreen(false);
        false
    } else {
        state.mini_player.set(false);
        state.stage_visible.set(true);
        state.stage_mode.set(StageMode::Fullscreen);
        crate::web_media::set_browser_fullscreen(true);
        true
    }
}

/// Exits full-view video player mode (and browser fullscreen if active) back to the library.
pub fn exit_player_stage(mut state: PlayerState) {
    state.mini_player.set(false);
    state.stage_visible.set(false);
    state.stage_mode.set(StageMode::Embedded);
    crate::web_media::set_browser_fullscreen(false);
}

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
                let aspect = (state.aspect_mode)();
                eng.load(src);
                eng.set_volume(vol);
                if (eng.state)().muted != (vol <= 0.1) {
                    eng.toggle_mute();
                }
                eng.set_speed(speed);
                eng.set_aspect(to_engine_aspect(aspect));
                eng.set_subtitle_delay_ms((state.subtitle_delay_ms)());
                eng.set_audio_delay_ms((state.audio_delay_ms)());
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

/// Pure seek target computation from a pointer click/drag coordinate on the seek bar.
/// Clamps safely away from EOF so scrubbing never accidentally triggers end-of-file.
pub fn compute_seek_target(click_x: f64, bar_width: f64, duration_secs: f64) -> f64 {
    if !click_x.is_finite()
        || !bar_width.is_finite()
        || bar_width <= 1.0
        || !duration_secs.is_finite()
        || duration_secs <= 0.0
    {
        return 0.0;
    }
    let ratio = (click_x / bar_width).clamp(0.0, 1.0);
    let max_safe = if duration_secs > 0.5 {
        (duration_secs - 0.25).max(0.0)
    } else {
        duration_secs
    };
    (ratio * duration_secs).clamp(0.0, max_safe)
}

/// Pure relative seek target computation (`pos + delta_secs`) with safe EOF clamping.
pub fn compute_relative_seek_target(current_pos: f64, delta_secs: f64, duration_secs: f64) -> f64 {
    let base = if current_pos.is_finite() {
        current_pos.max(0.0)
    } else {
        0.0
    };
    let delta = if delta_secs.is_finite() {
        delta_secs
    } else {
        0.0
    };
    let next = (base + delta).max(0.0);
    if duration_secs.is_finite() && duration_secs > 0.5 {
        next.min((duration_secs - 0.25).max(0.0))
    } else {
        next
    }
}

/// Returns the best known duration (seconds) across the live playback engine and library item.
pub fn effective_duration_secs(
    state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) -> f64 {
    let eng_dur = engine
        .map(|e| (e.state)().duration_secs)
        .filter(|d| d.is_finite() && *d > 0.5)
        .unwrap_or(0.0);
    let item_dur = f64::from(state.current_item().duration_secs);
    eng_dur.max(item_dur)
}

/// Seeks relatively by `delta_secs` (e.g. `-5.0`, `+5.0`, `-10.0`, `+10.0`, `-30.0`, `+30.0`)
/// using the live engine duration and displays a PotPlayer-style timestamp OSD.
pub fn seek_relative_with_engine(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    delta_secs: f64,
) {
    let cur_pos = (state.position_secs)();
    let dur = effective_duration_secs(state, engine);
    let target = compute_relative_seek_target(cur_pos, delta_secs, dur);
    state.seek(target);
    if let Some(eng) = engine {
        eng.seek(target);
    }
    let sign = if delta_secs >= 0.0 { "+" } else { "" };
    let step_label = if delta_secs.fract().abs() < 0.01 {
        format!("{sign}{}s", delta_secs.round() as i64)
    } else {
        format!("{sign}{delta_secs:.2}s")
    };
    let pos_str = format_time(target.round() as u32);
    let msg = if dur > 0.5 {
        format!("{pos_str} / {}", format_time(dur.round() as u32))
    } else {
        pos_str
    };
    state.show_osd(&step_label, msg);
}

/// Switches YouTube / network stream quality (PotPlayer-style) while preserving the current timestamp.
pub fn switch_stream_quality(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    quality: &str,
) {
    let q = quality.trim().to_string();
    if q.is_empty() {
        return;
    }
    state.stream_quality.set(q.clone());
    let cur = state.current_item();
    let is_network = cur.is_network_stream();
    if !is_network {
        state.show_osd("Quality", format!("Default stream quality set to {q}"));
        return;
    }
    let idx = (state.active_index)();
    let cur_pos = (state.position_secs)();
    #[cfg(not(target_arch = "wasm32"))]
    {
        state.show_osd(
            "Quality",
            format!("Switching to {q} at {}...", format_time(cur_pos as u32)),
        );
        play_item_at(state, engine, idx, Some(cur_pos));
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (idx, cur_pos, engine);
        state.show_osd("Quality", format!("Stream quality: {q}"));
    }
}

/// Advances to the next item in the library (honoring shuffle) and loads/plays it in `PlayerContext`.
pub fn play_next_item(state: PlayerState, engine: Option<dioxus_blitzplay::PlayerContext>) {
    let total = state.library.read().len();
    if total == 0 {
        return;
    }
    let next = compute_next_index((state.active_index)(), total, (state.queue_shuffle)(), true);
    play_item_at(state, engine, next, None);
}

/// Moves to the previous item in the library (honoring shuffle) and loads/plays it in `PlayerContext`.
pub fn play_prev_item(state: PlayerState, engine: Option<dioxus_blitzplay::PlayerContext>) {
    let total = state.library.read().len();
    if total == 0 {
        return;
    }
    let prev = compute_next_index(
        (state.active_index)(),
        total,
        (state.queue_shuffle)(),
        false,
    );
    play_item_at(state, engine, prev, None);
}

/// Updates volume in both UI state and `PlayerContext` (clamping to `settings.max_volume_pct` and syncing mute state).
pub fn set_volume_with_engine(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    volume_pct: f64,
) {
    let max_v = f64::from(state.settings.read().max_volume_pct.max(100));
    let clamped = volume_pct.clamp(0.0, max_v);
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
    if res.added_media > 0 {
        state.loop_a.set(None);
        state.loop_b.set(None);
        state.resume_pill_dismissed.set(false);
    }
    if let Some(eng) = engine {
        if let Some(first_media) = res.first_media_path {
            let vol = (state.volume_pct)();
            let speed = (state.playback_speed)();
            let aspect = (state.aspect_mode)();
            let start_paused = state.settings.read().start_paused;
            eng.set_ab_loop(dioxus_blitzplay::core::AbLoop {
                a_secs: None,
                b_secs: None,
            });
            eng.load(dioxus_blitzplay::core::MediaSource::LocalFile(first_media));
            eng.set_volume(vol);
            if (eng.state)().muted != (vol <= 0.1) {
                eng.toggle_mute();
            }
            eng.set_speed(speed);
            eng.set_aspect(to_engine_aspect(aspect));
            eng.set_subtitle_delay_ms((state.subtitle_delay_ms)());
            eng.set_audio_delay_ms((state.audio_delay_ms)());
            if start_paused {
                eng.pause();
                state.is_playing.set(false);
            } else {
                eng.play();
            }
        }
        for sub_path in res.subtitle_paths {
            eng.add_subtitle_file(&sub_path);
        }
    }
    res.added_media
}

/// Removes a single media item from the library and resets playback if it was active.
pub fn remove_library_item(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
    item_id: &str,
) {
    let current_id = state.current_item().id;
    let removed_was_active = current_id == item_id;
    {
        let mut lib = state.library.write();
        lib.retain(|m| m.id != item_id);
        let new_len = lib.len();
        if new_len == 0 {
            state.active_index.set(0);
        } else if (state.active_index)() >= new_len {
            state.active_index.set(new_len - 1);
        }
    }
    if removed_was_active {
        state.is_playing.set(false);
        state.position_secs.set(0.0);
        state.stream_loading_status.set(None);
        state.stage_visible.set(false);
        if let Some(eng) = engine {
            eng.pause();
        }
    }
    state.show_osd("Library", "Removed item");
}

/// Clears all recently watched / library items cleanly and stops active playback.
pub fn clear_recent_library(
    mut state: PlayerState,
    engine: Option<dioxus_blitzplay::PlayerContext>,
) {
    state.library.write().clear();
    state.active_index.set(0);
    state.is_playing.set(false);
    state.position_secs.set(0.0);
    state.stream_loading_status.set(None);
    state.stage_visible.set(false);
    if let Some(eng) = engine {
        eng.pause();
    }
    state.show_osd("Library", "Cleared recently watched items");
}

/// Checks GitHub Releases for a newer BlitzPlay player build and updates `state.update_state`.
pub fn trigger_update_check(mut state: PlayerState, notify_when_up_to_date: bool) {
    if matches!(
        (state.update_state)(),
        crate::updater::UpdateCheckState::Checking
            | crate::updater::UpdateCheckState::Downloading(_)
    ) {
        return;
    }
    state
        .update_state
        .set(crate::updater::UpdateCheckState::Checking);
    spawn(async move {
        #[cfg(not(target_arch = "wasm32"))]
        let res = run_blocking_task(crate::updater::check_for_update_blocking).await;
        #[cfg(target_arch = "wasm32")]
        let res = crate::updater::check_for_update_web().await;

        match res {
            Ok(Some(info)) => {
                let label = info.version_label.clone();
                state
                    .update_state
                    .set(crate::updater::UpdateCheckState::Available(info));
                state.show_osd("Update Player", format!("New version ready: {label}"));
            }
            Ok(None) => {
                state
                    .update_state
                    .set(crate::updater::UpdateCheckState::UpToDate);
                if notify_when_up_to_date {
                    state.show_osd(
                        "Update Player",
                        format!(
                            "BlitzPlay v{} is up to date",
                            crate::updater::CURRENT_VERSION
                        ),
                    );
                }
            }
            Err(err) => {
                let short: String = err.chars().take(64).collect();
                state
                    .update_state
                    .set(crate::updater::UpdateCheckState::Error(short.clone()));
                if notify_when_up_to_date {
                    state.show_osd("Update Check", short);
                }
            }
        }
    });
}

/// Downloads and launches the latest BlitzPlay installer for the current OS.
pub fn trigger_update_download(mut state: PlayerState, info: crate::updater::UpdateInfo) {
    let label = if info.asset_name.is_empty() {
        info.version_label.clone()
    } else {
        info.asset_name.clone()
    };
    let expected_total = info.asset_size_bytes;
    state
        .update_state
        .set(crate::updater::UpdateCheckState::Downloading(
            crate::updater::UpdateDownloadProgress {
                label: label.clone(),
                downloaded_bytes: 0,
                total_bytes: expected_total,
                percent: 0,
            },
        ));
    state.show_osd("Update Player", format!("Downloading {label}..."));

    #[cfg(not(target_arch = "wasm32"))]
    {
        spawn(async move {
            use std::sync::{
                atomic::{AtomicBool, Ordering},
                Arc, Mutex,
            };
            let shared_prog: Arc<Mutex<(u64, u64, u8)>> =
                Arc::new(Mutex::new((0, expected_total, 0)));
            let done_flag = Arc::new(AtomicBool::new(false));
            let prog_writer = Arc::clone(&shared_prog);
            let done_writer = Arc::clone(&done_flag);
            let label_for_poll = label.clone();

            let mut poll_state = state;
            let prog_reader = Arc::clone(&shared_prog);
            let done_reader = Arc::clone(&done_flag);
            spawn(async move {
                while !done_reader.load(Ordering::Relaxed) {
                    if let Ok(guard) = prog_reader.lock() {
                        let (dl, tot, pct) = *guard;
                        poll_state
                            .update_state
                            .set(crate::updater::UpdateCheckState::Downloading(
                                crate::updater::UpdateDownloadProgress {
                                    label: label_for_poll.clone(),
                                    downloaded_bytes: dl,
                                    total_bytes: tot,
                                    percent: pct,
                                },
                            ));
                    }
                    run_blocking_task(|| std::thread::sleep(std::time::Duration::from_millis(150)))
                        .await;
                }
            });

            let res = run_blocking_task(move || {
                let out = crate::updater::download_and_launch_update_with_progress(
                    &info,
                    move |dl, tot, pct| {
                        if let Ok(mut guard) = prog_writer.lock() {
                            *guard = (dl, if tot > 0 { tot } else { guard.1 }, pct);
                        }
                    },
                );
                done_writer.store(true, Ordering::Relaxed);
                out
            })
            .await;
            done_flag.store(true, Ordering::Relaxed);
            match res {
                Ok(dest) => {
                    state
                        .update_state
                        .set(crate::updater::UpdateCheckState::ReadyToInstall(dest));
                    state.show_osd("Update Player", "Installer downloaded & launched");
                }
                Err(err) => {
                    let short: String = err.chars().take(64).collect();
                    state
                        .update_state
                        .set(crate::updater::UpdateCheckState::Error(short.clone()));
                    state.show_osd("Update Failed", short);
                }
            }
        });
    }

    #[cfg(target_arch = "wasm32")]
    {
        let filename = if info.asset_name.is_empty() {
            "BlitzPlay-Release".to_string()
        } else {
            info.asset_name.clone()
        };
        let _ = crate::web_media::trigger_browser_download(&info.download_url, &filename);
        state
            .update_state
            .set(crate::updater::UpdateCheckState::ReadyToInstall(
                info.download_url,
            ));
        state.show_osd("Update Player", format!("Opened download for {label}"));
    }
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
            freq: "31 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "62 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "125 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "250 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "500 Hz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "1 kHz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "2 kHz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "4 kHz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "8 kHz",
            gain_db: 0.0,
        },
        EqBand {
            freq: "16 kHz",
            gain_db: 0.0,
        },
    ]
}

impl MediaItem {
    pub fn empty_placeholder() -> Self {
        Self {
            id: String::new(),
            title: "No media loaded".to_string(),
            subtitle: "Open a local file or stream to start playing".to_string(),
            artist_or_studio: "BlitzPlay".to_string(),
            kind: MediaKind::Video,
            duration_secs: 0,
            resolution: "Ready".to_string(),
            codec: "MP4 · MKV · FLAC · MP3".to_string(),
            source_uri: None,
            resume_pct: 0.0,
            watched: false,
            last_played_at: 0,
            thumbnail_url: None,
        }
    }
}

#[cfg(test)]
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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
            last_played_at: 0,
            thumbnail_url: None,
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

    #[test]
    fn expand_tilde_path_expands_home_and_keeps_absolute_paths() {
        let abs = expand_tilde_path("/tmp/blitzplay");
        assert_eq!(abs, std::path::PathBuf::from("/tmp/blitzplay"));
        let tilde = expand_tilde_path("~/Videos/BlitzPlay Recordings");
        assert!(!tilde.to_string_lossy().starts_with("~/"));
        assert!(tilde.to_string_lossy().ends_with("BlitzPlay Recordings"));
    }

    #[test]
    fn normalize_ab_loop_orders_and_clamps_points() {
        assert_eq!(
            normalize_ab_loop(Some(80.0), Some(20.0), 100.0),
            (Some(20.0), Some(80.0))
        );
        assert_eq!(
            normalize_ab_loop(Some(-5.0), Some(250.0), 100.0),
            (Some(0.0), Some(100.0))
        );
        assert_eq!(
            normalize_ab_loop(Some(50.0), Some(50.0), 100.0),
            (Some(50.0), Some(55.0))
        );
        assert_eq!(normalize_ab_loop(None, Some(20.0), 100.0), (None, None));
    }

    #[test]
    fn compute_next_index_handles_shuffle_and_wraparound() {
        assert_eq!(compute_next_index(0, 5, false, true), 1);
        assert_eq!(compute_next_index(4, 5, false, true), 0);
        assert_eq!(compute_next_index(0, 5, false, false), 4);
        let shuf = compute_next_index(1, 5, true, true);
        assert_ne!(shuf, 1);
        assert!(shuf < 5);
    }

    #[test]
    fn parses_real_srt_and_vtt_cues() {
        let srt = "1\n00:00:01,500 --> 00:00:04,000\n<i>Hello</i> world\n\n2\n00:00:05,000 --> 00:00:07,500\nSecond line";
        let cues = parse_srt_vtt(srt);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Hello world");
        assert_eq!(active_subtitle_cue(&cues, 2.0, 0), Some("Hello world"));
        assert_eq!(active_subtitle_cue(&cues, 4.5, 0), None);
        assert_eq!(active_subtitle_cue(&cues, 5.5, 0), Some("Second line"));
    }

    #[test]
    fn default_eq_bands_match_iso_10_band_flat_spec() {
        let bands = default_eq_bands();
        assert_eq!(bands.len(), 10);
        assert_eq!(bands[0].freq, "31 Hz");
        assert_eq!(bands[9].freq, "16 kHz");
        assert!(bands.iter().all(|b| b.gain_db == 0.0));
    }
}

#[cfg(test)]
mod smart_playlist_tests {
    use super::*;

    #[test]
    fn compute_smart_playlists_groups_continue_recent_network_local_and_audio() {
        let mut items = sample_library();
        items[0].last_played_at = 200; // sintel, resume 64%
        items[1].last_played_at = 300; // big-buck-bunny, resume 28%
        items.push(MediaItem {
            id: "stream-item-1".to_string(),
            title: "Peru 8K HDR".to_string(),
            subtitle: "YouTube".to_string(),
            artist_or_studio: "YouTube".to_string(),
            codec: "Direct Stream".to_string(),
            duration_secs: 320,
            resume_pct: 12.0,
            watched: false,
            kind: MediaKind::Video,
            resolution: "8K".to_string(),
            source_uri: Some("https://www.youtube.com/watch?v=abc12345".to_string()),
            last_played_at: 500,
            thumbnail_url: None,
        });

        let smart = compute_smart_playlists(&items);
        let recent = smart.iter().find(|p| p.id == "smart-recent").unwrap();
        assert_eq!(recent.item_ids[0], "stream-item-1");
        assert_eq!(recent.item_ids[1], "big-buck-bunny");
        assert_eq!(recent.item_ids[2], "sintel");

        let net = smart.iter().find(|p| p.id == "smart-network").unwrap();
        assert_eq!(net.item_ids, vec!["stream-item-1".to_string()]);

        let audio = smart.iter().find(|p| p.id == "smart-audio").unwrap();
        assert_eq!(audio.item_ids.len(), 5);
    }

    #[test]
    fn default_profile_includes_back10_and_fwd10_seek_buttons() {
        let profiles = default_player_profiles();
        let def = &profiles[0];
        assert_eq!(def.name, "Default");
        assert!(def.left.contains(&PlayerControlId::Back10));
        assert!(def.left.contains(&PlayerControlId::Fwd10));
    }

    #[test]
    fn seek_target_math_never_jumps_to_end_on_wide_bar_or_relative_step() {
        // Clicking at 50% of a 1000px maximized seek bar on a 2000s video lands at 1000s, not EOF.
        let t = compute_seek_target(500.0, 1000.0, 2000.0);
        assert!((t - 1000.0).abs() < 0.01);
        // Clicking at the far right edge clamps 0.25s before EOF so it never triggers premature EndFile.
        let edge = compute_seek_target(1000.0, 1000.0, 2000.0);
        assert!((edge - 1999.75).abs() < 0.01);
        // Relative +5s / +10s / -10s steps work accurately and clamp cleanly.
        assert!((compute_relative_seek_target(100.0, 5.0, 2000.0) - 105.0).abs() < 0.01);
        assert!((compute_relative_seek_target(100.0, -10.0, 2000.0) - 90.0).abs() < 0.01);
        assert_eq!(compute_relative_seek_target(4.0, -10.0, 2000.0), 0.0);
        // Unknown duration (0.0) still allows forward stepping instead of clamping to 1.0s.
        assert!((compute_relative_seek_target(25.0, 10.0, 0.0) - 35.0).abs() < 0.01);
    }
}
