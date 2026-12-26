//! In-app BlitzPlay player updater — checks GitHub Releases (`v*` semver releases
//! and rolling `nightly` builds), surfaces an "Update Player" prompt in the UI,
//! streams live download progress, remembers installed releases so updates don't
//! re-prompt after restarting, and launches the OS installer in one click.

use serde::Deserialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/iamAhsanMalik/BlitzPlay/releases?per_page=5";
pub const RELEASES_PAGE_URL: &str = "https://github.com/iamAhsanMalik/BlitzPlay/releases";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateInfo {
    pub version_label: String,
    pub tag_name: String,
    pub release_url: String,
    pub download_url: String,
    pub asset_name: String,
    pub remote_updated_at: String,
    pub asset_size_bytes: u64,
}

impl UpdateInfo {
    pub fn release_marker(&self) -> String {
        format!("{}|{}", self.tag_name, self.remote_updated_at)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateDownloadProgress {
    #[allow(dead_code)]
    pub label: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum UpdateCheckState {
    #[default]
    Idle,
    Checking,
    Available(UpdateInfo),
    Downloading(UpdateDownloadProgress),
    ReadyToInstall(String),
    UpToDate,
    Error(String),
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    size: u64,
}

/// Parses a `major.minor.patch` semver tuple from strings like `"v0.2.0"` or `"0.1.0-alpha.1"`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` when `remote_tag` represents a strictly newer semver than `current_version`.
pub fn is_newer_semver(current_version: &str, remote_tag: &str) -> bool {
    match (parse_semver(current_version), parse_semver(remote_tag)) {
        (Some(cur), Some(rem)) => rem > cur,
        _ => false,
    }
}

/// Parses an ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`) into Unix epoch seconds.
pub fn parse_iso8601_utc(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if s.len() < 19 {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: i64 = s.get(5..7)?.parse().ok()?;
    let day: i64 = s.get(8..10)?.parse().ok()?;
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    let min: i64 = s.get(14..16)?.parse().ok()?;
    let sec: i64 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Howard Hinnant's civil-from-days inverse algorithm (days since 1970-01-01)
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_adj = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * m_adj + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total = days * 86_400 + hour * 3600 + min * 60 + sec;
    u64::try_from(total).ok()
}

/// Picks the best installer asset for the given target OS (`"windows"`, `"macos"`, `"linux"`, `"android"`).
fn pick_asset_for_os<'a>(assets: &'a [GhAsset], os: &str) -> Option<&'a GhAsset> {
    let patterns: &[&str] = match os {
        "windows" => &["setup.exe", ".exe", ".msi", "windows"],
        "macos" => &[".dmg", "macos"],
        "linux" => &[".appimage", ".deb", "linux"],
        "android" => &[".apk"],
        _ => &[],
    };
    for pat in patterns {
        if let Some(found) = assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().contains(pat))
        {
            return Some(found);
        }
    }
    None
}

fn current_target_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "android") {
        "android"
    } else {
        "web"
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn current_exe_mtime_secs() -> Option<u64> {
    let exe = std::env::current_exe().ok()?;
    let meta = std::fs::metadata(exe).ok()?;
    let modified = meta.modified().ok()?;
    modified
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

#[cfg(not(target_arch = "wasm32"))]
fn installed_release_marker_path() -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()?;
    Some(
        std::path::PathBuf::from(home)
            .join(".blitzplay")
            .join("installed_release.txt"),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn read_installed_release_marker() -> Option<String> {
    let path = installed_release_marker_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_installed_release_marker(info: &UpdateInfo) {
    if let Some(path) = installed_release_marker_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, info.release_marker());
    }
}

/// Parses the GitHub Releases JSON array and returns `Some(UpdateInfo)` if an update is available.
pub fn parse_releases_json(
    json: &str,
    current_version: &str,
    local_exe_mtime_secs: Option<u64>,
    installed_marker: Option<&str>,
    os: &str,
) -> Result<Option<UpdateInfo>, String> {
    let releases: Vec<GhRelease> =
        serde_json::from_str(json).map_err(|e| format!("Invalid release feed: {e}"))?;

    // 1. Prefer any non-draft stable release with a higher semver than CURRENT_VERSION.
    for rel in releases.iter().filter(|r| !r.draft && !r.prerelease) {
        if is_newer_semver(current_version, &rel.tag_name) {
            let info = build_update_info(rel, os);
            if installed_marker == Some(info.release_marker().as_str()) {
                continue;
            }
            return Ok(Some(info));
        }
    }

    // 2. Also detect newer rolling `nightly` builds when local exe mtime is older by > 30 min
    // (30 min tolerance avoids re-prompting right after installing a CI build whose exe mtime
    // was recorded during compile before NSIS packaging & upload finished).
    if let Some(local_ts) = local_exe_mtime_secs {
        for rel in releases.iter().filter(|r| !r.draft) {
            let info = build_update_info(rel, os);
            if installed_marker == Some(info.release_marker().as_str()) {
                continue;
            }
            let asset = pick_asset_for_os(&rel.assets, os);
            let remote_ts = asset
                .and_then(|a| a.updated_at.as_deref())
                .or(rel.published_at.as_deref())
                .and_then(parse_iso8601_utc);
            if let Some(rts) = remote_ts {
                if rts > local_ts.saturating_add(1800) {
                    return Ok(Some(info));
                }
            }
        }
    }

    Ok(None)
}

fn build_update_info(rel: &GhRelease, os: &str) -> UpdateInfo {
    let release_url = if rel.html_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_string()
    } else {
        rel.html_url.clone()
    };
    let (download_url, asset_name, remote_updated_at, asset_size_bytes) =
        match pick_asset_for_os(&rel.assets, os) {
            Some(a) => (
                a.browser_download_url.clone(),
                a.name.clone(),
                a.updated_at
                    .clone()
                    .or_else(|| rel.published_at.clone())
                    .unwrap_or_default(),
                a.size,
            ),
            None => (
                release_url.clone(),
                String::new(),
                rel.published_at.clone().unwrap_or_default(),
                0,
            ),
        };
    let version_label = rel
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&rel.tag_name)
        .to_string();
    UpdateInfo {
        version_label,
        tag_name: rel.tag_name.clone(),
        release_url,
        download_url,
        asset_name,
        remote_updated_at,
        asset_size_bytes,
    }
}

