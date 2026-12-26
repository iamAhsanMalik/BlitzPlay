use crate::state::format_time;
use dioxus::prelude::*;
use std::fmt::Write;

const BAR_COUNT: usize = 72;
const VIEW_W: f64 = 360.0;
const VIEW_H: f64 = 48.0;

pub fn build_waveform_path(seed: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in seed.bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }

    let step = VIEW_W / (BAR_COUNT as f64);
    let bar_w = (step * 0.56).max(2.0);
    let mut d = String::with_capacity(BAR_COUNT * 24);

    for i in 0..BAR_COUNT {
        hash = hash
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let norm = ((hash >> 32) & 0xff) as f64 / 255.0;
        let envelope = 0.35 + 0.65 * ((i as f64 / BAR_COUNT as f64) * std::f64::consts::PI).sin();
        let h = (6.0 + norm * envelope * (VIEW_H - 10.0)).clamp(6.0, VIEW_H - 4.0);
        let x = (i as f64) * step;
        let y = (VIEW_H - h) * 0.5;
        let _ = write!(d, "M{x:.1} {y:.1}h{bar_w:.1}v{h:.1}h-{bar_w:.1}Z ");
    }
    d
}

#[component]
pub fn WaveformScrubber(
    track_id: String,
    position_secs: f64,
    duration_secs: u32,
    on_seek: EventHandler<f64>,
) -> Element {
    let dur = f64::from(duration_secs.max(1));
    let pct = (position_secs / dur * 100.0).clamp(0.0, 100.0);
    let path_d = build_waveform_path(&track_id);
    let mut track_width = use_signal(|| 360.0_f64);

    rsx! {
        div {
            class: "vlc-waveform-shell",
            "data-testid": "waveform-scrubber",
            role: "slider",
            tabindex: 0,
            aria_label: "Audio waveform scrubber",
            aria_valuemin: "0",
            aria_valuemax: "{duration_secs}",
            aria_valuenow: "{position_secs as u32}",
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => on_seek.call((position_secs + 5.0).clamp(0.0, dur)),
                    Key::Named(NamedKey::ArrowLeft) => on_seek.call((position_secs - 5.0).clamp(0.0, dur)),
                    Key::Named(NamedKey::Home) => on_seek.call(0.0),
                    Key::Named(NamedKey::End) => on_seek.call(dur),
                    _ => {}
                }
            },
            div {
                class: "vlc-waveform-track",
                onmounted: move |evt| {
                    spawn(async move {
                        if let Ok(rect) = evt.get_client_rect().await {
                            let w = rect.width();
                            if w > 24.0 {
                                track_width.set(w);
                            }
                        }
                    });
                },
                onmousedown: move |evt| {
                    let w = (track_width)().max(1.0);
                    let ratio = (evt.element_coordinates().x / w).clamp(0.0, 1.0);
                    on_seek.call(ratio * dur);
                },
                svg {
                    class: "vlc-waveform-svg",
                    view_box: "0 0 360 48",
                    preserve_aspect_ratio: "none",
                    path {
                        d: "{path_d}",
                        fill: "rgba(180, 184, 200, 0.34)",
                    }
                }
                div {
                    class: "vlc-waveform-played-clip",
                    style: "width: {pct:.2}%;",
                    svg {
                        class: "vlc-waveform-svg",
                        view_box: "0 0 360 48",
                        preserve_aspect_ratio: "none",
                        path {
                            d: "{path_d}",
                            fill: "var(--vlc-accent)",
                        }
                    }
                }
            }
            div { class: "vlc-waveform-ticks",
                for step_pct in [0u32, 25, 50, 75, 100] {
                    button {
                        key: "wf-{step_pct}",
                        r#type: "button",
                        class: "vlc-waveform-jump",
                        onclick: move |_| on_seek.call(dur * f64::from(step_pct) / 100.0),
                        span { class: "vlc-bidi-ltr", "{format_time((dur * f64::from(step_pct) / 100.0) as u32)}" }
                    }
                }
            }
        }
    }
}
