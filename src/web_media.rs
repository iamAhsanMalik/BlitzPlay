//! Browser-native HTML5 `<video>`/`<audio>` playback, Web Audio API DSP
//! (10-band EQ, preamp, 200% volume boost, room spatializer, audio delay),
//! direct system downloads, and IndexedDB offline media storage for `wasm32`
//! builds (zero `document::eval`).

#[cfg(target_arch = "wasm32")]
use crate::state::{MediaKind, PlayerState};
#[cfg(target_arch = "wasm32")]
use dioxus_blitzplay::PlayerContext;

pub const WEB_VIDEO_ELEMENT_ID: &str = "blitzplay-web-video";
#[allow(dead_code)]
pub const WEB_AUDIO_ELEMENT_ID: &str = "blitzplay-web-audio";
#[allow(dead_code)]
pub const WEB_EMBED_IFRAME_ID: &str = "blitzplay-web-embed";

pub fn is_youtube_url(uri: &str) -> bool {
    let lower = uri.trim().to_ascii_lowercase();
    lower.contains("youtube.com") || lower.contains("youtu.be")
}

/// Minimal zero-dependency JSON numeric field extractor (used for YouTube `infoDelivery`).
#[allow(dead_code)]
pub fn extract_json_f64(json: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{key}\":");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Minimal zero-dependency JSON string field extractor (used for YouTube oEmbed titles).
#[allow(dead_code)]
pub fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let after_key = json.find(&needle)? + needle.len();
    let rest = json[after_key..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                }
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

/// Returns `true` when `uri` can be played directly by an HTML5 `<video>` or `<audio>` tag
/// (local `blob:` URLs or direct HTTP(S) media files — NOT YouTube/Vimeo/Twitch web pages).
pub fn is_web_playable_uri(uri: &str) -> bool {
    let trimmed = uri.trim();
    if is_extractor_stream_url(trimmed) {
        return false;
    }
    trimmed.starts_with("blob:")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
}

/// Converts YouTube (`watch?v=`, `youtu.be/`, `shorts/`, `live/`, `embed/`) or Vimeo URLs
/// into a browser-playable privacy-enhanced embed URL so pasting YouTube links plays cleanly
/// on Web/WASM instead of throwing HTML5 `<video>` `NotSupportedError`.
pub fn web_embed_url(uri: &str) -> Option<String> {
    let trimmed = uri.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("youtube.com") || lower.contains("youtu.be") {
        let id = if let Some(pos) = trimmed.find("v=") {
            trimmed[pos + 2..]
                .split(['&', '#', '?'])
                .next()
                .unwrap_or("")
        } else if let Some(pos) = lower.find("youtu.be/") {
            trimmed[pos + 9..]
                .split(['?', '&', '#', '/'])
                .next()
                .unwrap_or("")
        } else if let Some(pos) = lower.find("/shorts/") {
            trimmed[pos + 8..]
                .split(['?', '&', '#', '/'])
                .next()
                .unwrap_or("")
        } else if let Some(pos) = lower.find("/live/") {
            trimmed[pos + 6..]
                .split(['?', '&', '#', '/'])
                .next()
                .unwrap_or("")
        } else if let Some(pos) = lower.find("/embed/") {
            trimmed[pos + 7..]
                .split(['?', '&', '#', '/'])
                .next()
                .unwrap_or("")
        } else {
            ""
        };
        let clean: String = id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if clean.len() >= 6 {
            #[cfg(target_arch = "wasm32")]
            let origin_param = web_sys::window()
                .and_then(|w| w.location().origin().ok())
                .filter(|o| o.starts_with("http://") || o.starts_with("https://"))
                .map(|o| format!("&origin={o}"))
                .unwrap_or_default();
            #[cfg(not(target_arch = "wasm32"))]
            let origin_param = String::new();
            return Some(format!(
                "https://www.youtube-nocookie.com/embed/{clean}?autoplay=1&controls=0&disablekb=1&fs=0&iv_load_policy=3&modestbranding=1&rel=0&playsinline=1&enablejsapi=1{origin_param}"
            ));
        }
    }
    if let Some(pos) = lower.find("vimeo.com/") {
        let rest = &trimmed[pos + 10..];
        let seg = rest
            .split(['?', '&', '#', '/'])
            .find(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))?;
        return Some(format!("https://player.vimeo.com/video/{seg}?autoplay=1"));
    }
    None
}

/// Maps a file name / extension to a browser-friendly MIME type for Blob URLs.
#[allow(dead_code)]
pub fn mime_for_filename(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "ts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "m4a" | "aac" => "audio/mp4",
        "srt" | "vtt" => "text/vtt",
        _ => "application/octet-stream",
    }
}

