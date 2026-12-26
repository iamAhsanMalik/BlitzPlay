//! Cross-platform persistence for BlitzPlay library, Recent history, resume
//! positions, saved network streams, playlists, bookmarks, and preferences.
//!
//! - **Web (`wasm32`)**: Stored in IndexedDB (`blitzplay_state` -> `kv` -> `app_state_v1`)
//!   using pure `web-sys` (zero `document::eval`).
//! - **Desktop / Mobile (`not(wasm32)`)**: Stored atomically as JSON in the
//!   platform user-data directory (`%APPDATA%\BlitzPlay\state_v1.json` on Windows,
//!   `~/Library/Application Support/BlitzPlay/state_v1.json` on macOS,
//!   `${XDG_CONFIG_HOME:-~/.config}/blitzplay/state_v1.json` on Linux/Android).

use crate::state::{BookmarkItem, MediaItem, PlaylistEntry, SavedStream};
use serde::{Deserialize, Serialize};

pub const PERSISTED_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersistedAppState {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub library: Vec<MediaItem>,
    #[serde(default)]
    pub playlists: Vec<PlaylistEntry>,
    #[serde(default)]
    pub saved_streams: Vec<SavedStream>,
    #[serde(default)]
    pub bookmarks: Vec<BookmarkItem>,
    #[serde(default = "default_volume")]
    pub volume_pct: f64,
    #[serde(default = "default_speed")]
    pub playback_speed: f64,
    #[serde(default)]
    pub theme_mode: String,
    #[serde(default)]
    pub accent_preset: String,
}

fn default_version() -> u32 {
    PERSISTED_SCHEMA_VERSION
}

fn default_volume() -> f64 {
    100.0
}

fn default_speed() -> f64 {
    1.0
}

impl Default for PersistedAppState {
    fn default() -> Self {
        Self {
            version: PERSISTED_SCHEMA_VERSION,
            library: Vec::new(),
            playlists: Vec::new(),
            saved_streams: Vec::new(),
            bookmarks: Vec::new(),
            volume_pct: 100.0,
            playback_speed: 1.0,
            theme_mode: "dark".to_string(),
            accent_preset: "vlc-orange".to_string(),
        }
    }
}

/// Strips ephemeral browser `blob:` URLs before saving to IndexedDB so reloaded
/// items remain visible in Recent history without attempting to load expired URLs.
#[allow(dead_code)]
pub fn sanitize_for_web_storage(mut state: PersistedAppState) -> PersistedAppState {
    for item in &mut state.library {
        if item
            .source_uri
            .as_deref()
            .is_some_and(|u| u.starts_with("blob:"))
        {
            item.source_uri = None;
        }
    }
    state
}

