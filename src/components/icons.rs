use dioxus::prelude::*;

/// Signature Juxtopposed VLC Cone SVG (uses crisp orange stripes with dark-neutral contour).
#[component]
pub fn VlcConeSvg(#[props(default = 20)] size: u32) -> Element {
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            "aria-hidden": "true",
            // Base platform
            path {
                d: "M4 19.5h16l-1.5-2.5h-13L4 19.5Z",
                fill: "#d37918",
            }
            // Cone body
            path {
                d: "M6.2 17L10.4 4.4c.3-.9 1.1-1.4 1.6-1.4s1.3.5 1.6 1.4L17.8 17H6.2Z",
                fill: "#e88a24",
            }
            // Upper reflective white stripe
            path {
                d: "M9.3 8.5h5.4l.8 2.4H8.5l.8-2.4Z",
                fill: "#f5f5f5",
            }
            // Lower reflective white stripe
            path {
                d: "M7.8 13.1h8.4l.8 2.4H7.0l.8-2.4Z",
                fill: "#f5f5f5",
            }
            // Subtle bottom shadow rim
            rect {
                x: "3.5",
                y: "19.5",
                width: "17",
                height: "1.6",
                rx: "0.8",
                fill: "#ab6314",
            }
        }
    }
}

/// Signature Juxtopposed Cone Volume SVG wedge (88x28).
/// Keeps VLC's classic green -> orange -> red loudness gradient regardless of accent color.
#[component]
pub fn ConeVolumeSvg(volume_pct: f64, #[props(default = false)] bar_style: bool) -> Element {
    let clamped = volume_pct.clamp(0.0, 200.0);
    let fill_w = (clamped / 200.0) * 88.0;
    let is_boost = clamped > 100.0;

    if bar_style {
        rsx! {
            svg {
                class: "vlc-cone-vol-svg",
                width: "88",
                height: "28",
                view_box: "0 0 88 28",
                fill: "none",
                "aria-hidden": "true",
                defs {
                    linearGradient { id: "vlcVolGradBar", x1: "0", y1: "0", x2: "88", y2: "0", gradient_units: "userSpaceOnUse",
                        stop { offset: "0%", stop_color: "#19a234" }
                        stop { offset: "50%", stop_color: "#d37918" }
                        stop { offset: "100%", stop_color: "#e15032" }
                    }
                    clipPath { id: "vlcVolClipBar",
                        rect { x: "0", y: "10", width: "{fill_w:.1}", height: "8", rx: "4" }
                    }
                }
                rect { x: "0", y: "10", width: "88", height: "8", rx: "4", fill: "#282828" }
                rect { x: "0", y: "10", width: "88", height: "8", rx: "4", fill: "url(#vlcVolGradBar)", clip_path: "url(#vlcVolClipBar)" }
                // 100% Unity tick
                line { x1: "44", y1: "8", x2: "44", y2: "20", stroke: if is_boost { "#eaeaea" } else { "#525252" }, stroke_width: "1" }
            }
        }
    } else {
        rsx! {
            svg {
                class: "vlc-cone-vol-svg",
                width: "88",
                height: "28",
                view_box: "0 0 88 28",
                fill: "none",
                "aria-hidden": "true",
                defs {
                    linearGradient { id: "vlcVolGrad", x1: "0", y1: "0", x2: "88", y2: "0", gradient_units: "userSpaceOnUse",
                        stop { offset: "0%", stop_color: "#19a234" }
                        stop { offset: "50%", stop_color: "#d37918" }
                        stop { offset: "100%", stop_color: "#e15032" }
                    }
                    clipPath { id: "vlcVolClip",
                        rect { x: "0", y: "0", width: "{fill_w:.1}", height: "28" }
                    }
                }
                // Background unlit cone wedge
                path {
                    d: "M2 24 L84 4 C86 3.5 87 4.5 87 6.5 L87 23 C87 24.5 85.8 25.5 84.3 25.5 L3.5 25.5 C2 25.5 1.2 24.5 2 24 Z",
                    fill: "#282828",
                }
                // Active filled cone wedge
                path {
                    d: "M2 24 L84 4 C86 3.5 87 4.5 87 6.5 L87 23 C87 24.5 85.8 25.5 84.3 25.5 L3.5 25.5 C2 25.5 1.2 24.5 2 24 Z",
                    fill: "url(#vlcVolGrad)",
                    clip_path: "url(#vlcVolClip)",
                }
                // 100% unity divider tick
                line {
                    x1: "44",
                    y1: "14",
                    x2: "44",
                    y2: "25.5",
                    stroke: if is_boost { "#eaeaea" } else { "#444444" },
                    stroke_width: "1",
                    stroke_dasharray: "2 1.5",
                }
            }
        }
    }
}