/// Returns `true` if the filename extension looks like an audio-only track.
#[allow(dead_code)]
pub fn is_audio_filename(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "wma"
    )
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use crate::state::{MediaItem, NavSection, StageMode};
    use dioxus::html::FileData;
    use dioxus::prelude::*;
    use js_sys::{Array, Object, Reflect, Uint8Array};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{
        AudioContext, BiquadFilterNode, BiquadFilterType, Blob, BlobPropertyBag, DelayNode,
        GainNode, HtmlAnchorElement, HtmlMediaElement, IdbDatabase, IdbOpenDbRequest,
        IdbTransactionMode, MediaElementAudioSourceNode, Response, StereoPannerNode, Url,
    };

    const ISO_EQ_FREQS_HZ: [f32; 10] = [
        31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
    ];

    struct WebAudioChain {
        element: HtmlMediaElement,
        ctx: AudioContext,
        _source: MediaElementAudioSourceNode,
        preamp_gain: GainNode,
        bands: Vec<BiquadFilterNode>,
        audio_delay: DelayNode,
        dry_gain: GainNode,
        wet_delay: DelayNode,
        wet_feedback: GainNode,
        wet_filter: BiquadFilterNode,
        wet_panner: StereoPannerNode,
        wet_gain: GainNode,
        eq_enabled: bool,
        eq_preamp_db: f64,
        volume_pct: f64,
    }

    impl WebAudioChain {
        fn attach(el: HtmlMediaElement) -> Option<Self> {
            let ctx = AudioContext::new().ok()?;
            let source = ctx.create_media_element_source(&el).ok()?;
            let preamp_gain = ctx.create_gain().ok()?;
            preamp_gain.gain().set_value(1.0);

            let mut bands = Vec::with_capacity(10);
            for (idx, freq) in ISO_EQ_FREQS_HZ.iter().enumerate() {
                let filter = ctx.create_biquad_filter().ok()?;
                let ftype = match idx {
                    0 => BiquadFilterType::Lowshelf,
                    9 => BiquadFilterType::Highshelf,
                    _ => BiquadFilterType::Peaking,
                };
                filter.set_type(ftype);
                filter.frequency().set_value(*freq);
                filter.q().set_value(1.4);
                filter.gain().set_value(0.0);
                bands.push(filter);
            }

            let audio_delay = ctx.create_delay_with_max_delay_time(2.5).ok()?;
            audio_delay.delay_time().set_value(0.0);

            let dry_gain = ctx.create_gain().ok()?;
            dry_gain.gain().set_value(1.0);

            let wet_delay = ctx.create_delay_with_max_delay_time(0.5).ok()?;
            wet_delay.delay_time().set_value(0.035);

            let wet_feedback = ctx.create_gain().ok()?;
            wet_feedback.gain().set_value(0.25);

            let wet_filter = ctx.create_biquad_filter().ok()?;
            wet_filter.set_type(BiquadFilterType::Lowpass);
            wet_filter.frequency().set_value(4200.0);

            let wet_panner = ctx.create_stereo_panner().ok()?;
            wet_panner.pan().set_value(0.0);

            let wet_gain = ctx.create_gain().ok()?;
            wet_gain.gain().set_value(0.0);

            // Wire: source -> preamp -> bands[0..9] -> audio_delay
            source.connect_with_audio_node(&preamp_gain).ok()?;
            let mut prev: &web_sys::AudioNode = preamp_gain.as_ref();
            for b in &bands {
                prev.connect_with_audio_node(b).ok()?;
                prev = b.as_ref();
            }
            prev.connect_with_audio_node(&audio_delay).ok()?;

            // Dry path: audio_delay -> dry_gain -> destination
            let dest = ctx.destination();
            audio_delay.connect_with_audio_node(&dry_gain).ok()?;
            dry_gain.connect_with_audio_node(&dest).ok()?;

            // Wet spatializer path: audio_delay -> wet_delay -> wet_filter -> wet_panner -> wet_gain -> destination
            audio_delay.connect_with_audio_node(&wet_delay).ok()?;
            wet_delay.connect_with_audio_node(&wet_filter).ok()?;
            wet_filter.connect_with_audio_node(&wet_panner).ok()?;
            wet_panner.connect_with_audio_node(&wet_gain).ok()?;
            wet_gain.connect_with_audio_node(&dest).ok()?;
            // Feedback loop for room decay
            wet_filter.connect_with_audio_node(&wet_feedback).ok()?;
            wet_feedback.connect_with_audio_node(&wet_delay).ok()?;

            let _ = ctx.resume();

            Some(Self {
                element: el,
                ctx,
                _source: source,
                preamp_gain,
                bands,
                audio_delay,
                dry_gain,
                wet_delay,
                wet_feedback,
                wet_filter,
                wet_panner,
                wet_gain,
                eq_enabled: false,
                eq_preamp_db: 0.0,
                volume_pct: 100.0,
            })
        }

        fn update_gain(&self) {
            let boost = (self.volume_pct / 100.0).clamp(1.0, 2.0);
            let preamp_lin = if self.eq_enabled {
                10.0_f64.powf(self.eq_preamp_db.clamp(-12.0, 12.0) / 20.0)
            } else {
                1.0
            };
            self.preamp_gain
                .gain()
                .set_value((preamp_lin * boost).clamp(0.0, 6.0) as f32);
        }

        fn resume(&self) {
            let _ = self.ctx.resume();
        }
    }

    thread_local! {
        static WEB_AUDIO_CHAINS: RefCell<HashMap<String, WebAudioChain>> =
            RefCell::new(HashMap::new());
    }

    fn with_audio_chain<F>(element_id: &str, create_if_missing: bool, f: F)
    where
        F: FnOnce(&mut WebAudioChain),
    {
        let Some(el) = media_element(element_id) else {
            return;
        };
        WEB_AUDIO_CHAINS.with(|map| {
            let mut chains = map.borrow_mut();
            let same_el = chains.get(element_id).is_some_and(|c| c.element == el);
            if !same_el {
                chains.remove(element_id);
                if !create_if_missing {
                    return;
                }
                if let Some(chain) = WebAudioChain::attach(el) {
                    chains.insert(element_id.to_string(), chain);
                } else {
                    return;
                }
            }
            if let Some(chain) = chains.get_mut(element_id) {
                chain.resume();
                f(chain);
            }
        });
    }

    pub fn apply_web_audio_eq(
        element_id: &str,
        enabled: bool,
        preamp_db: f64,
        bands_db: &[f64; 10],
        volume_pct: f64,
    ) {
        let needs_dsp = enabled
            || volume_pct > 100.5
            || preamp_db.abs() > 0.05
            || bands_db.iter().any(|g| g.abs() > 0.05);
        with_audio_chain(element_id, needs_dsp, |chain| {
            chain.eq_enabled = enabled;
            chain.eq_preamp_db = preamp_db;
            chain.volume_pct = volume_pct;
            chain.update_gain();
            for (filter, gain_db) in chain.bands.iter().zip(bands_db.iter()) {
                let g = if enabled {
                    gain_db.clamp(-12.0, 12.0) as f32
                } else {
                    0.0
                };
                filter.gain().set_value(g);
            }
        });
    }

    pub fn apply_web_spatializer(element_id: &str, enabled: bool, size: f64, width: f64, wet: f64) {
        with_audio_chain(element_id, enabled, |chain| {
            if !enabled {
                chain.dry_gain.gain().set_value(1.0);
                chain.wet_gain.gain().set_value(0.0);
                chain.wet_feedback.gain().set_value(0.0);
                chain.wet_panner.pan().set_value(0.0);
            } else {
                let s = size.clamp(0.0, 1.0);
                let w = (width / 10.0).clamp(0.0, 1.0);
                let wet_c = wet.clamp(0.0, 1.0);
                // Room delay 12ms..85ms scaled by room size
                chain
                    .wet_delay
                    .delay_time()
                    .set_value((0.012 + s * 0.073) as f32);
                // Tail decay feedback 0.12..0.55 scaled by room size
                chain
                    .wet_feedback
                    .gain()
                    .set_value((0.12 + s * 0.43) as f32);
                // Warmer damping for larger rooms, brighter for wider stereo
                chain
                    .wet_filter
                    .frequency()
                    .set_value((2400.0 + w * 3800.0) as f32);
                // Subtle stereo offset for spatial width perception
                chain.wet_panner.pan().set_value(((w - 0.5) * 0.55) as f32);
                chain.dry_gain.gain().set_value((1.0 - wet_c * 0.35) as f32);
                chain.wet_gain.gain().set_value((wet_c * 0.85) as f32);
            }
        });
    }

    pub fn apply_web_audio_delay(element_id: &str, delay_ms: i32) {
        let secs = (f64::from(delay_ms.max(0)) / 1000.0).clamp(0.0, 2.0);
        with_audio_chain(element_id, secs > 0.001, |chain| {
            chain.audio_delay.delay_time().set_value(secs as f32);
        });
    }

    fn media_element(id: &str) -> Option<HtmlMediaElement> {
        let doc = web_sys::window()?.document()?;
        doc.get_element_by_id(id)?
            .dyn_into::<HtmlMediaElement>()
            .ok()
    }

    pub fn create_blob_url(bytes: &[u8], mime: &str) -> Option<String> {
        let array = Uint8Array::from(bytes);
        let parts = Array::new();
        parts.push(&array.buffer());
        let bag = BlobPropertyBag::new();
        bag.set_type(mime);
        let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &bag).ok()?;
        Url::create_object_url_with_blob(&blob).ok()
    }

    pub fn sync_media_element(
        element_id: &str,
        is_playing: bool,
        volume_pct: f64,
        muted: bool,
        speed: f64,
    ) {
        let Some(el) = media_element(element_id) else {
            return;
        };
        let target_vol = (volume_pct / 100.0).clamp(0.0, 1.0);
        if (el.volume() - target_vol).abs() > 0.005 {
            el.set_volume(target_vol);
        }
        if el.muted() != muted {
            el.set_muted(muted);
        }
        // Apply 101%–200% boost via Web Audio GainNode when requested (or already attached)
        with_audio_chain(element_id, volume_pct > 100.5, |chain| {
            chain.volume_pct = volume_pct;
            chain.update_gain();
        });
        let clamped_speed = speed.clamp(0.25, 4.0);
        if (el.playback_rate() - clamped_speed).abs() > 0.01 {
            el.set_playback_rate(clamped_speed);
        }
        if is_playing && el.paused() {
            let _ = el.play();
        } else if !is_playing && !el.paused() {
            let _ = el.pause();
        }
    }

    pub fn seek_media_element(element_id: &str, position_secs: f64) {
        let Some(el) = media_element(element_id) else {
            return;
        };
        let dur = el.duration();
        let target = if dur.is_finite() && dur > 0.0 {
            position_secs.clamp(0.0, dur)
        } else {
            position_secs.max(0.0)
        };
        el.set_current_time(target);
    }

    pub fn set_browser_fullscreen(enter: bool) {
        let Some(doc) = web_sys::window().and_then(|win| win.document()) else {
            return;
        };
        if enter {
            if doc.fullscreen_element().is_none() {
                if let Some(root) = doc.document_element() {
                    let _ = root.request_fullscreen();
                }
            }
        } else if doc.fullscreen_element().is_some() {
            doc.exit_fullscreen();
        }
    }

    pub fn read_media_telemetry(element_id: &str) -> Option<(f64, f64, bool)> {
        let el = media_element(element_id)?;
        if el.seeking() {
            return None;
        }
        let cur = el.current_time();
        let dur = el.duration();
        let ended = el.ended();
        if !cur.is_finite() {
            return None;
        }
        let clean_dur = if dur.is_finite() && dur > 0.0 {
            dur
        } else {
            0.0
        };
        Some((cur, clean_dur, ended))
    }

    #[derive(Default)]
    struct YtTelemetry {
        current_time: f64,
        duration: f64,
        player_state: i32,
        received_any: bool,
    }

    #[derive(Default)]
    struct YtLastSent {
        is_playing: Option<bool>,
        vol_int: Option<i32>,
        muted: Option<bool>,
        speed_x100: Option<i32>,
    }

    thread_local! {
        static YT_LISTENER_INSTALLED: RefCell<bool> = const { RefCell::new(false) };
        static YT_TELEMETRY: RefCell<YtTelemetry> = RefCell::new(YtTelemetry::default());
        static YT_LAST_SENT: RefCell<YtLastSent> = RefCell::new(YtLastSent::default());
    }

    fn post_yt_raw(payload: &str) {
        let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(super::WEB_EMBED_IFRAME_ID))
        else {
            return;
        };
        let Ok(iframe) = el.dyn_into::<web_sys::HtmlIFrameElement>() else {
            return;
        };
        if let Some(cw) = iframe.content_window() {
            let _ = cw.post_message(&JsValue::from_str(payload), "*");
        }
    }

    fn send_yt_command(func: &str, args_json: &str) {
        let payload = format!(r#"{{"event":"command","func":"{func}","args":{args_json}}}"#);
        post_yt_raw(&payload);
    }

    pub fn reset_yt_bridge() {
        YT_TELEMETRY.with(|cell| {
            *cell.borrow_mut() = YtTelemetry::default();
        });
        YT_LAST_SENT.with(|cell| {
            *cell.borrow_mut() = YtLastSent::default();
        });
    }

    pub fn init_yt_bridge() {
        let already = YT_LISTENER_INSTALLED.with(|c| {
            let mut b = c.borrow_mut();
            if *b {
                true
            } else {
                *b = true;
                false
            }
        });
        if !already {
            if let Some(win) = web_sys::window() {
                let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
                    move |evt: web_sys::MessageEvent| {
                        let origin = evt.origin();
                        if !origin.contains("youtube.com")
                            && !origin.contains("youtube-nocookie.com")
                        {
                            return;
                        }
                        let Some(raw) = evt.data().as_string() else {
                            return;
                        };
                        if !raw.contains("infoDelivery") && !raw.contains("initialDelivery") {
                            return;
                        }
                        let ct = super::extract_json_f64(&raw, "currentTime");
                        let dur = super::extract_json_f64(&raw, "duration");
                        let ps = super::extract_json_f64(&raw, "playerState").map(|v| v as i32);
                        if ct.is_some() || dur.is_some() || ps.is_some() {
                            YT_TELEMETRY.with(|cell| {
                                let mut t = cell.borrow_mut();
                                if let Some(v) = ct {
                                    t.current_time = v.max(0.0);
                                }
                                if let Some(v) = dur {
                                    if v > 0.5 {
                                        t.duration = v;
                                    }
                                }
                                if let Some(v) = ps {
                                    t.player_state = v;
                                }
                                t.received_any = true;
                            });
                        }
                    },
                );
                let _ =
                    win.add_event_listener_with_callback("message", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
        post_yt_raw(r#"{"event":"listening","id":1,"channel":"widget"}"#);
        send_yt_command("addEventListener", r#"["onStateChange"]"#);
    }

    pub fn ping_yt_listening_if_needed() {
        let needs_ping = YT_TELEMETRY.with(|c| !c.borrow().received_any);
        if needs_ping {
            init_yt_bridge();
        }
    }

    pub fn sync_yt_embed(is_playing: bool, volume_pct: f64, muted: bool, speed: f64) {
        let vol_int = volume_pct.clamp(0.0, 100.0).round() as i32;
        let clamped_speed = speed.clamp(0.25, 2.0);
        let speed_x100 = (clamped_speed * 100.0).round() as i32;

        YT_LAST_SENT.with(|cell| {
            let mut last = cell.borrow_mut();
            if last.is_playing != Some(is_playing) {
                if is_playing {
                    send_yt_command("playVideo", "[]");
                } else {
                    send_yt_command("pauseVideo", "[]");
                }
                last.is_playing = Some(is_playing);
            }
            if last.muted != Some(muted) {
                if muted {
                    send_yt_command("mute", "[]");
                } else {
                    send_yt_command("unMute", "[]");
                }
                last.muted = Some(muted);
            }
            if last.vol_int != Some(vol_int) {
                send_yt_command("setVolume", &format!("[{vol_int}]"));
                last.vol_int = Some(vol_int);
            }
            if last.speed_x100 != Some(speed_x100) {
                send_yt_command("setPlaybackRate", &format!("[{clamped_speed:.2}]"));
                last.speed_x100 = Some(speed_x100);
            }
        });
    }

    pub fn seek_yt_embed(position_secs: f64) {
        let target = position_secs.max(0.0);
        send_yt_command("seekTo", &format!("[{target:.2},true]"));
        YT_TELEMETRY.with(|cell| {
            cell.borrow_mut().current_time = target;
        });
    }

    pub fn read_yt_telemetry() -> Option<(f64, f64, bool)> {
        YT_TELEMETRY.with(|cell| {
            let t = cell.borrow();
            if !t.received_any {
                return None;
            }
            Some((t.current_time, t.duration, t.player_state == 0))
        })
    }

    pub async fn fetch_youtube_title(url: &str) -> Option<String> {
        let win = web_sys::window()?;
        let encoded = js_sys::encode_uri_component(url)
            .as_string()
            .unwrap_or_else(|| url.to_string());
        let oembed_url = format!("https://www.youtube.com/oembed?url={encoded}&format=json");
        let resp_val = JsFuture::from(win.fetch_with_str(&oembed_url)).await.ok()?;
        let resp: Response = resp_val.dyn_into().ok()?;
        if !resp.ok() {
            return None;
        }
        let text_val = JsFuture::from(resp.text().ok()?).await.ok()?;
        let json = text_val.as_string()?;
        super::extract_json_string(&json, "title")
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    pub fn trigger_browser_download(url: &str, filename: &str) -> bool {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let Some(doc) = win.document() else {
            return false;
        };
        let Ok(el) = doc.create_element("a") else {
            return false;
        };
        let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() else {
            return false;
        };
        anchor.set_href(url);
        anchor.set_download(filename);
        if !url.starts_with("blob:") {
            anchor.set_target("_blank");
        }
        let _ = anchor.set_attribute("rel", "noopener noreferrer");
        if let Some(body) = doc.body() {
            let _ = body.append_child(&anchor);
            anchor.click();
            let _ = body.remove_child(&anchor);
            true
        } else {
            anchor.click();
            true
        }
    }

    pub async fn fetch_and_save_to_device(url: String, filename: String) -> Result<usize, String> {
        // Fast path: already a local blob: URL -> save directly without network fetch
        if url.starts_with("blob:") {
            if trigger_browser_download(&url, &filename) {
                return Ok(0);
            }
            return Err("Could not trigger browser download".to_string());
        }

        let win = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
        let resp_val = JsFuture::from(win.fetch_with_str(&url))
            .await
            .map_err(|_| "CORS or network blocked direct fetch".to_string())?;
        let resp: Response = resp_val
            .dyn_into()
            .map_err(|_| "Invalid fetch response".to_string())?;
        if !resp.ok() {
            return Err(format!("HTTP {}", resp.status()));
        }
        let blob_promise = resp
            .blob()
            .map_err(|_| "Failed to read response body".to_string())?;
        let blob_val = JsFuture::from(blob_promise)
            .await
            .map_err(|_| "Failed to collect response blob".to_string())?;
        let blob: Blob = blob_val
            .dyn_into()
            .map_err(|_| "Invalid response blob".to_string())?;
        let byte_len = blob.size() as usize;
        let obj_url = Url::create_object_url_with_blob(&blob)
            .map_err(|_| "Could not create download object URL".to_string())?;
        let ok = trigger_browser_download(&obj_url, &filename);
        // Revoke after a short tick so the browser finishes starting the download
        gloo_timers::future::TimeoutFuture::new(2_000).await;
        let _ = Url::revoke_object_url(&obj_url);
        if ok {
            Ok(byte_len)
        } else {
            Err("Browser blocked download trigger".to_string())
        }
    }

    pub async fn save_blob_url_to_indexeddb(
        key: String,
        filename: String,
        mime: String,
        source_url: String,
    ) -> Result<usize, String> {
        let win = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
        let resp_val = JsFuture::from(win.fetch_with_str(&source_url))
            .await
            .map_err(|_| "Could not read media bytes for IndexedDB".to_string())?;
        let resp: Response = resp_val
            .dyn_into()
            .map_err(|_| "Invalid media response".to_string())?;
        let blob_promise = resp
            .blob()
            .map_err(|_| "Failed to extract blob".to_string())?;
        let blob_val = JsFuture::from(blob_promise)
            .await
            .map_err(|_| "Blob conversion failed".to_string())?;
        let blob: Blob = blob_val
            .dyn_into()
            .map_err(|_| "Invalid blob".to_string())?;
        let byte_len = blob.size() as usize;

        let factory = win
            .indexed_db()
            .map_err(|_| "IndexedDB unavailable".to_string())?
            .ok_or_else(|| "IndexedDB disabled in this browser".to_string())?;
        let open_req: IdbOpenDbRequest = factory
            .open_with_u32("blitzplay_offline", 1)
            .map_err(|_| "Could not open IndexedDB".to_string())?;

        // Ensure object store exists on first open
        let on_upgrade = Closure::once(move |evt: web_sys::Event| {
            if let Some(target) = evt.target() {
                if let Ok(req) = target.dyn_into::<IdbOpenDbRequest>() {
                    if let Ok(res) = req.result() {
                        if let Ok(db) = res.dyn_into::<IdbDatabase>() {
                            if !db.object_store_names().contains("media") {
                                let _ = db.create_object_store("media");
                            }
                        }
                    }
                }
            }
        });
        open_req.set_onupgradeneeded(Some(on_upgrade.as_ref().unchecked_ref()));

        let db_promise = js_sys::Promise::new(&mut |resolve, reject| {
            let req_ok = open_req.clone();
            let on_ok = Closure::once(move |_evt: web_sys::Event| {
                let res = req_ok.result().unwrap_or(JsValue::NULL);
                let _ = resolve.call1(&JsValue::NULL, &res);
            });
            let on_err = Closure::once(move |_evt: web_sys::Event| {
                let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("IDB open failed"));
            });
            open_req.set_onsuccess(Some(on_ok.as_ref().unchecked_ref()));
            open_req.set_onerror(Some(on_err.as_ref().unchecked_ref()));
            on_ok.forget();
            on_err.forget();
        });
        let db_val = JsFuture::from(db_promise)
            .await
            .map_err(|_| "Failed to open IndexedDB database".to_string())?;
        on_upgrade.forget();

        let db: IdbDatabase = db_val
            .dyn_into()
            .map_err(|_| "Invalid IndexedDB handle".to_string())?;
        let tx = db
            .transaction_with_str_and_mode("media", IdbTransactionMode::Readwrite)
            .map_err(|_| "Could not start IndexedDB transaction".to_string())?;
        let store = tx
            .object_store("media")
            .map_err(|_| "Offline media store missing".to_string())?;

        let record = Object::new();
        let _ = Reflect::set(
            &record,
            &JsValue::from_str("filename"),
            &JsValue::from_str(&filename),
        );
        let _ = Reflect::set(
            &record,
            &JsValue::from_str("mime"),
            &JsValue::from_str(&mime),
        );
        let _ = Reflect::set(&record, &JsValue::from_str("blob"), &blob);

        let put_req = store
            .put_with_key(&record, &JsValue::from_str(&key))
            .map_err(|_| "Failed to write media to IndexedDB".to_string())?;

        let put_promise = js_sys::Promise::new(&mut |resolve, reject| {
            let on_ok = Closure::once(move |_evt: web_sys::Event| {
                let _ = resolve.call1(&JsValue::NULL, &JsValue::TRUE);
            });
            let on_err = Closure::once(move |_evt: web_sys::Event| {
                let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("IDB write failed"));
            });
            put_req.set_onsuccess(Some(on_ok.as_ref().unchecked_ref()));
            put_req.set_onerror(Some(on_err.as_ref().unchecked_ref()));
            on_ok.forget();
            on_err.forget();
        });
        JsFuture::from(put_promise)
            .await
            .map_err(|_| "IndexedDB write rejected (quota exceeded?)".to_string())?;
        db.close();
        Ok(byte_len)
    }

    pub fn ingest_web_files(
        files: Vec<FileData>,
        mut state: PlayerState,
        _engine: Option<PlayerContext>,
    ) {
        if files.is_empty() {
            return;
        }
        spawn(async move {
            let mut first_idx: Option<usize> = None;
            let mut first_is_video = false;
            let mut loaded_count = 0usize;

            for f in files {
                let name = f.name();
                let lower = name.to_ascii_lowercase();
                if lower.ends_with(".srt") || lower.ends_with(".vtt") || lower.ends_with(".ass") {
                    if let Ok(bytes) = f.read_bytes().await {
                        let text = String::from_utf8_lossy(&bytes);
                        let cues = crate::state::parse_srt_vtt(&text);
                        let count = cues.len();
                        state.subtitle_cues.set(cues);
                        state.loaded_subtitle_name.set(Some(name.clone()));
                        state.subtitle_track.set(name.clone());
                        state.show_osd("Subtitles", format!("Loaded {name} ({count} cues)"));
                    }
                    continue;
                }
                let Ok(bytes) = f.read_bytes().await else {
                    continue;
                };
                let mime = mime_for_filename(&name);
                let Some(blob_url) = create_blob_url(&bytes, mime) else {
                    continue;
                };
                let is_audio = is_audio_filename(&name);
                let existing_idx = state
                    .library
                    .read()
                    .iter()
                    .position(|m| m.title == name && m.artist_or_studio == "Browser Local");
                let idx = if let Some(ei) = existing_idx {
                    if let Some(m) = state.library.write().get_mut(ei) {
                        m.source_uri = Some(blob_url);
                        m.resume_pct = 0.0;
                        m.last_played_at = crate::state::current_epoch_secs();
                    }
                    ei
                } else {
                    let next_idx = state.library.read().len();
                    let item = MediaItem {
                        id: format!("web-local-{}", next_idx + 1),
                        title: name.clone(),
                        subtitle: "Browser Local File".to_string(),
                        kind: if is_audio {
                            MediaKind::Audio
                        } else {
                            MediaKind::Video
                        },
                        codec: if is_audio {
                            "Browser Audio".to_string()
                        } else {
                            "Browser HTML5".to_string()
                        },
                        duration_secs: if is_audio { 240 } else { 180 },
                        resolution: if is_audio {
                            "AUDIO".to_string()
                        } else {
                            "HTML5".to_string()
                        },
                        resume_pct: 0.0,
                        artist_or_studio: "Browser Local".to_string(),
                        watched: false,
                        source_uri: Some(blob_url),
                        last_played_at: crate::state::current_epoch_secs(),
                        thumbnail_url: None,
                    };
                    state.library.write().push(item);
                    next_idx
                };
                if first_idx.is_none() {
                    first_idx = Some(idx);
                    first_is_video = !is_audio;
                }
                loaded_count += 1;
            }

            if let Some(idx) = first_idx {
                state.active_index.set(idx);
                state.position_secs.set(0.0);
                state.is_playing.set(true);
                state.active_section.set(if first_is_video {
                    NavSection::Videos
                } else {
                    NavSection::Music
                });
                if first_is_video {
                    state.mini_player.set(false);
                    state.stage_mode.set(StageMode::Embedded);
                    state.stage_visible.set(true);
                }
                let title = state.current_item().title;
                state.show_osd(
                    "Playing in Browser",
                    if loaded_count == 1 {
                        title
                    } else {
                        format!("{title} (+{} queued)", loaded_count - 1)
                    },
                );
            }
        });
    }

    pub fn load_web_subtitle_files(files: Vec<FileData>, mut state: PlayerState) {
        if files.is_empty() {
            return;
        }
        spawn(async move {
            for f in files {
                let name = f.name();
                if let Ok(bytes) = f.read_bytes().await {
                    let text = String::from_utf8_lossy(&bytes);
                    let cues = crate::state::parse_srt_vtt(&text);
                    let count = cues.len();
                    state.subtitle_cues.set(cues);
                    state.loaded_subtitle_name.set(Some(name.clone()));
                    state.subtitle_track.set(name.clone());
                    state.show_osd("Subtitles", format!("Loaded {name} ({count} cues)"));
                    break;
                }
            }
        });
    }
}

#[cfg(target_arch = "wasm32")]
pub use imp::*;

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn sync_media_element(
    _element_id: &str,
    _is_playing: bool,
    _volume_pct: f64,
    _muted: bool,
    _speed: f64,
) {
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn seek_media_element(_element_id: &str, _position_secs: f64) {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn read_media_telemetry(_element_id: &str) -> Option<(f64, f64, bool)> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn trigger_browser_download(_url: &str, _filename: &str) -> bool {
    false
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn set_browser_fullscreen(_enter: bool) {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn apply_web_audio_eq(
    _element_id: &str,
    _enabled: bool,
    _preamp_db: f64,
    _bands_db: &[f64; 10],
    _volume_pct: f64,
) {
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn apply_web_spatializer(
    _element_id: &str,
    _enabled: bool,
    _size: f64,
    _width: f64,
    _wet: f64,
) {
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn apply_web_audio_delay(_element_id: &str, _delay_ms: i32) {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn reset_yt_bridge() {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn init_yt_bridge() {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn ping_yt_listening_if_needed() {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn sync_yt_embed(_is_playing: bool, _volume_pct: f64, _muted: bool, _speed: f64) {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn seek_yt_embed(_position_secs: f64) {}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn read_yt_telemetry() -> Option<(f64, f64, bool)> {
    None
}

/// Resolved direct media stream metadata from local `yt-dlp` on Desktop (PotPlayer-style).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub struct ResolvedDesktopStream {
    pub direct_url: String,
    pub title: Option<String>,
    pub duration_secs: Option<u32>,
    pub resolution: Option<String>,
}

/// Formats a video height in pixels into a clean badge (`8K`, `4K`, `1440p`, etc.).
#[allow(dead_code)]
pub fn format_height_label(height: u32) -> String {
    if height >= 4320 {
        "8K".to_string()
    } else if height >= 2160 {
        "4K".to_string()
    } else {
        format!("{height}p")
    }
}

/// Combines separate adaptive video + audio URLs into an `mpv` length-prefixed EDL URI
/// (`edl://%<vlen>%<video_url>;!new_stream;%<alen>%<audio_url>`) so `libmpv` plays
/// 4K/8K 60fps HDR YouTube DASH streams with synced audio without URL escaping issues.
#[allow(dead_code)]
pub fn build_mpv_edl_av_uri(video_url: &str, audio_url: &str) -> String {
    let v = video_url.trim();
    let a = audio_url.trim();
    format!("edl://%{}%{};!new_stream;%{}%{}", v.len(), v, a.len(), a)
}

/// Resolves a YouTube/Vimeo/Twitch URL into a direct playable stream URL (including
/// adaptive 4K/8K video+audio via `mpv` EDL), title, duration, and resolution via local
/// `yt-dlp` so BlitzPlay Desktop plays natively with zero YouTube UI.
#[cfg(not(target_arch = "wasm32"))]
pub fn build_desktop_download_request(
    url: String,
    output_dir: std::path::PathBuf,
    requested_quality: dioxus_blitzplay::downloader::DownloadQuality,
    embed_subtitles: bool,
    embed_thumbnail: bool,
    allow_playlist: bool,
) -> (dioxus_blitzplay::downloader::DownloadRequest, bool) {
    let ytdlp_path = dioxus_blitzplay::downloader::resolve_ytdlp_binary().ok();
    let has_ffmpeg =
        dioxus_blitzplay::downloader::resolve_ffmpeg_binary(ytdlp_path.as_deref()).is_some();
    if has_ffmpeg {
        (
            dioxus_blitzplay::downloader::DownloadRequest {
                url,
                output_dir,
                quality: requested_quality,
                embed_subtitles,
                embed_thumbnail,
                subtitle_langs: None,
                allow_playlist,
            },
            false,
        )
    } else {
        let fallback_selector = match requested_quality {
            dioxus_blitzplay::downloader::DownloadQuality::AudioMp3
            | dioxus_blitzplay::downloader::DownloadQuality::AudioOpus => "ba/b".to_string(),
            dioxus_blitzplay::downloader::DownloadQuality::P720 => {
                "b[height<=720][ext=mp4]/b[height<=720]/b".to_string()
            }
            dioxus_blitzplay::downloader::DownloadQuality::Custom(sel) => sel,
            _ => "b[ext=mp4]/b".to_string(),
        };
        (
            dioxus_blitzplay::downloader::DownloadRequest {
                url,
                output_dir,
                quality: dioxus_blitzplay::downloader::DownloadQuality::Custom(fallback_selector),
                embed_subtitles: false,
                embed_thumbnail: false,
                subtitle_langs: None,
                allow_playlist,
            },
            true,
        )
    }
}

/// PotPlayer-style stream quality presets `(id, short_label)`.
pub const STREAM_QUALITY_PRESETS: &[(&str, &str)] = &[
    ("Auto", "Auto"),
    ("2160p", "4K"),
    ("1440p", "1440p"),
    ("1080p", "1080p"),
    ("720p", "720p"),
    ("480p", "480p"),
    ("360p", "360p"),
    ("Audio", "Audio"),
];

/// Maps a BlitzPlay stream quality preset to a yt-dlp `-f` format selector string.
#[allow(dead_code)]
pub fn yt_dlp_format_for_quality(quality: &str) -> &'static str {
    match quality {
        "2160p" => "bestvideo[height<=2160]+bestaudio/best[height<=2160]/best",
        "1440p" => "bestvideo[height<=1440]+bestaudio/best[height<=1440]/best",
        "1080p" => "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best",
        "720p" => "bestvideo[height<=720]+bestaudio/best[height<=720]/best",
        "480p" => "bestvideo[height<=480]+bestaudio/best[height<=480]/best",
        "360p" => "bestvideo[height<=360]+bestaudio/best[height<=360]/best",
        "Audio" => "bestaudio/best",
        _ => "bestvideo[height<=2160]+bestaudio/best[height<=2160]/best",
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn resolve_desktop_direct_stream(uri: &str) -> Result<ResolvedDesktopStream, String> {
    resolve_desktop_direct_stream_with_bin(uri, None, "Auto")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn resolve_desktop_direct_stream_with_bin(
    uri: &str,
    preferred_bin: Option<std::path::PathBuf>,
    quality_preset: &str,
) -> Result<ResolvedDesktopStream, String> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Some(bin) = preferred_bin {
        candidates.push(bin);
    }
    if let Ok(resolved) = dioxus_blitzplay::downloader::resolve_ytdlp_binary() {
        if !candidates.contains(&resolved) {
            candidates.push(resolved);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join(if cfg!(windows) {
                "yt-dlp.exe"
            } else {
                "yt-dlp"
            });
            if bundled.is_file() && !candidates.contains(&bundled) {
                candidates.push(bundled);
            }
        }
    }
    let path_bin = std::path::PathBuf::from(if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    });
    if !candidates.contains(&path_bin) {
        candidates.push(path_bin);
    }
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        let base = std::path::PathBuf::from(home)
            .join(".blitzplay")
            .join("bin");
        for name in ["yt-dlp.exe", "yt-dlp"] {
            let p = base.join(name);
            if p.is_file() && !candidates.contains(&p) {
                candidates.push(p);
            }
        }
    }

    let run_ytdlp = |bin: &std::path::Path,
                     include_js_runtimes: bool,
                     youtube_fallback: bool|
     -> std::io::Result<std::process::Output> {
        let mut cmd = std::process::Command::new(bin);
        cmd.args([
            "--no-playlist",
            "--no-warnings",
            "--no-check-certificates",
            "--socket-timeout",
            "15",
            "--extractor-retries",
            "2",
        ]);
        if include_js_runtimes {
            cmd.args(dioxus_blitzplay::downloader::ytdlp_js_runtime_args(Some(
                bin,
            )));
        }
        if youtube_fallback && is_youtube_url(uri) {
            cmd.args([
                "--no-cache-dir",
                "--extractor-args",
                dioxus_blitzplay::downloader::YOUTUBE_FALLBACK_EXTRACTOR_ARGS,
            ]);
        }
        cmd.args([
            "-f",
            yt_dlp_format_for_quality(quality_preset),
            "--print",
            "%(title)s",
            "--print",
            "%(duration)s",
            "--print",
            "%(height)s",
            "--print",
            "%(urls)s",
            uri,
        ]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.output()
    };

    let mut last_err = String::from("yt-dlp not found");
    for bin in candidates {
        let mut output = run_ytdlp(&bin, true, false);
        if let Ok(ref out) = output {
            if !out.status.success() {
                let stderr_lower = String::from_utf8_lossy(&out.stderr).to_ascii_lowercase();
                if stderr_lower.contains("no such option") && stderr_lower.contains("--js-runtimes")
                {
                    output = run_ytdlp(&bin, false, false);
                } else if is_youtube_url(uri)
                    && (stderr_lower.contains("http error 403")
                        || stderr_lower.contains("403: forbidden")
                        || stderr_lower.contains("no supported javascript runtime")
                        || stderr_lower.contains("forcing sabr"))
                {
                    output = run_ytdlp(&bin, true, true);
                }
            }
        }

        match output {
            Ok(out) if out.status.success() => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let lines: Vec<&str> = stdout.lines().map(str::trim).collect();
                let urls: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|l| l.starts_with("http://") || l.starts_with("https://"))
                    .collect();
                let direct_url = match urls.as_slice() {
                    [] => {
                        last_err = "yt-dlp returned no direct stream URL".to_string();
                        continue;
                    }
                    [single] => (*single).to_string(),
                    [video, audio, ..] => build_mpv_edl_av_uri(video, audio),
                };
                let title = lines
                    .first()
                    .copied()
                    .filter(|s| !s.is_empty() && *s != "NA")
                    .map(str::to_string);
                let duration_secs = lines
                    .get(1)
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|d| d.is_finite() && *d > 0.5)
                    .map(|d| d.round() as u32);
                let resolution = lines
                    .get(2)
                    .and_then(|s| s.parse::<u32>().ok())
                    .filter(|h| *h > 0)
                    .map(format_height_label);
                return Ok(ResolvedDesktopStream {
                    direct_url,
                    title,
                    duration_secs,
                    resolution,
                });
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if !stderr.is_empty() {
                    last_err = stderr;
                }
            }
            Err(e) => {
                last_err = e.to_string();
            }
        }
    }
    Err(last_err)
}

/// Auto-provisions `yt-dlp` and a lightweight JS runtime (QuickJS-NG ~2 MB when needed)
/// via `blitzplay-dl` without blocking the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub async fn ensure_ytdlp_for_playback() -> Option<std::path::PathBuf> {
    let mut bin = dioxus_blitzplay::downloader::resolve_ytdlp_binary().ok();
    #[cfg(any(feature = "auto-provision", feature = "desktop"))]
    {
        if bin.is_none() {
            bin = dioxus_blitzplay::downloader::ensure_ytdlp_binary()
                .await
                .ok();
        }
        if let Some(ref b) = bin {
            let _ = dioxus_blitzplay::downloader::ensure_js_runtime(Some(b)).await;
        }
    }
    #[cfg(not(any(feature = "auto-provision", feature = "desktop")))]
    let _ = &mut bin;
    bin
}

#[allow(dead_code)]
pub fn is_extractor_stream_url(uri: &str) -> bool {
    let lower = uri.to_ascii_lowercase();
    lower.contains("youtube.com")
        || lower.contains("youtu.be")
        || lower.contains("twitch.tv")
        || lower.contains("vimeo.com")
        || lower.contains(".m3u8")
        || lower.contains(".mpd")
}

/// Returns `true` for extractor web pages (YouTube/Vimeo/Twitch) that need `yt-dlp` resolution
/// on Desktop into a direct stream URL (excluding direct HLS/DASH manifests).
#[allow(dead_code)]
pub fn needs_desktop_ytdlp_resolve(uri: &str) -> bool {
    let lower = uri.trim().to_ascii_lowercase();
    (lower.contains("youtube.com")
        || lower.contains("youtu.be")
        || lower.contains("twitch.tv")
        || lower.contains("vimeo.com"))
        && !lower.contains("googlevideo.com")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_urls_resolve_to_embed_and_skip_raw_video_tag() {
        let yt = "https://www.youtube.com/watch?v=hFMYoItZ28A&t=10s";
        assert!(!is_web_playable_uri(yt));
        assert!(is_youtube_url(yt));
        assert!(needs_desktop_ytdlp_resolve(yt));
        let embed = web_embed_url(yt).expect("youtube watch should resolve to embed");
        assert!(embed.starts_with("https://www.youtube-nocookie.com/embed/hFMYoItZ28A?"));
        assert!(embed.contains("controls=0"));
        assert!(embed.contains("enablejsapi=1"));
        let short_embed = web_embed_url("https://youtu.be/dQw4w9WgXcQ")
            .expect("youtu.be should resolve to embed");
        assert!(short_embed.starts_with("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?"));
        assert!(is_web_playable_uri("https://example.org/movie.mp4"));
        assert!(is_web_playable_uri("blob:https://example.org/abc-123"));
    }

    #[test]
    fn stream_quality_presets_map_to_valid_ytdlp_selectors() {
        assert_eq!(
            yt_dlp_format_for_quality("1080p"),
            "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best"
        );
        assert_eq!(
            yt_dlp_format_for_quality("720p"),
            "bestvideo[height<=720]+bestaudio/best[height<=720]/best"
        );
        assert_eq!(yt_dlp_format_for_quality("Audio"), "bestaudio/best");
        assert!(yt_dlp_format_for_quality("Auto").contains("bestvideo[height<=2160]"));
        assert!(STREAM_QUALITY_PRESETS.iter().any(|(id, _)| *id == "1080p"));
    }

    #[test]
    fn json_helpers_parse_youtube_telemetry_and_oembed() {
        let delivery = r#"{"event":"infoDelivery","info":{"currentTime":42.75,"duration":1631,"playerState":1}}"#;
        assert_eq!(extract_json_f64(delivery, "currentTime"), Some(42.75));
        assert_eq!(extract_json_f64(delivery, "duration"), Some(1631.0));
        assert_eq!(extract_json_f64(delivery, "playerState"), Some(1.0));

        let oembed = r#"{"title":"China ranks every country \"Live\"","author_name":"Demo"}"#;
        assert_eq!(
            extract_json_string(oembed, "title").as_deref(),
            Some("China ranks every country \"Live\"")
        );
    }
}

#[cfg(test)]
mod desktop_edl_tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn cli_e2e_resolves_all_potplayer_quality_presets_and_edl_roundtrip() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("blitzplay_wm_audit_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");

        let mock_ytdlp = dir.join("mock_ytdlp_stream.sh");
        let script = r#"#!/bin/sh
FMT=""
while [ $# -gt 0 ]; do
  if [ "$1" = "-f" ]; then
    FMT="$2"
    shift 2
  else
    shift 1
  fi
done
case "$FMT" in
  bestaudio*)
    echo "Mock YouTube Track"
    echo "245"
    echo "NA"
    echo "https://cdn.example.com/audio_only.m4a?fmt=audio"
    ;;
  *)
    echo "Mock YouTube 4K Video"
    echo "2081"
    echo "2160"
    echo "https://cdn.example.com/video.mp4?fmt=video&tag=1"
    echo "https://cdn.example.com/audio.m4a?fmt=audio&tag=2"
    ;;
esac
"#;
        std::fs::write(&mock_ytdlp, script).expect("write mock stream script");
        let mut perms = std::fs::metadata(&mock_ytdlp).expect("stat").permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&mock_ytdlp, perms).expect("chmod +x");

        for (preset, _) in STREAM_QUALITY_PRESETS {
            let resolved = resolve_desktop_direct_stream_with_bin(
                "https://www.youtube.com/watch?v=abc12345678",
                Some(mock_ytdlp.clone()),
                preset,
            )
            .unwrap_or_else(|e| panic!("preset {preset} failed to resolve: {e}"));

            if *preset == "Audio" {
                assert!(
                    resolved
                        .direct_url
                        .starts_with("https://cdn.example.com/audio_only.m4a"),
                    "Audio preset should resolve single audio URL, got {}",
                    resolved.direct_url
                );
                assert_eq!(resolved.duration_secs, Some(245));
                assert_eq!(resolved.title.as_deref(), Some("Mock YouTube Track"));
            } else {
                assert!(
                    resolved.direct_url.starts_with("edl://"),
                    "Video+Audio preset {preset} must build edl:// URI, got {}",
                    resolved.direct_url
                );
                assert_eq!(resolved.duration_secs, Some(2081));
                assert_eq!(resolved.title.as_deref(), Some("Mock YouTube 4K Video"));
                assert_eq!(resolved.resolution.as_deref(), Some("4K"));
            }
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_length_prefixed_mpv_edl_for_adaptive_8k_streams() {
        let v = "https://rr1.googlevideo.com/videoplayback?itag=571&mime=video/mp4";
        let a = "https://rr1.googlevideo.com/videoplayback?itag=251&mime=audio/webm";
        let edl = build_mpv_edl_av_uri(v, a);
        assert_eq!(
            edl,
            format!("edl://%{}%{};!new_stream;%{}%{}", v.len(), v, a.len(), a)
        );
    }

    #[test]
    fn formats_8k_4k_and_standard_height_labels() {
        assert_eq!(format_height_label(4320), "8K");
        assert_eq!(format_height_label(2160), "4K");
        assert_eq!(format_height_label(1440), "1440p");
        assert_eq!(format_height_label(1080), "1080p");
    }
}

/// Returns true if a URL looks like a YouTube/media playlist link.
pub fn is_playlist_url(uri: &str) -> bool {
    let lower = uri.trim().to_ascii_lowercase();
    lower.contains("list=") || lower.contains("/playlist") || lower.contains("/sets/")
}

/// Extracts a reliable YouTube thumbnail URL (`hqdefault.jpg`) from common YouTube link formats.
pub fn youtube_thumbnail_url(uri: &str) -> Option<String> {
    let trimmed = uri.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.contains("youtube.com") || lower.contains("youtu.be")) {
        return None;
    }
    let id = if let Some(pos) = trimmed.find("v=") {
        &trimmed[pos + 2..]
    } else if let Some(pos) = trimmed.find("youtu.be/") {
        &trimmed[pos + 9..]
    } else if let Some(pos) = trimmed.find("/shorts/") {
        &trimmed[pos + 8..]
    } else if let Some(pos) = trimmed.find("/live/") {
        &trimmed[pos + 6..]
    } else {
        let pos = trimmed.find("/embed/")?;
        &trimmed[pos + 7..]
    };
    let clean: String = id
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean.len() == 11 {
        Some(format!("https://i.ytimg.com/vi/{clean}/hqdefault.jpg"))
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn encode_base64_simple(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Extracts a small JPEG frame (`320px` wide) from a local video file using bundled/PATH `ffmpeg`
/// and returns it as a `data:image/jpeg;base64,...` URI for instant library thumbnails.
#[cfg(not(target_arch = "wasm32"))]
pub fn extract_local_video_thumbnail_data_uri(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.contains("://") {
        return None;
    }
    let ytdlp_path = dioxus_blitzplay::downloader::resolve_ytdlp_binary().ok();
    let ffmpeg = dioxus_blitzplay::downloader::resolve_ffmpeg_binary(ytdlp_path.as_deref())
        .unwrap_or_else(|| {
            std::path::PathBuf::from(if cfg!(windows) {
                "ffmpeg.exe"
            } else {
                "ffmpeg"
            })
        });

    for seek in ["00:00:02", "00:00:00"] {
        let mut cmd = std::process::Command::new(&ffmpeg);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            seek,
            "-i",
            trimmed,
            "-frames:v",
            "1",
            "-vf",
            "scale=320:-2",
            "-q:v",
            "6",
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "pipe:1",
        ]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        if let Ok(out) = cmd.output() {
            if out.status.success() && out.stdout.len() > 256 && out.stdout.len() < 120_000 {
                let b64 = encode_base64_simple(&out.stdout);
                return Some(format!("data:image/jpeg;base64,{b64}"));
            }
        }
    }
    None
}
