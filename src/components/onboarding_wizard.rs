use crate::components::icons::VlcConeSvg;
use crate::state::set_active_profile_idx_synced;
use crate::state::use_player_state;
use crate::theme::{AccentPreset, ThemeMode};
use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronLeft, ChevronRight, X};

#[component]
pub fn OnboardingWizard() -> Element {
    let mut state = use_player_state();
    let mut step = use_signal(|| 0usize);

    if !(state.onboarding_open)() {
        return rsx! {};
    }

    let cur_step = (step)();
    let active_theme = (state.theme_mode)();
    let active_accent = (state.accent_preset)();
    let profiles = state.profiles.read().clone();
    let active_prof = (state.active_profile_idx)().min(profiles.len().saturating_sub(1));

    rsx! {
        div {
            class: "vlc-modal-backdrop",
            "data-testid": "onboarding-wizard",
            onclick: move |_| { state.onboarding_open.set(false); step.set(0); },
            div {
                class: "vlc-onb-modal",
                onclick: move |evt| evt.stop_propagation(),

                // Top bar with close + step pills
                div { class: "vlc-onb-top",
                    div { class: "vlc-onb-dots",
                        for s in 0..4usize {
                            button {
                                key: "od-{s}",
                                class: if s == cur_step { "vlc-onb-dot vlc-onb-dot-active" } else { "vlc-onb-dot" },
                                r#type: "button",
                                aria_label: "Step {s + 1}",
                                onclick: move |_| step.set(s),
                            }
                        }
                    }
                    button {
                        class: "vlc-icon-btn",
                        r#type: "button",
                        aria_label: "Close welcome setup",
                        onclick: move |_| { state.onboarding_open.set(false); step.set(0); },
                        X { size: "16px" }
                    }
                }

                // Step Content
                div { class: "vlc-onb-body",
                    match cur_step {
                        0 => rsx! {
                            div { class: "vlc-onb-hero",
                                VlcConeSvg { size: 54 }
                                h2 { class: "vlc-onb-title", "Welcome to BlitzPlay" }
                                p { class: "vlc-onb-sub", "Choose your preferred appearance. You can change this anytime in Global Settings." }
                            }
                            div { class: "vlc-onb-theme-grid",
                                for mode in ThemeMode::ALL {
                                    button {
                                        key: "ot-{mode.as_attr()}",
                                        class: if active_theme == mode { "vlc-onb-card vlc-onb-card-active" } else { "vlc-onb-card" },
                                        r#type: "button",
                                        onclick: move |_| state.theme_mode.set(mode),
                                        div { class: "vlc-onb-preview vlc-onb-preview-{mode.as_attr()}" }
                                        span { class: "vlc-onb-card-label", "{mode.label()}" }
                                    }
                                }
                            }
                        },
                        1 => rsx! {
                            div { class: "vlc-onb-hero",
                                h2 { class: "vlc-onb-title", "Pick Your Accent Color" }
                                p { class: "vlc-onb-sub", "9 accent swatches — live across controls, active tabs, and seek bars." }
                            }
                            div { class: "vlc-onb-swatches",
                                for preset in AccentPreset::ALL {
                                    button {
                                        key: "oa-{preset.as_attr()}",
                                        class: if active_accent == preset { "vlc-onb-swatch-btn vlc-onb-swatch-active" } else { "vlc-onb-swatch-btn" },
                                        r#type: "button",
                                        onclick: move |_| state.accent_preset.set(preset),
                                        span {
                                            class: "vlc-onb-swatch-dot",
                                            style: "background: {preset.hex()};",
                                        }
                                        span { "{preset.label()}" }
                                    }
                                }
                            }
                        },
                        2 => rsx! {
                            div { class: "vlc-onb-hero",
                                h2 { class: "vlc-onb-title", "Choose a Player Profile" }
                                p { class: "vlc-onb-sub", "Tailors the bottom control bar for movies, binge-watching shows, lossless music, or frame-by-frame work." }
                            }
                            div { class: "vlc-onb-prof-grid",
                                for (idx, prof) in profiles.into_iter().enumerate() {
                                    button {
                                        key: "op-{idx}-{prof.name}",
                                        class: if idx == active_prof { "vlc-onb-card vlc-onb-card-active" } else { "vlc-onb-card" },
                                        r#type: "button",
                                        onclick: move |_| set_active_profile_idx_synced(state, idx),
                                        span { class: "vlc-onb-card-label", "{prof.name}" }
                                        span { class: "vlc-onb-card-meta vlc-mono", "{prof.left.len()} left · {prof.right.len()} right" }
                                    }
                                }
                            }
                        },
                        _ => rsx! {
                            div { class: "vlc-onb-hero",
                                VlcConeSvg { size: 48 }
                                h2 { class: "vlc-onb-title", "You're All Set" }
                                p { class: "vlc-onb-sub", "Press Space to play, F for fullscreen, Ctrl+K to search anywhere, and Ctrl+\\ to hide the UI." }
                            }
                            div { class: "vlc-onb-ready-pills",
                                span { class: "vlc-kbd-badge vlc-mono", "Space · Play/Pause" }
                                span { class: "vlc-kbd-badge vlc-mono", "F · Fullscreen" }
                                span { class: "vlc-kbd-badge vlc-mono", "Ctrl+K · Search" }
                                span { class: "vlc-kbd-badge vlc-mono", "Ctrl+\\ · Hide UI" }
                            }
                        },
                    }
                }

                // Footer nav
                div { class: "vlc-onb-footer",
                    if cur_step > 0 {
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            onclick: move |_| step.set(cur_step - 1),
                            ChevronLeft { size: "14px" }
                            span { "Back" }
                        }
                    } else {
                        button {
                            class: "vlc-chip-btn",
                            r#type: "button",
                            onclick: move |_| { state.onboarding_open.set(false); step.set(0); },
                            "Skip"
                        }
                    }

                    if cur_step < 3 {
                        button {
                            class: "vlc-btn-accent",
                            r#type: "button",
                            onclick: move |_| step.set(cur_step + 1),
                            span { "Continue" }
                            ChevronRight { size: "14px" }
                        }
                    } else {
                        button {
                            class: "vlc-btn-accent",
                            r#type: "button",
                            onclick: move |_| {
                                state.onboarding_open.set(false);
                                step.set(0);
                            },
                            Check { size: "14px" }
                            span { "Start Watching" }
                        }
                    }
                }
            }
        }
    }
}
