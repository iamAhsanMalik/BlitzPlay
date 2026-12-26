//! Browser-native HTML5 `<video>`/`<audio>` playback, direct system downloads,
//! and IndexedDB offline media storage for `wasm32` builds (zero `document::eval`).

#[cfg(target_arch = "wasm32")]
use crate::state::{MediaKind, PlayerState};
#[cfg(target_arch = "wasm32")]
use dioxus_blitzplay::PlayerContext;

pub const WEB_VIDEO_ELEMENT_ID: &str = "blitzplay-web-video";
#[allow(dead_code)]
pub const WEB_AUDIO_ELEMENT_ID: &str = "blitzplay-web-audio";

/// Returns `true` when `uri` can be played directly by an HTML5 `<video>` or `<audio>` tag.
pub fn is_web_playable_uri(uri: &str) -> bool {
    let trimmed = uri.trim();
    trimmed.starts_with("blob:")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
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
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{
        Blob, BlobPropertyBag, HtmlAnchorElement, HtmlMediaElement, IdbDatabase, IdbOpenDbRequest,
        IdbTransactionMode, Response, Url,
    };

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
                    state.subtitle_track.set(name.clone());
                    state.show_osd("Subtitles", format!("Loaded {name}"));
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
