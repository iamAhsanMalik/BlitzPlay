use crate::effects::{EqPreset, SpatializerState, VideoEffectsState, VideoRotation};
use crate::state::use_player_state;
use dioxus::prelude::*;
use dioxus_blitzplay::core::{EqConfig, SpatializerConfig, VideoEffectsConfig};
use dioxus_blitzplay::PlayerContext;
use dioxus_components::slider::Slider;
use dioxus_components::switch::Switch;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{RotateCcw, X};

fn sync_eq_to_engine(
    engine: Option<PlayerContext>,
    enabled: bool,
    preamp_db: f64,
    bands: &[crate::state::EqBand],
    volume_pct: f64,
) {
    let mut arr = [0.0_f64; 10];
    for (slot, b) in arr.iter_mut().zip(bands.iter()) {
        *slot = b.gain_db;
    }
    if let Some(eng) = engine {
        eng.set_eq(EqConfig {
            enabled,
            preamp_db,
            bands_db: arr,
        });
    }
    crate::web_media::apply_web_audio_eq(
        crate::web_media::WEB_VIDEO_ELEMENT_ID,
        enabled,
        preamp_db,
        &arr,
        volume_pct,
    );
    crate::web_media::apply_web_audio_eq(
        crate::web_media::WEB_AUDIO_ELEMENT_ID,
        enabled,
        preamp_db,
        &arr,
        volume_pct,
    );
}

fn sync_vfx_to_engine(engine: Option<PlayerContext>, vfx: VideoEffectsState) {
    if let Some(eng) = engine {
        if !vfx.enabled {
            eng.set_video_effects(VideoEffectsConfig::default());
        } else {
            eng.set_video_effects(VideoEffectsConfig {
                brightness: (((vfx.brightness - 1.0) * 100.0).round() as i32).clamp(-100, 100),
                contrast: (((vfx.contrast - 1.0) * 100.0).round() as i32).clamp(-100, 100),
                saturation: (((vfx.saturation - 1.0) * 100.0).round() as i32).clamp(-100, 100),
                gamma: (((vfx.gamma - 1.0) * 100.0).round() as i32).clamp(-100, 100),
                rotation_deg: vfx.rotation.degrees() as u16,
            });
        }
    }
}

fn sync_spatializer_to_engine(engine: Option<PlayerContext>, spat: SpatializerState) {
    if let Some(eng) = engine {
        eng.set_spatializer(SpatializerConfig {
            enabled: spat.enabled,
            room_size: spat.size.clamp(0.0, 1.0),
            width: (spat.width / 10.0).clamp(0.0, 1.0),
            wet: spat.wet.clamp(0.0, 1.0),
        });
    }
    crate::web_media::apply_web_spatializer(
        crate::web_media::WEB_VIDEO_ELEMENT_ID,
        spat.enabled,
        spat.size,
        spat.width,
        spat.wet,
    );
    crate::web_media::apply_web_spatializer(
        crate::web_media::WEB_AUDIO_ELEMENT_ID,
        spat.enabled,
        spat.size,
        spat.width,
        spat.wet,
    );
}

fn sync_audio_delay(engine: Option<PlayerContext>, delay_ms: i32) {
    if let Some(eng) = engine {
        eng.set_audio_delay_ms(delay_ms);
    }
    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_VIDEO_ELEMENT_ID, delay_ms);
    crate::web_media::apply_web_audio_delay(crate::web_media::WEB_AUDIO_ELEMENT_ID, delay_ms);
}