#[cfg(not(target_arch = "wasm32"))]
pub fn state_file_path() -> Option<std::path::PathBuf> {
    if cfg!(target_os = "windows") {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Some(
                std::path::PathBuf::from(appdata)
                    .join("BlitzPlay")
                    .join("state_v1.json"),
            );
        }
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            return Some(
                std::path::PathBuf::from(profile)
                    .join(".blitzplay")
                    .join("state_v1.json"),
            );
        }
        return None;
    }

    if cfg!(target_os = "macos") {
        if let Some(home) = std::env::var_os("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("BlitzPlay")
                    .join("state_v1.json"),
            );
        }
        return None;
    }

    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(
                std::path::PathBuf::from(xdg)
                    .join("blitzplay")
                    .join("state_v1.json"),
            );
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Some(
            std::path::PathBuf::from(home)
                .join(".config")
                .join("blitzplay")
                .join("state_v1.json"),
        );
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn load_native_state() -> Option<PersistedAppState> {
    let path = state_file_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<PersistedAppState>(&raw).ok()
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn save_native_state(snapshot: &PersistedAppState) {
    let Some(path) = state_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(snapshot) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(target_arch = "wasm32")]
mod web_idb {
    use super::*;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{IdbDatabase, IdbOpenDbRequest, IdbTransactionMode};

    const DB_NAME: &str = "blitzplay_state";
    const STORE_NAME: &str = "kv";
    const STATE_KEY: &str = "app_state_v1";

    async fn open_db() -> Result<IdbDatabase, String> {
        let win = web_sys::window().ok_or_else(|| "No window".to_string())?;
        let factory = win
            .indexed_db()
            .map_err(|_| "IndexedDB error".to_string())?
            .ok_or_else(|| "IndexedDB disabled".to_string())?;
        let open_req: IdbOpenDbRequest = factory
            .open_with_u32(DB_NAME, 1)
            .map_err(|_| "Failed to open IndexedDB".to_string())?;

        let on_upgrade = Closure::once(move |evt: web_sys::Event| {
            if let Some(target) = evt.target() {
                if let Ok(req) = target.dyn_into::<IdbOpenDbRequest>() {
                    if let Ok(res) = req.result() {
                        if let Ok(db) = res.dyn_into::<IdbDatabase>() {
                            if !db.object_store_names().contains(STORE_NAME) {
                                let _ = db.create_object_store(STORE_NAME);
                            }
                        }
                    }
                }
            }
        });
        open_req.set_onupgradeneeded(Some(on_upgrade.as_ref().unchecked_ref()));

        let promise = js_sys::Promise::new(&mut |resolve, reject| {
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
        let db_val = JsFuture::from(promise)
            .await
            .map_err(|_| "IndexedDB open rejected".to_string())?;
        on_upgrade.forget();
        db_val
            .dyn_into::<IdbDatabase>()
            .map_err(|_| "Invalid IDBDatabase".to_string())
    }

    pub async fn load_web_state() -> Option<PersistedAppState> {
        let db = open_db().await.ok()?;
        let tx = db
            .transaction_with_str_and_mode(STORE_NAME, IdbTransactionMode::Readonly)
            .ok()?;
        let store = tx.object_store(STORE_NAME).ok()?;
        let get_req = store.get(&JsValue::from_str(STATE_KEY)).ok()?;

        let promise = js_sys::Promise::new(&mut |resolve, reject| {
            let req_ok = get_req.clone();
            let on_ok = Closure::once(move |_evt: web_sys::Event| {
                let res = req_ok.result().unwrap_or(JsValue::UNDEFINED);
                let _ = resolve.call1(&JsValue::NULL, &res);
            });
            let on_err = Closure::once(move |_evt: web_sys::Event| {
                let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("IDB get failed"));
            });
            get_req.set_onsuccess(Some(on_ok.as_ref().unchecked_ref()));
            get_req.set_onerror(Some(on_err.as_ref().unchecked_ref()));
            on_ok.forget();
            on_err.forget();
        });
        let val = JsFuture::from(promise).await.ok()?;
        db.close();
        let json = val.as_string()?;
        serde_json::from_str::<PersistedAppState>(&json).ok()
    }

    pub async fn save_web_state(snapshot: PersistedAppState) {
        let cleaned = sanitize_for_web_storage(snapshot);
        let Ok(json) = serde_json::to_string(&cleaned) else {
            return;
        };
        let Ok(db) = open_db().await else {
            return;
        };
        let Ok(tx) = db.transaction_with_str_and_mode(STORE_NAME, IdbTransactionMode::Readwrite)
        else {
            db.close();
            return;
        };
        let Ok(store) = tx.object_store(STORE_NAME) else {
            db.close();
            return;
        };
        let Ok(put_req) =
            store.put_with_key(&JsValue::from_str(&json), &JsValue::from_str(STATE_KEY))
        else {
            db.close();
            return;
        };
        let promise = js_sys::Promise::new(&mut |resolve, reject| {
            let on_ok = Closure::once(move |_evt: web_sys::Event| {
                let _ = resolve.call1(&JsValue::NULL, &JsValue::TRUE);
            });
            let on_err = Closure::once(move |_evt: web_sys::Event| {
                let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("IDB put failed"));
            });
            put_req.set_onsuccess(Some(on_ok.as_ref().unchecked_ref()));
            put_req.set_onerror(Some(on_err.as_ref().unchecked_ref()));
            on_ok.forget();
            on_err.forget();
        });
        let _ = JsFuture::from(promise).await;
        db.close();
    }
}

#[cfg(target_arch = "wasm32")]
pub use web_idb::{load_web_state, save_web_state};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::MediaKind;

    #[test]
    fn persisted_state_roundtrips_json_and_sanitizes_blob_urls_for_web() {
        let sample = PersistedAppState {
            version: PERSISTED_SCHEMA_VERSION,
            library: vec![
                MediaItem {
                    id: "yt-1".to_string(),
                    title: "Peru 8K HDR".to_string(),
                    subtitle: "YouTube".to_string(),
                    artist_or_studio: "YouTube".to_string(),
                    codec: "Direct Stream".to_string(),
                    duration_secs: 320,
                    resume_pct: 45.0,
                    watched: false,
                    kind: MediaKind::Video,
                    resolution: "8K".to_string(),
                    source_uri: Some("https://www.youtube.com/watch?v=abc12345".to_string()),
                    last_played_at: 1_766_700_000,
                    thumbnail_url: None,
                },
                MediaItem {
                    id: "blob-1".to_string(),
                    title: "local_clip.mp4".to_string(),
                    subtitle: "Browser Local File".to_string(),
                    artist_or_studio: "Browser Local".to_string(),
                    codec: "Browser HTML5".to_string(),
                    duration_secs: 180,
                    resume_pct: 20.0,
                    watched: false,
                    kind: MediaKind::Video,
                    resolution: "HTML5".to_string(),
                    source_uri: Some("blob:https://example.org/temp-123".to_string()),
                    last_played_at: 1_766_700_100,
                    thumbnail_url: None,
                },
            ],
            playlists: vec![PlaylistEntry {
                id: "fav".to_string(),
                name: "Favorites".to_string(),
                description: "Top picks".to_string(),
                item_ids: vec!["yt-1".to_string()],
            }],
            saved_streams: vec![SavedStream {
                id: "s-1".to_string(),
                name: "News Live".to_string(),
                url: "https://example.org/live.m3u8".to_string(),
                group: "IPTV".to_string(),
            }],
            bookmarks: vec![BookmarkItem {
                label: "Intro".to_string(),
                time_secs: 42,
            }],
            volume_pct: 85.0,
            playback_speed: 1.25,
            theme_mode: "dark".to_string(),
            accent_preset: "cyan".to_string(),
        };

        let json = serde_json::to_string(&sample).expect("serialize");
        let parsed: PersistedAppState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, sample);

        let cleaned = sanitize_for_web_storage(parsed);
        assert!(cleaned.library[0].source_uri.is_some());
        assert!(cleaned.library[1].source_uri.is_none());
        assert_eq!(cleaned.library[1].last_played_at, 1_766_700_100);
    }
}
