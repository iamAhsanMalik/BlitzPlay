use dioxus::prelude::*;

/// Signature BlitzPlay geometric logo: an electric amber-to-coral play triangle
/// sliced by a crisp lightning bolt inside a dark obsidian squircle.
#[component]
pub fn BlitzPlayLogo(#[props(default = 20)] size: u32) -> Element {
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 32 32",
            fill: "none",
            "aria-hidden": "true",
            defs {
                linearGradient {
                    id: "blitzPlayGrad",
                    x1: "4",
                    y1: "4",
                    x2: "28",
                    y2: "28",
                    gradient_units: "userSpaceOnUse",
                    stop { offset: "0%", stop_color: "#ffb340" }
                    stop { offset: "55%", stop_color: "#ff6b1a" }
                    stop { offset: "100%", stop_color: "#e13d5a" }
                }
            }
            // Dark rounded obsidian tile with subtle rim
            rect {
                x: "1",
                y: "1",
                width: "30",
                height: "30",
                rx: "8",
                fill: "#121318",
                stroke: "#2b2d38",
                stroke_width: "1",
            }
            // Vibrant geometric Play triangle
            path {
                d: "M10 8.2L24.5 16L10 23.8V8.2Z",
                fill: "url(#blitzPlayGrad)",
            }
            // Razor-sharp Blitz lightning bolt cutting across the play prism
            path {
                d: "M18.1 5.5L11.6 16.4H16.2L14.2 26.5L21.5 14.8H16.7L18.1 5.5Z",
                fill: "#fff8ef",
            }
        }
    }
}

/// Backward-compatible alias that renders [`BlitzPlayLogo`].
#[component]
pub fn VlcConeSvg(#[props(default = 20)] size: u32) -> Element {
    rsx! {
        BlitzPlayLogo { size }
    }
}

/// Signature Juxtopposed Cone Volume SVG wedge (88x28).
/// Keeps the classic green -> orange -> red loudness gradient regardless of accent color.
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
