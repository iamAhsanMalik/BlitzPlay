use crate::state::{
    current_epoch_secs, play_item_at, use_player_state, MediaItem, MediaKind, SavedStream,
};
use dioxus::prelude::*;
use dioxus_blitzplay::PlayerContext;
use dioxus_components::badge::{Badge, BadgeVariant};
use dioxus_icons::lucide::{Globe, ListPlus, Play, Plus, Radio, Trash2};

fn is_live_stream_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.contains("/live/")
        || lower.contains(".m3u8")
        || lower.contains(".mpd")
        || lower.starts_with("rtsp://")
        || lower.starts_with("rtmp://")
}

fn derive_stream_name(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    if crate::web_media::is_youtube_url(trimmed) {
        return if lower.contains("/live/") {
            "YouTube Live".to_string()
        } else {
            "YouTube Video".to_string()
        };
    }
    let host_or_tail = trimmed
        .rsplit('/')
        .find(|s| !s.is_empty() && !s.starts_with("http"))
        .unwrap_or(trimmed);
    let clean = host_or_tail.split('?').next().unwrap_or(host_or_tail);
    if clean.is_empty() || clean.eq_ignore_ascii_case("watch") {
        "Network Stream".to_string()
    } else {
        clean.to_string()
    }
}

fn parse_m3u_entries(raw: &str, start_id: usize) -> Vec<SavedStream> {
    let mut out = Vec::new();
    let mut pending_name: Option<String> = None;
    let mut pending_group = "IPTV".to_string();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("#EXTINF:") {
            if let Some(group_pos) = rest.find("group-title=\"") {
                let after = &rest[group_pos + "group-title=\"".len()..];
                if let Some(end) = after.find('"') {
                    let g = after[..end].trim();
                    if !g.is_empty() {
                        pending_group = g.to_string();
                    }
                }
            }
            if let Some((_, title)) = rest.rsplit_once(',') {
                let t = title.trim();
                if !t.is_empty() {
                    pending_name = Some(t.to_string());
                }
            }
        } else if !trimmed.starts_with('#')
            && (trimmed.starts_with("http://")
                || trimmed.starts_with("https://")
                || trimmed.starts_with("rtsp://")
                || trimmed.starts_with("rtmp://"))
        {
            let idx = start_id + out.len() + 1;
            let name = pending_name
                .take()
                .unwrap_or_else(|| derive_stream_name(trimmed));
            out.push(SavedStream {
                id: format!("stream-{idx}"),
                name,
                url: trimmed.to_string(),
                group: pending_group.clone(),
            });
            pending_group = "IPTV".to_string();
        }
    }
    out
}

