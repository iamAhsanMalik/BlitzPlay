#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EqPreset {
    #[default]
    Flat,
    Rock,
    Jazz,
    Cinema,
    BassBoost,
    Vocal,
    Custom,
}

impl EqPreset {
    pub const ALL: [Self; 7] = [
        Self::Flat,
        Self::Rock,
        Self::Jazz,
        Self::Cinema,
        Self::BassBoost,
        Self::Vocal,
        Self::Custom,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Rock => "Rock",
            Self::Jazz => "Jazz",
            Self::Cinema => "Cinema",
            Self::BassBoost => "Bass Boost",
            Self::Vocal => "Vocal",
            Self::Custom => "Custom",
        }
    }

    pub const fn default_gains(self) -> Option<[f64; 10]> {
        match self {
            Self::Flat => Some([0.0; 10]),
            Self::Rock => Some([8.0, 4.8, -5.6, -8.0, -3.2, 4.0, 8.8, 11.2, 11.2, 11.2]),
            Self::Jazz => Some([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.2, -7.2, -7.2, -9.6]),
            Self::Cinema => Some([4.0, 3.0, 1.0, 0.0, -1.5, 0.5, 2.5, 3.5, 4.0, 3.0]),
            Self::BassBoost => Some([9.5, 8.0, 5.5, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            Self::Vocal => Some([-3.0, -2.0, 1.0, 4.5, 6.0, 5.0, 2.0, 0.0, -1.0, -2.0]),
            Self::Custom => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoRotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl VideoRotation {
    pub const ALL: [Self; 4] = [Self::Deg0, Self::Deg90, Self::Deg180, Self::Deg270];

    pub const fn degrees(self) -> i32 {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 90,
            Self::Deg180 => 180,
            Self::Deg270 => 270,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoEffectsState {
    pub enabled: bool,
    pub brightness: f64,
    pub contrast: f64,
    pub hue_deg: f64,
    pub saturation: f64,
    pub gamma: f64,
    pub sharpen: f64,
    pub rotation: VideoRotation,
    pub flip_h: bool,
    pub flip_v: bool,
}

impl Default for VideoEffectsState {
    fn default() -> Self {
        Self {
            enabled: false,
            brightness: 1.0,
            contrast: 1.0,
            hue_deg: 0.0,
            saturation: 1.0,
            gamma: 1.0,
            sharpen: 0.0,
            rotation: VideoRotation::Deg0,
            flip_h: false,
            flip_v: false,
        }
    }
}

impl VideoEffectsState {
    pub fn css_filter(&self) -> String {
        if !self.enabled {
            return "none".to_string();
        }
        let identity = (self.brightness - 1.0).abs() < 0.005
            && (self.contrast - 1.0).abs() < 0.005
            && self.hue_deg.abs() < 0.5
            && (self.saturation - 1.0).abs() < 0.005
            && (self.gamma - 1.0).abs() < 0.005;
        if identity {
            return "none".to_string();
        }
        // Approximate gamma curve in CSS filter by combining brightness & gentle contrast lift
        let eff_brightness = (self.brightness * self.gamma.powf(0.55)).clamp(0.1, 3.0);
        let eff_contrast = (self.contrast * (1.0 + (1.0 - self.gamma) * 0.18)).clamp(0.1, 3.0);
        format!(
            "brightness({:.2}) contrast({:.2}) hue-rotate({:.0}deg) saturate({:.2})",
            eff_brightness, eff_contrast, self.hue_deg, self.saturation
        )
    }

    pub fn css_transform(&self) -> String {
        if !self.enabled {
            return "none".to_string();
        }
        let sx = if self.flip_h { -1 } else { 1 };
        let sy = if self.flip_v { -1 } else { 1 };
        let deg = self.rotation.degrees();
        if deg == 0 && sx == 1 && sy == 1 {
            return "none".to_string();
        }
        format!("rotate({deg}deg) scaleX({sx}) scaleY({sy})")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatializerState {
    pub enabled: bool,
    pub size: f64,
    pub width: f64,
    pub wet: f64,
    pub dry: f64,
    pub damp: f64,
}

impl Default for SpatializerState {
    fn default() -> Self {
        Self {
            enabled: false,
            size: 0.4,
            width: 10.0,
            wet: 0.4,
            dry: 0.5,
            damp: 0.5,
        }
    }
}
