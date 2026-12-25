use crate::effects::{EqPreset, SpatializerState, VideoEffectsState, VideoRotation};
use crate::state::use_player_state;
use dioxus::prelude::*;
use dioxus_components::slider::Slider;
use dioxus_components::switch::Switch;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use dioxus_icons::lucide::{RotateCcw, X};

#[component]
pub fn EqualizerPopover() -> Element {
    let mut state = use_player_state();
    if !(state.eq_open)() {
        return rsx! {};
    }

    let bands = state.eq_bands.read().clone();
    let eq_enabled = (state.eq_enabled)();
    let preset = (state.eq_preset)();
    let preamp = (state.eq_preamp_db)();
    let vfx = (state.video_effects)();
    let spat = (state.spatializer)();

    rsx! {
        section {
            class: "vlc-eq-popover vlc-effects-panel",
            "data-testid": "effects-panel",
            aria_label: "Audio Equalizer and Video Effects",
            div { class: "vlc-eq-row",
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
                                    on_checked_change: move |val| state.eq_enabled.set(val),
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
                                },
                                RotateCcw { size: "12px" }
                                span { "Reset" }
                            }
                        }

                        div { class: "vlc-filter-group",
                            for p in EqPreset::ALL {
                                button {
                                    key: "eqp-{p.label()}",
                                    r#type: "button",
                                    class: if preset == p { "vlc-chip vlc-chip-active" } else { "vlc-chip" },
                                    onclick: move |_| {
                                        state.eq_preset.set(p);
                                        if let Some(gains) = p.default_gains() {
                                            let mut list = state.eq_bands.write();
                                            for (slot, gain) in list.iter_mut().zip(gains.iter()) {
                                                slot.gain_db = *gain;
                                            }
                                        }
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
                                    min: -20.0,
                                    max: 20.0,
                                    step: 0.5,
                                    default_value: preamp,
                                    on_value_change: move |v: f64| {
                                        state.eq_preamp_db.set(v);
                                        state.eq_preset.set(EqPreset::Custom);
                                    },
                                }
                            }
                            span { class: "vlc-bidi-ltr", style: "width: 48px; text-align: right;", "{preamp:+.1} dB" }
                        }

                        div { class: "vlc-eq-vertical-grid",
                            for (idx, band) in bands.into_iter().enumerate() {
                                {
                                    let norm = ((band.gain_db + 20.0) / 40.0 * 100.0).clamp(0.0, 100.0);
                                    rsx! {
                                        div { key: "{band.freq}", class: "vlc-eq-col",
                                            span { class: "vlc-bidi-ltr vlc-eq-db", "{band.gain_db:+.0}" }
                                            div {
                                                class: "vlc-eq-bar-track",
                                                "data-testid": "eq-band-{idx}",
                                                role: "slider",
                                                tabindex: 0,
                                                aria_label: "{band.freq}",
                                                aria_valuemin: "-20",
                                                aria_valuemax: "20",
                                                aria_valuenow: "{band.gain_db:.1}",
                                                onclick: move |_| {
                                                    let next = if band.gain_db >= 12.0 { -6.0 } else { (band.gain_db + 3.0).min(20.0) };
                                                    if let Some(slot) = state.eq_bands.write().get_mut(idx) {
                                                        slot.gain_db = next;
                                                    }
                                                    state.eq_preset.set(EqPreset::Custom);
                                                },
                                                div {
                                                    class: "vlc-eq-bar-fill",
                                                    style: "height: {norm:.1}%;",
                                                }
                                            }
                                            span { class: "vlc-eq-freq", "{band.freq}" }
                                        }
                                    }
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
                                    on_checked_change: move |val| state.video_effects.write().enabled = val,
                                }
                                span { "Live Video Filter" }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                "data-testid": "video-fx-reset-btn",
                                onclick: move |_| {
                                    let en = state.video_effects.read().enabled;
                                    state.video_effects.set(VideoEffectsState { enabled: en, ..VideoEffectsState::default() });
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
                                    on_value_change: move |v: f64| state.video_effects.write().brightness = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", style: "width: 40px; text-align: right;", "{vfx.brightness:.2}" }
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
                                    on_value_change: move |v: f64| state.video_effects.write().contrast = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", style: "width: 40px; text-align: right;", "{vfx.contrast:.2}" }
                        }

                        div { class: "vlc-eq-row",
                            span { style: "width: 78px;", "Saturation" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Saturation",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 3.0,
                                    step: 0.05,
                                    default_value: vfx.saturation,
                                    on_value_change: move |v: f64| state.video_effects.write().saturation = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", style: "width: 40px; text-align: right;", "{vfx.saturation:.2}" }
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
                                    on_value_change: move |v: f64| state.video_effects.write().hue_deg = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", style: "width: 40px; text-align: right;", "{vfx.hue_deg:.0}°" }
                        }

                        div { class: "vlc-eq-row",
                            span { "Rotate & Flip" }
                            div { style: "display: flex; gap: 4px; flex-wrap: wrap;",
                                for rot in VideoRotation::ALL {
                                    button {
                                        key: "rot-{rot.degrees()}",
                                        r#type: "button",
                                        class: if vfx.rotation == rot { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                        onclick: move |_| state.video_effects.write().rotation = rot,
                                        "{rot.degrees()}°"
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: if vfx.flip_h { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| {
                                        let cur = state.video_effects.read().flip_h;
                                        state.video_effects.write().flip_h = !cur;
                                    },
                                    "Flip H"
                                }
                                button {
                                    r#type: "button",
                                    class: if vfx.flip_v { "vlc-mini-btn vlc-chip-active" } else { "vlc-mini-btn" },
                                    onclick: move |_| {
                                        let cur = state.video_effects.read().flip_v;
                                        state.video_effects.write().flip_v = !cur;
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
                                    on_checked_change: move |val| state.spatializer.write().enabled = val,
                                }
                                span { "Room Spatializer" }
                            }
                            button {
                                class: "vlc-mini-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    let en = state.spatializer.read().enabled;
                                    state.spatializer.set(SpatializerState { enabled: en, ..SpatializerState::default() });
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
                                    max: 1.1,
                                    step: 0.05,
                                    default_value: spat.size,
                                    on_value_change: move |v: f64| state.spatializer.write().size = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", "{spat.size:.2}" }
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
                                    on_value_change: move |v: f64| state.spatializer.write().width = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", "{spat.width:.1}" }
                        }
                        div { class: "vlc-eq-row",
                            span { style: "width: 58px;", "Damp" }
                            div { style: "flex: 1;",
                                Slider {
                                    label: "Spatializer Damp",
                                    horizontal: true,
                                    min: 0.0,
                                    max: 1.0,
                                    step: 0.05,
                                    default_value: spat.damp,
                                    on_value_change: move |v: f64| state.spatializer.write().damp = v,
                                }
                            }
                            span { class: "vlc-bidi-ltr", "{spat.damp:.2}" }
                        }
                    }
                }
            }
        }
    }
}
