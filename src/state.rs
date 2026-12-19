use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavSection {
    Home,
    Videos,
    Music,
    Playlists,
    Folders,
    Network,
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
            Self::Settings => "Settings",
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
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub duration_secs: u32,
    pub kind: MediaKind,
    pub resolution: &'static str,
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

#[derive(Clone, Copy)]
pub struct PlayerState {
    pub dark_mode: Signal<bool>,
    pub sidebar_collapsed: Signal<bool>,
    pub active_section: Signal<NavSection>,
    pub queue_open: Signal<bool>,
    pub eq_open: Signal<bool>,
    pub mini_player: Signal<bool>,
    pub is_playing: Signal<bool>,
    pub position_secs: Signal<f64>,
    pub volume_pct: Signal<f64>,
    pub playback_speed: Signal<f64>,
    pub eq_enabled: Signal<bool>,
    pub eq_bands: Signal<Vec<EqBand>>,
    pub active_index: Signal<usize>,
    pub library: Signal<Vec<MediaItem>>,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            dark_mode: Signal::new(true),
            sidebar_collapsed: Signal::new(false),
            active_section: Signal::new(NavSection::Home),
            queue_open: Signal::new(false),
            eq_open: Signal::new(false),
            mini_player: Signal::new(false),
            is_playing: Signal::new(false),
            position_secs: Signal::new(142.0),
            volume_pct: Signal::new(100.0),
            playback_speed: Signal::new(1.0),
            eq_enabled: Signal::new(true),
            eq_bands: Signal::new(default_eq_bands()),
            active_index: Signal::new(0),
            library: Signal::new(sample_library()),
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
            id: "sintel",
            title: "Sintel (Open Movie)",
            subtitle: "Blender Foundation · 4K HDR",
            duration_secs: 888,
            kind: MediaKind::Video,
            resolution: "4K HDR",
        },
        MediaItem {
            id: "big-buck-bunny",
            title: "Big Buck Bunny",
            subtitle: "Blender Foundation · 60fps",
            duration_secs: 596,
            kind: MediaKind::Video,
            resolution: "1080p60",
        },
        MediaItem {
            id: "tears-of-steel",
            title: "Tears of Steel",
            subtitle: "Sci-Fi Short · Surround 5.1",
            duration_secs: 734,
            kind: MediaKind::Video,
            resolution: "4K",
        },
        MediaItem {
            id: "midnight-synth",
            title: "Midnight Analog",
            subtitle: "Synthwave Sessions · FLAC",
            duration_secs: 248,
            kind: MediaKind::Audio,
            resolution: "24-bit FLAC",
        },
    ]
}
