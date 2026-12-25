#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::System,
            Self::System => Self::Dark,
        }
    }
}

/// Juxtopposed VLC Redesign (Community) 9 exact accent swatches
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccentPreset {
    #[default]
    VlcOrange,
    Crimson,
    Amber,
    Emerald,
    Cyan,
    Cobalt,
    Violet,
    Pink,
    Silver,
}

impl AccentPreset {
    pub const ALL: [Self; 9] = [
        Self::VlcOrange,
        Self::Crimson,
        Self::Amber,
        Self::Emerald,
        Self::Cyan,
        Self::Cobalt,
        Self::Violet,
        Self::Pink,
        Self::Silver,
    ];

    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::VlcOrange => "vlc-orange",
            Self::Crimson => "crimson",
            Self::Amber => "amber",
            Self::Emerald => "emerald",
            Self::Cyan => "cyan",
            Self::Cobalt => "cobalt",
            Self::Violet => "violet",
            Self::Pink => "pink",
            Self::Silver => "silver",
        }
    }

    pub const fn hex(self) -> &'static str {
        match self {
            Self::VlcOrange => "#d37918",
            Self::Crimson => "#e15032",
            Self::Amber => "#c49e23",
            Self::Emerald => "#19a234",
            Self::Cyan => "#18aad3",
            Self::Cobalt => "#185dd3",
            Self::Violet => "#8e42ff",
            Self::Pink => "#f052b3",
            Self::Silver => "#afafaf",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::VlcOrange => "Blitz Amber",
            Self::Crimson => "Crimson",
            Self::Amber => "Amber",
            Self::Emerald => "Emerald",
            Self::Cyan => "Cyan",
            Self::Cobalt => "Cobalt",
            Self::Violet => "Violet",
            Self::Pink => "Pink",
            Self::Silver => "Silver",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutDir {
    #[default]
    Ltr,
    Rtl,
}

impl LayoutDir {
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Ltr => Self::Rtl,
            Self::Rtl => Self::Ltr,
        }
    }
}