#[component]
pub fn LiveTvView() -> Element {
    let mut state = use_player_state();
    let engine = try_use_context::<PlayerContext>();

    let mut stream_url = use_signal(String::new);
    let mut stream_name = use_signal(String::new);
    let mut m3u_text = use_signal(String::new);
    let mut show_m3u_import = use_signal(|| false);
    let mut saved_streams = state.saved_streams;

    let mut play_url = move |url: String, label: Option<String>| {
        let trimmed = url.trim().to_string();
        if trimmed.is_empty() {
            state.show_osd("Network", "Enter a valid stream URL first");
            return;
        }
        let custom_label = label.filter(|s| !s.trim().is_empty());
        let has_custom_label = custom_label.is_some();
        let title = custom_label.unwrap_or_else(|| derive_stream_name(&trimmed));
        let is_yt = crate::web_media::is_youtube_url(&trimmed);
        let badge = if is_live_stream_url(&trimmed) {
            "LIVE"
        } else if is_yt {
            "HD"
        } else {
            "STREAM"
        };
        let (idx, item_id) = {
            let mut lib = state.library.write();
            if let Some(existing) = lib
                .iter()
                .position(|i| i.source_uri.as_deref() == Some(trimmed.as_str()))
            {
                (existing, lib[existing].id.clone())
            } else {
                let id = format!("stream-item-{}", lib.len() + 1);
                lib.push(MediaItem {
                    id: id.clone(),
                    title: title.clone(),
                    subtitle: if is_yt {
                        "YouTube".to_string()
                    } else {
                        "Network Stream".to_string()
                    },
                    artist_or_studio: if is_yt {
                        "YouTube".to_string()
                    } else {
                        "Network".to_string()
                    },
                    codec: if is_yt {
                        "YouTube".to_string()
                    } else {
                        "Stream".to_string()
                    },
                    duration_secs: 0,
                    resume_pct: 0.0,
                    watched: false,
                    kind: MediaKind::Video,
                    resolution: badge.to_string(),
                    source_uri: Some(trimmed.clone()),
                    last_played_at: current_epoch_secs(),
                    thumbnail_url: crate::web_media::youtube_thumbnail_url(&trimmed),
                });
                (lib.len() - 1, id)
            }
        };
        play_item_at(state, engine, idx, None);
        #[cfg(target_arch = "wasm32")]
        if is_yt && !has_custom_label {
            let url_for_meta = trimmed.clone();
            let id_for_meta = item_id.clone();
            spawn(async move {
                if let Some(real_title) = crate::web_media::fetch_youtube_title(&url_for_meta).await
                {
                    let mut lib = state.library.write();
                    if let Some(m) = lib.iter_mut().find(|x| x.id == id_for_meta) {
                        m.title = real_title;
                    }
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (has_custom_label, item_id);
        state.show_osd("Stream", format!("Opening {title}"));
    };

    let streams = saved_streams.read().clone();

    rsx! {
        div { class: "vlc-livetv-view", "data-testid": "live-tv-view",
            // Direct Network Stream Launcher
            section { class: "vlc-dl-composer",
                div { class: "vlc-dl-composer-head",
                    div {
                        h2 { class: "vlc-dl-heading", "Network Streams & IPTV" }
                        p { class: "vlc-dl-sub",
                            "Play direct HTTP/HTTPS, HLS (.m3u8), DASH (.mpd), RTSP, or YouTube URLs (Direct via yt-dlp on Desktop, Chromeless on Web) — or import your own M3U playlist."
                        }
                    }
                    button {
                        class: if (show_m3u_import)() { "vlc-seg-btn vlc-seg-btn-active" } else { "vlc-chip-btn" },
                        r#type: "button",
                        onclick: move |_| show_m3u_import.toggle(),
                        ListPlus { size: "13px" }
                        span { "Import M3U" }
                    }
                }

                div { class: "vlc-dl-input-row",
                    input {
                        class: "vlc-dl-url-input",
                        r#type: "url",
                        placeholder: "Paste stream URL (https://.../video.mp4, .m3u8, rtsp://, YouTube)...",
                        value: "{stream_url}",
                        onfocus: move |_| state.input_focused.set(true),
                        onblur: move |_| state.input_focused.set(false),
                        oninput: move |evt| stream_url.set(evt.value()),
                        onkeydown: move |evt| {
                            if evt.code() == Code::Enter {
                                evt.prevent_default();
                                play_url((stream_url)(), Some((stream_name)()));
                            }
                        },
                    }
                    input {
                        class: "vlc-dl-url-input",
                        style: "max-width: 210px;",
                        r#type: "text",
                        placeholder: "Optional label...",
                        value: "{stream_name}",
                        onfocus: move |_| state.input_focused.set(true),
                        onblur: move |_| state.input_focused.set(false),
                        oninput: move |evt| stream_name.set(evt.value()),
                    }
                    button {
                        class: "vlc-btn-accent",
                        r#type: "button",
                        onclick: move |_| play_url((stream_url)(), Some((stream_name)())),
                        Play { size: "14px" }
                        span { "Play" }
                    }
                    button {
                        class: "vlc-btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            let url = (stream_url)().trim().to_string();
                            if url.is_empty() {
                                state.show_osd("Network", "Paste a stream URL to save");
                                return;
                            }
                            let label = (stream_name)().trim().to_string();
                            let name = if label.is_empty() {
                                derive_stream_name(&url)
                            } else {
                                label
                            };
                            let id = format!("stream-{}", saved_streams.read().len() + 1);
                            saved_streams.write().insert(
                                0,
                                SavedStream {
                                    id,
                                    name: name.clone(),
                                    url,
                                    group: "Saved".to_string(),
                                },
                            );
                            stream_url.set(String::new());
                            stream_name.set(String::new());
                            state.show_osd("Saved", format!("Added {name} to streams"));
                        },
                        Plus { size: "14px" }
                        span { "Save" }
                    }
                }

                if (show_m3u_import)() {
                    div { style: "margin-top: 12px; display: flex; flex-direction: column; gap: 8px;",
                        textarea {
                            class: "vlc-dl-url-input",
                            style: "min-height: 92px; padding: 10px 12px; resize: vertical; font-family: var(--vlc-font-mono); font-size: 12px;",
                            placeholder: "#EXTM3U\n#EXTINF:-1 group-title=\"Live\",Channel Name\nhttps://example.com/stream.m3u8",
                            value: "{m3u_text}",
                            onfocus: move |_| state.input_focused.set(true),
                            onblur: move |_| state.input_focused.set(false),
                            oninput: move |evt| m3u_text.set(evt.value()),
                        }
                        div { style: "display: flex; justify-content: flex-end; gap: 8px;",
                            button {
                                class: "vlc-chip-btn",
                                r#type: "button",
                                onclick: move |_| {
                                    m3u_text.set(String::new());
                                    show_m3u_import.set(false);
                                },
                                "Cancel"
                            }
                            button {
                                class: "vlc-btn-accent",
                                r#type: "button",
                                onclick: move |_| {
                                    let existing = saved_streams.read().len();
                                    let parsed = parse_m3u_entries(&(m3u_text)(), existing);
                                    if parsed.is_empty() {
                                        state.show_osd("M3U", "No valid http/https/rtsp URLs found");
                                    } else {
                                        let count = parsed.len();
                                        saved_streams.write().extend(parsed);
                                        m3u_text.set(String::new());
                                        show_m3u_import.set(false);
                                        state.show_osd("M3U", format!("Imported {count} stream(s)"));
                                    }
                                },
                                "Import Channels"
                            }
                        }
                    }
                }
            }

            // Saved Streams & Imported IPTV Channels
            div { class: "vlc-lib-toolbar",
                div { style: "display: flex; align-items: center; gap: 8px;",
                    Radio { size: "15px" }
                    strong { "Saved Streams" }
                    Badge { variant: BadgeVariant::Secondary, "{streams.len()}" }
                }
                if !streams.is_empty() {
                    button {
                        class: "vlc-chip-btn",
                        r#type: "button",
                        onclick: move |_| {
                            saved_streams.write().clear();
                            state.show_osd("Network", "Saved streams cleared");
                        },
                        Trash2 { size: "13px" }
                        span { "Clear all" }
                    }
                }
            }

            if streams.is_empty() {
                div { class: "vlc-empty-banner",
                    Globe { size: "16px" }
                    span { "No saved streams yet. Paste a direct video/HLS/RTSP URL above to play or save, or import an M3U playlist." }
                }
            } else {
                div { class: "vlc-recent-list",
                    for (idx, st) in streams.into_iter().enumerate() {
                        {
                            let url_play = st.url.clone();
                            let name_play = st.name.clone();
                            rsx! {
                                div { key: "{st.id}", class: "vlc-recent-row",
                                    div { class: "vlc-recent-icon",
                                        Radio { size: "16px" }
                                    }
                                    div { class: "vlc-recent-meta",
                                        div { class: "vlc-recent-title", "{st.name}" }
                                        div { class: "vlc-recent-sub vlc-mono", "{st.group} · {st.url}" }
                                    }
                                    button {
                                        class: "vlc-btn-secondary",
                                        r#type: "button",
                                        onclick: move |_| play_url(url_play.clone(), Some(name_play.clone())),
                                        Play { size: "13px" }
                                        span { "Play" }
                                    }
                                    button {
                                        class: "vlc-icon-btn",
                                        r#type: "button",
                                        aria_label: "Remove stream",
                                        onclick: move |_| {
                                            let mut list = saved_streams.write();
                                            if idx < list.len() {
                                                list.remove(idx);
                                            }
                                        },
                                        Trash2 { size: "13px" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