#[component]
pub fn EqualizerPopover() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();
    if !(state.eq_open)() {
        return rsx! {};
    }

    let bands = state.eq_bands.read().clone();
    let eq_enabled = (state.eq_enabled)();
    let preset = (state.eq_preset)();
    let preamp = (state.eq_preamp_db)();
    let vfx = (state.video_effects)();
    let spat = (state.spatializer)();
    let audio_delay = (state.audio_delay_ms)();

    rsx! {
        section {
            class: "vlc-eq-popover vlc-effects-panel",
            "data-testid": "effects-panel",
            aria_label: "Audio Equalizer and Video Effects",
            div { class: "vlc-eq-row vlc-popover-head",
                strong { "Adjustments & Effects" }
                button {
                    class: "vlc-icon-btn",
                    r#type: "button",
                    aria_label: "Close Effects Panel",
                    onclick: move |_| state.eq_open.set(false),
                    X { size: "15px" }
                }
            }

            Tabs { default_value: "audio".to_string(),
                TabList {
                    TabTrigger { value: "audio".to_string(), index: 0usize, "Audio EQ" }
                    TabTrigger { value: "video".to_string(), index: 1usize, "Video Effects" }
                    TabTrigger { value: "spatializer".to_string(), index: 2usize, "Spatializer" }
                }

                TabContent { value: "audio".to_string(), index: 0usize,
                    div { class: "vlc-fx-body",
                        div { class: "vlc-eq-row",
                            div { style: "display: flex; align-items: center; gap: 8px;",
                                Switch {
                                    checked: eq_enabled,
                                    aria_label: "Enable Equalizer",
                                    on_checked_change: move |val| {
                                        state.eq_enabled.set(val);
                                        sync_eq_to_engine(
                                            engine,
                                            val,
                                            (state.eq_preamp_db)(),
                                            &state.eq_bands.read(),
                                            (state.volume_pct)(),
                                        );
                                    },
                                }
                                span { "10-Band EQ" }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                "data-testid": "eq-reset-btn",
                                onclick: move |_| {
                                    state.eq_preset.set(EqPreset::Flat);
                                    state.eq_preamp_db.set(0.0);
                                    for b in state.eq_bands.write().iter_mut() {
                                        b.gain_db = 0.0;
                                    }
                                    sync_eq_to_engine(
                                        engine,
                                        (state.eq_enabled)(),
                                        0.0,
                                        &state.eq_bands.read(),
                                        (state.volume_pct)(),
                                    );
                                },
                                RotateCcw { size: "12px" }
                                span { "Reset" }
                            }
                        }

                        div { class: "vlc-filter-group",
                            for p in EqPreset::ALL.into_iter().filter(|p| *p != EqPreset::Custom) {
                                button {
                                    key: "eqp-{p.label()}",
                                    r#type: "button",
                                    class: if preset == p { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                                    onclick: move |_| {
                                        state.eq_preset.set(p);
                                        if p != EqPreset::Flat && !(state.eq_enabled)() {
                                            state.eq_enabled.set(true);
                                        }
                                        if let Some(gains) = p.default_gains() {
                                            let mut list = state.eq_bands.write();
                                            for (slot, gain) in list.iter_mut().zip(gains.iter()) {
                                                slot.gain_db = *gain;
                                            }
                                        }
                                        sync_eq_to_engine(
                                            engine,
                                            (state.eq_enabled)(),
                                            (state.eq_preamp_db)(),
                                            &state.eq_bands.read(),
                                            (state.volume_pct)(),
                                        );
                                    },
                                    "{p.label()}"
                                }
                            }
                        }

                        div { class: "vlc-eq-row",
                            span { "Preamp" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Preamp dB",
                                    horizontal: true,
                                    min: -12.0,
                                    max: 12.0,
                                    step: 0.5,
                                    default_value: preamp,
                                    on_value_change: move |v: f64| {
                                        state.eq_enabled.set(true);
                                        state.eq_preamp_db.set(v);
                                        state.eq_preset.set(EqPreset::Custom);
                                        sync_eq_to_engine(
                                            engine,
                                            true,
                                            v,
                                            &state.eq_bands.read(),
                                            (state.volume_pct)(),
                                        );
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 52px; text-align: right;", "{preamp:+.1} dB" }
                        }

                        div { class: "vlc-eq-vertical-grid",
                            for (idx, band) in bands.into_iter().enumerate() {
                                {
                                    let norm = ((band.gain_db + 12.0) / 24.0 * 100.0).clamp(0.0, 100.0);
                                    let display_db = if band.gain_db.abs() < 0.5 { 0.0 } else { band.gain_db };
                                    rsx! {
                                        div { key: "{band.freq}", class: "vlc-eq-col",
                                            span { class: "vlc-bidi-ltr vlc-eq-db vlc-mono", "{display_db:+.0}" }
                                            div {
                                                class: "vlc-eq-bar-track",
                                                "data-testid": "eq-band-{idx}",
                                                role: "slider",
                                                tabindex: 0,
                                                title: "Click to step or scroll wheel to adjust {band.freq}",
                                                aria_label: "{band.freq}",
                                                aria_valuemin: "-12",
                                                aria_valuemax: "12",
                                                aria_valuenow: "{band.gain_db:.1}",
                                                onclick: move |_| {
                                                    state.eq_enabled.set(true);
                                                    let cur = state.eq_bands.read().get(idx).map(|b| b.gain_db).unwrap_or(0.0);
                                                    let next = if cur >= 12.0 { -12.0 } else { (cur + 3.0).min(12.0) };
                                                    if let Some(slot) = state.eq_bands.write().get_mut(idx) {
                                                        slot.gain_db = next;
                                                    }
                                                    state.eq_preset.set(EqPreset::Custom);
                                                    sync_eq_to_engine(
                                                        engine,
                                                        true,
                                                        (state.eq_preamp_db)(),
                                                        &state.eq_bands.read(),
                                                        (state.volume_pct)(),
                                                    );
                                                },
                                                onwheel: move |evt| {
                                                    evt.prevent_default();
                                                    evt.stop_propagation();
                                                    state.eq_enabled.set(true);
                                                    let dy = evt.delta().strip_units().y;
                                                    let delta = if dy < 0.0 { 1.0 } else { -1.0 };
                                                    let cur = state.eq_bands.read().get(idx).map(|b| b.gain_db).unwrap_or(0.0);
                                                    let next = (cur + delta).clamp(-12.0, 12.0);
                                                    if let Some(slot) = state.eq_bands.write().get_mut(idx) {
                                                        slot.gain_db = next;
                                                    }
                                                    state.eq_preset.set(EqPreset::Custom);
                                                    sync_eq_to_engine(
                                                        engine,
                                                        true,
                                                        (state.eq_preamp_db)(),
                                                        &state.eq_bands.read(),
                                                        (state.volume_pct)(),
                                                    );
                                                },
                                                div {
                                                    class: "vlc-eq-bar-fill",
                                                    style: "height: {norm:.1}%;",
                                                }
                                            }
                                            span { class: "vlc-eq-freq vlc-mono", "{band.freq}" }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "vlc-eq-row",
                            span { "Audio Delay" }
                            div { style: "display: flex; align-items: center; gap: 6px;",
                                button {
                                    class: "vlc-mini-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let next = ((state.audio_delay_ms)() - 50).clamp(-2000, 2000);
                                        state.audio_delay_ms.set(next);
                                        sync_audio_delay(engine, next);
                                    },
                                    "-50ms"
                                }
                                span { class: "vlc-bidi-ltr vlc-mono", style: "min-width: 60px; text-align: center;", "{audio_delay:+}ms" }
                                button {
                                    class: "vlc-mini-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let next = ((state.audio_delay_ms)() + 50).clamp(-2000, 2000);
                                        state.audio_delay_ms.set(next);
                                        sync_audio_delay(engine, next);
                                    },
                                    "+50ms"
                                }
                                button {
                                    class: "vlc-mini-btn",
                                    r#type: "button",
                                    onclick: move |_| {
                                        state.audio_delay_ms.set(0);
                                        sync_audio_delay(engine, 0);
                                    },
                                    "0"
                                }
                            }
                        }
                    }
                }

                TabContent { value: "video".to_string(), index: 1usize,
                    div { class: "vlc-fx-body",
                        div { class: "vlc-eq-row",
                            div { style: "display: flex; align-items: center; gap: 8px;",
                                Switch {
                                    checked: vfx.enabled,
                                    aria_label: "Enable Video Effects",
                                    on_checked_change: move |val| {
                                        state.video_effects.write().enabled = val;
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                                span { "Live Video Filter" }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                "data-testid": "video-fx-reset-btn",
                                onclick: move |_| {
                                    let en = state.video_effects.read().enabled;
                                    let next = VideoEffectsState { enabled: en, ..VideoEffectsState::default() };
                                    state.video_effects.set(next);
                                    sync_vfx_to_engine(engine, next);
                                },
                                RotateCcw { size: "12px" }
                                span { "Reset" }
                            }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Brightness" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Brightness",
                                    horizontal: true,
                                    min: 0.2,
                                    max: 2.0,
                                    step: 0.05,
                                    default_value: vfx.brightness,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.brightness = v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 40px; text-align: right;", "{vfx.brightness:.2}" }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Contrast" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Contrast",
                                    horizontal: true,
                                    min: 0.2,
                                    max: 2.0,
                                    step: 0.05,
                                    default_value: vfx.contrast,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.contrast = v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 40px; text-align: right;", "{vfx.contrast:.2}" }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Saturation" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Saturation",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 2.0,
                                    step: 0.05,
                                    default_value: vfx.saturation,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.saturation = v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 40px; text-align: right;", "{vfx.saturation:.2}" }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Hue" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Hue",
                                    horizontal: true,
                                    min: -180.0,
                                    max: 180.0,
                                    step: 5.0,
                                    default_value: vfx.hue_deg,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.hue_deg = v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 40px; text-align: right;", "{vfx.hue_deg:.0}°" }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Gamma" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Gamma",
                                    horizontal: true,
                                    min: 0.2,
                                    max: 2.0,
                                    step: 0.05,
                                    default_value: vfx.gamma,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.gamma = v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", style: "width: 40px; text-align: right;", "{vfx.gamma:.2}" }
                        }

                        div { class: "vlc-eq-row",
                            span { "Rotate & Flip" }
                            div { style: "display: flex; gap: 4px; flex-wrap: wrap;",
                                for rot in VideoRotation::ALL {
                                    button {
                                        key: "rot-{rot.degrees()}",
                                        r#type: "button",
                                        class: if vfx.rotation == rot { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                        onclick: move |_| {
                                            {
                                                let mut w = state.video_effects.write();
                                                w.enabled = true;
                                                w.rotation = rot;
                                            }
                                            sync_vfx_to_engine(engine, (state.video_effects)());
                                        },
                                        "{rot.degrees()}°"
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: if vfx.flip_h { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.flip_h = !w.flip_h;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                    "Flip H"
                                }
                                button {
                                    r#type: "button",
                                    class: if vfx.flip_v { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| {
                                        {
                                            let mut w = state.video_effects.write();
                                            w.enabled = true;
                                            w.flip_v = !w.flip_v;
                                        }
                                        sync_vfx_to_engine(engine, (state.video_effects)());
                                    },
                                    "Flip V"
                                }
                            }
                        }
                    }
                }

                TabContent { value: "spatializer".to_string(), index: 2usize,
                    div { class: "vlc-fx-body",
                        div { class: "vlc-eq-row",
                            div { style: "display: flex; align-items: center; gap: 8px;",
                                Switch {
                                    checked: spat.enabled,
                                    aria_label: "Enable Spatializer",
                                    on_checked_change: move |val| {
                                        state.spatializer.write().enabled = val;
                                        sync_spatializer_to_engine(engine, (state.spatializer)());
                                    },
                                }
                                span { "Room Spatializer" }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    let en = state.spatializer.read().enabled;
                                    let next = SpatializerState { enabled: en, ..SpatializerState::default() };
                                    state.spatializer.set(next);
                                    sync_spatializer_to_engine(engine, next);
                                },
                                RotateCcw { size: "12px" }
                                span { "Reset" }
                            }
                        }
                        div { class: "vlc-eq-row",
                            span { style: "width: 58px;", "Size" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Spatializer Size",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 1.0,
                                    step: 0.05,
                                    default_value: spat.size,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.spatializer.write();
                                            w.enabled = true;
                                            w.size = v;
                                        }
                                        sync_spatializer_to_engine(engine, (state.spatializer)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", "{spat.size:.2}" }
                        }
                        div { class: "vlc-eq-row",
                            span { style: "width: 58px;", "Width" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Spatializer Width",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 10.0,
                                    step: 0.5,
                                    default_value: spat.width,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.spatializer.write();
                                            w.enabled = true;
                                            w.width = v;
                                        }
                                        sync_spatializer_to_engine(engine, (state.spatializer)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", "{spat.width:.1}" }
                        }
                        div { class: "vlc-eq-row",
                            span { style: "width: 58px;", "Wet" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Spatializer Wet",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 1.0,
                                    step: 0.05,
                                    default_value: spat.wet,
                                    on_value_change: move |v: f64| {
                                        {
                                            let mut w = state.spatializer.write();
                                            w.enabled = true;
                                            w.wet = v;
                                        }
                                        sync_spatializer_to_engine(engine, (state.spatializer)());
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr vlc-mono", "{spat.wet:.2}" }
                        }
                    }
                }
            }
        }
    }
}