/// Checks GitHub Releases for a newer BlitzPlay player build (blocking on native, async on web).
#[cfg(not(target_arch = "wasm32"))]
pub fn check_for_update_blocking() -> Result<Option<UpdateInfo>, String> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fsSL",
        "--max-time",
        "10",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        &format!("User-Agent: BlitzPlay/{CURRENT_VERSION}"),
        RELEASES_API_URL,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Could not reach GitHub Releases: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Update check failed".to_string()
        } else {
            stderr
        });
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let marker = read_installed_release_marker();
    parse_releases_json(
        &body,
        CURRENT_VERSION,
        current_exe_mtime_secs(),
        marker.as_deref(),
        current_target_os(),
    )
}

/// Downloads the OS installer to the user's Downloads folder with live byte progress,
/// persists the installed release marker, and launches the installer.
#[cfg(not(target_arch = "wasm32"))]
pub fn download_and_launch_update_with_progress(
    info: &UpdateInfo,
    on_progress: impl Fn(u64, u64, u8),
) -> Result<String, String> {
    if info.asset_name.is_empty() || info.download_url == info.release_url {
        open_target_in_os(&info.release_url)?;
        write_installed_release_marker(info);
        return Ok(format!("Opened {}", info.release_url));
    }

    let downloads_dir = crate::state::expand_tilde_path("~/Downloads");
    let _ = std::fs::create_dir_all(&downloads_dir);
    let dest = downloads_dir.join(&info.asset_name);
    let _ = std::fs::remove_file(&dest);

    let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fSL",
        "--max-time",
        "300",
        "-H",
        &format!("User-Agent: BlitzPlay/{CURRENT_VERSION}"),
        "-o",
        &dest.to_string_lossy(),
        &info.download_url,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let total = info.asset_size_bytes;
    let Ok(mut child) = cmd.spawn() else {
        open_target_in_os(&info.download_url)?;
        return Ok("Opened installer download in browser".to_string());
    };

    let status = loop {
        let downloaded = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
        let pct = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).clamp(0.0, 99.0) as u8
        } else {
            0
        };
        on_progress(downloaded, total, pct);

        match child.try_wait() {
            Ok(Some(st)) => break Ok(st),
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(200)),
            Err(e) => break Err(e),
        }
    };

    match status {
        Ok(st) if st.success() && dest.is_file() => {
            let final_len = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(total);
            on_progress(final_len, final_len.max(total), 100);
            write_installed_release_marker(info);
            let dest_str = dest.to_string_lossy().to_string();
            let _ = open_target_in_os(&dest_str);
            Ok(dest_str)
        }
        _ => {
            open_target_in_os(&info.download_url)?;
            Ok("Opened installer download in browser".to_string())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn open_target_in_os(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let res = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", target])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    };
    #[cfg(target_os = "macos")]
    let res = std::process::Command::new("open").arg(target).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let res = std::process::Command::new("xdg-open").arg(target).spawn();
    res.map(|_| ())
        .map_err(|e| format!("Could not open {target}: {e}"))
}

/// Checks GitHub Releases on Web/WASM using `fetch`.
#[cfg(target_arch = "wasm32")]
pub async fn check_for_update_web() -> Result<Option<UpdateInfo>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::Response;

    let win = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let resp_val = JsFuture::from(win.fetch_with_str(RELEASES_API_URL))
        .await
        .map_err(|_| "Could not reach GitHub Releases".to_string())?;
    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Invalid release response".to_string())?;
    if !resp.ok() {
        return Err(format!("GitHub Releases HTTP {}", resp.status()));
    }
    let text_val = JsFuture::from(
        resp.text()
            .map_err(|_| "Failed to read release feed".to_string())?,
    )
    .await
    .map_err(|_| "Failed to decode release feed".to_string())?;
    let body = text_val
        .as_string()
        .ok_or_else(|| "Empty release feed".to_string())?;
    parse_releases_json(&body, CURRENT_VERSION, None, None, current_target_os())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_detects_newer_versions() {
        assert!(is_newer_semver("0.1.0", "v0.2.0"));
        assert!(is_newer_semver("0.1.0", "0.1.1"));
        assert!(is_newer_semver("0.1.0", "v1.0.0"));
        assert!(!is_newer_semver("0.1.0", "v0.1.0"));
        assert!(!is_newer_semver("0.2.0", "v0.1.9"));
        assert!(!is_newer_semver("0.1.0", "nightly"));
    }

    #[test]
    fn parses_stable_release_and_picks_windows_nsis_installer() {
        let json = r#"[
            {
                "tag_name": "v0.2.0",
                "name": "BlitzPlay v0.2.0",
                "html_url": "https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/v0.2.0",
                "draft": false,
                "prerelease": false,
                "published_at": "2026-12-26T10:00:00Z",
                "assets": [
                    {
                        "name": "blitzplay_0.2.0_x64.msi",
                        "browser_download_url": "https://example.com/blitzplay_0.2.0_x64.msi",
                        "size": 60000000
                    },
                    {
                        "name": "blitzplay_0.2.0_x64-setup.exe",
                        "browser_download_url": "https://example.com/blitzplay_0.2.0_x64-setup.exe",
                        "size": 58000000
                    },
                    {
                        "name": "blitzplay_0.2.0_amd64.AppImage",
                        "browser_download_url": "https://example.com/blitzplay_0.2.0_amd64.AppImage",
                        "size": 55000000
                    }
                ]
            }
        ]"#;
        let win = parse_releases_json(json, "0.1.0", None, None, "windows")
            .unwrap()
            .expect("should find v0.2.0 update");
        assert_eq!(win.asset_name, "blitzplay_0.2.0_x64-setup.exe");
        assert_eq!(win.tag_name, "v0.2.0");
        assert_eq!(win.asset_size_bytes, 58_000_000);

        let linux = parse_releases_json(json, "0.1.0", None, None, "linux")
            .unwrap()
            .expect("should find linux update");
        assert_eq!(linux.asset_name, "blitzplay_0.2.0_amd64.AppImage");
    }

    #[test]
    fn detects_newer_nightly_build_and_skips_installed_marker() {
        let json = r#"[
            {
                "tag_name": "nightly",
                "name": "BlitzPlay Latest Build (#42)",
                "html_url": "https://github.com/iamAhsanMalik/BlitzPlay/releases/tag/nightly",
                "draft": false,
                "prerelease": true,
                "published_at": "2026-12-26T12:00:00Z",
                "assets": [
                    {
                        "name": "blitzplay_0.1.0_x64-setup.exe",
                        "browser_download_url": "https://example.com/setup.exe",
                        "updated_at": "2026-12-26T12:05:00Z",
                        "size": 57000000
                    }
                ]
            }
        ]"#;
        let older_exe = parse_iso8601_utc("2026-12-25T12:00:00Z");
        let recent_ci_exe = parse_iso8601_utc("2026-12-26T11:50:00Z");
        let found = parse_releases_json(json, "0.1.0", older_exe, None, "windows")
            .unwrap()
            .expect("older exe should detect update");
        assert_eq!(found.release_marker(), "nightly|2026-12-26T12:05:00Z");
        // Same release already installed -> must NOT re-prompt
        assert!(parse_releases_json(
            json,
            "0.1.0",
            older_exe,
            Some(&found.release_marker()),
            "windows"
        )
        .unwrap()
        .is_none());
        // Fresh CI build within 30 min -> must NOT re-prompt
        assert!(
            parse_releases_json(json, "0.1.0", recent_ci_exe, None, "windows")
                .unwrap()
                .is_none()
        );
    }
}
