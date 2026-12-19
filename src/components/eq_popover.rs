use crate::state::use_player_state;
use dioxus::prelude::*;
use dioxus_components::slider::Slider;
use dioxus_components::switch::Switch;

#[component]
pub fn EqualizerPopover() -> Element {
    let mut state = use_player_state();
    if !(state.eq_open)() {
        return rsx! {};
    }

    let bands = state.eq_bands.read().clone();

    rsx! {
        section {
            class: "vlc-eq-popover",
            role: "dialog",
            aria_label: "10-Band Equalizer",
            div { class: "vlc-eq-row",
                strong { "10-Band Equalizer" }
                Switch {
                    checked: (state.eq_enabled)(),
                    aria_label: "Enable Equalizer",
                    on_checked_change: move |val| state.eq_enabled.set(val),
                }
            }
            for (idx, band) in bands.into_iter().enumerate() {
                div { key: "{band.freq}", class: "vlc-eq-row",
                    span { style: "width: 52px; color: var(--vlc-text-muted);", "{band.freq}" }
                    div { style: "flex: 1;",
                        Slider {
                            label: band.freq,
                            horizontal: true,
                            min: -12.0,
                            max: 12.0,
                            step: 0.5,
                            default_value: band.gain_db,
                            on_value_change: move |val: f64| {
                                if let Some(b) = state.eq_bands.write().get_mut(idx) {
                                    b.gain_db = val;
                                }
                            },
                        }
                    }
                    span { style: "width: 46px; text-align: right; font-variant-numeric: tabular-nums;",
                        "{band.gain_db:+.1} dB"
                    }
                }
            }
        }
    }
}
