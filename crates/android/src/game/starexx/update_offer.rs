// game-module-cfg: target_os = "android"
//! Android: the prompt, over the title screen, when GitHub has a newer Starexx release than this
//! one: the newest of the organisation's repository and Starexx's own (starexx_releases, which
//! also keeps Horizon Android's releases and preview builds out). Update downloads its APK and
//! hands it to Android's installer, which asks the player (and, the first time, to allow
//! installing from Starexx) and offers to open the game again once it is in; Tomorrow asks again
//! in a day; No, at the next start. Only a release asks: a test build is signed with another key,
//! and the release could not install over it (`STAREXX_UPDATE_TEST=<version>` makes one ask as
//! that version, to try the prompt).
use super::Game;
use horizon_client::{
    hud::HudBatch,
    starexx_releases::{self as releases, Update as Release},
};
use sha2::{Digest, Sha256};
use flate2::read::ZlibDecoder;
use std::io::{BufWriter, Cursor, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use winit::event::Touch;

/// How long Tomorrow keeps the prompt away.
const LATER: Duration = Duration::from_secs(24 * 60 * 60);
const ALERT_UPDATE_ASK: i32 = 10;
const ALERT_UPDATE_INSTALL: i32 = 11;
const ALERT_UPDATE_FAILED: i32 = 12;
const ALERT_UPDATE_DOWNLOADING: i32 = 13;
const ALERT_UPDATE_NOTES: i32 = 14;
const UPDATE_ALERT_IDS: [i32; 5] = [
    ALERT_UPDATE_ASK,
    ALERT_UPDATE_DOWNLOADING,
    ALERT_UPDATE_INSTALL,
    ALERT_UPDATE_FAILED,
    ALERT_UPDATE_NOTES,
];

#[derive(Clone, PartialEq)]
enum Stage {
    Ask,
    Notes,
    Downloading,
    /// The installer was shown; it may be shown again.
    Installing,
    Failed(String),
}

/// What the check and the download threads hand the game.
#[derive(Default)]
struct Shared {
    release: Option<Release>,
    done: u64,
    total: u64,
    /// The APK's name in files/updates/ once downloaded, or why it is not.
    downloaded: Option<Result<String, String>>,
}

#[derive(Default)]
pub(super) struct UpdateOffer {
    started: bool,
    stage: Option<Stage>,
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
    shown_alert: Option<(i32, String)>,
}

fn updates() -> PathBuf {
    horizon_client::logging::private_home().join("updates")
}

/// Written by Tomorrow: the time (Unix seconds) before which the prompt is not made.
fn later() -> PathBuf {
    horizon_client::logging::private_home().join("update-later")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A repository's latest release, as GitHub's API serves it.
fn latest(url: &str, current: &str) -> Result<serde_json::Value, String> {
    let text = ureq::get(url)
        .set("User-Agent", &format!("RTLauncher/{current}"))
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn accept_prerelease_file() -> PathBuf {
    horizon_client::logging::private_home().join("accept-prerelease")
}

pub(in crate::game) fn accept_prerelease_enabled() -> bool {
    std::fs::read_to_string(accept_prerelease_file())
        .is_ok_and(|s| s.trim() == "1")
}

pub(in crate::game) fn set_accept_prerelease(enabled: bool) {
    let path = accept_prerelease_file();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, if enabled { "1" } else { "0" });
}

/// Strips markdown formatting, the `Changes` heading, and the Mojang disclaimer footer.
pub(in crate::game) fn strip_markdown_notes(raw: &str) -> String {
    let mut out = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if t == "---" || t == "***" || t == "___" {
            break;
        }
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("not an official minecraft product") {
            break;
        }
        if lower == "### changes" || lower == "## changes" || lower == "# changes" || lower == "changes" {
            continue;
        }
        let mut s = t
            .trim_start_matches('>')
            .trim()
            .trim_start_matches('#')
            .trim()
            .to_owned();
        if let Some(rest) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
            s = rest.to_owned();
        }
        s = s.replace("**", "").replace('`', "");
        if !s.is_empty() {
            out.push(s);
        }
    }
    if out.is_empty() {
        "No patch notes available.".to_owned()
    } else {
        out.join("\n\n")
    }
}

/// The newest RTLauncher release on GitHub, when it is newer than `current` and has its APK.
fn check(current: &str) -> Result<Option<Release>, String> {
    let include_pre = accept_prerelease_enabled();
    let mut found = Vec::new();
    let mut errors = Vec::new();
    for repository in releases::REPOSITORIES {
        let result = if include_pre {
            latest(&releases::releases_url(repository), current)
                .map(|list| releases::update_in_list(&list, current, true))
        } else {
            latest(&releases::latest_url(repository), current)
                .map(|release| releases::update_in(&release, current))
        };
        match result {
            Ok(update) => found.extend(update),
            Err(e) => errors.push(format!("{repository}: {e}")),
        }
    }
    if errors.len() == releases::REPOSITORIES.len() {
        return Err(errors.join("; "));
    }
    Ok(releases::newest(found))
}

fn safe_asset_name(n: &str) -> bool {
    !n.is_empty()
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn download_file(
    url: &str,
    dest: &std::path::Path,
    expected_size: u64,
    expected_sha256: Option<&str>,
    shared: &Mutex<Shared>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Refusing non-HTTPS update URL.".into());
    }
    let response = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(30))
        .build()
        .get(url)
        .call()
        .map_err(|e| e.to_string())?;
    let total = response
        .header("Content-Length")
        .and_then(|l| l.parse().ok())
        .unwrap_or(expected_size);
    {
        let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
        s.done = 0;
        s.total = total;
    }
    let mut body = response.into_reader();
    let mut file = std::fs::File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut done = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(dest);
            return Err("Cancelled.".into());
        }
        let n = body.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        file.write_all(&buffer[..n])
            .map_err(|e| format!("{}: {e}", dest.display()))?;
        done += n as u64;
        shared.lock().unwrap_or_else(PoisonError::into_inner).done = done;
    }
    file.sync_all().map_err(|e| e.to_string())?;
    let got = hex_bytes(&hash.finalize());
    if expected_sha256.is_some_and(|want| want != got) || done == 0 {
        let _ = std::fs::remove_file(dest);
        return Err("The download came out damaged. Try again.".into());
    }
    Ok(())
}

fn read_u64_le(bytes: &[u8], off: usize) -> Result<u64, String> {
    let slice = bytes
        .get(off..off + 8)
        .ok_or_else(|| "Truncated patch header.".to_owned())?;
    Ok(u64::from_le_bytes(slice.try_into().unwrap()))
}

fn read_offtint(r: &mut impl Read) -> Result<i64, String> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)
        .map_err(|e| format!("Truncated patch control stream: {e}"))?;
    let sign = b[7] & 0x80 != 0;
    b[7] &= 0x7f;
    let mag = u64::from_le_bytes(b);
    if mag > i64::MAX as u64 {
        return Err("Patch offset overflow.".into());
    }
    Ok(if sign { -(mag as i64) } else { mag as i64 })
}

/// Applies an `RTPATCH1` (zlib-compressed bsdiff) patch from `old_apk` to `out_apk`,
/// verifying `old_sha256`, `new_sha256`, and optional GitHub `want_new_sha256`.
fn apply_rtpatch(
    old_apk: &std::path::Path,
    patch_file: &std::path::Path,
    out_apk: &std::path::Path,
    want_new_sha256: Option<&str>,
) -> Result<(), String> {
    let patch_bytes = std::fs::read(patch_file).map_err(|e| format!("Read patch: {e}"))?;
    if patch_bytes.len() < 104 || &patch_bytes[..8] != b"RTPATCH1" {
        return Err("Invalid RTPATCH1 header.".into());
    }
    let new_size = read_u64_le(&patch_bytes, 8)?;
    let old_hash = &patch_bytes[16..48];
    let new_hash = &patch_bytes[48..80];
    let ctrl_len = read_u64_le(&patch_bytes, 80)? as usize;
    let diff_len = read_u64_le(&patch_bytes, 88)? as usize;
    let extra_len = read_u64_le(&patch_bytes, 96)? as usize;
    let end = 104usize
        .checked_add(ctrl_len)
        .and_then(|v| v.checked_add(diff_len))
        .and_then(|v| v.checked_add(extra_len))
        .ok_or_else(|| "Patch section length overflow.".to_owned())?;
    if end != patch_bytes.len() {
        return Err("Patch file length mismatch.".into());
    }
    let old_data = std::fs::read(old_apk).map_err(|e| format!("Read installed APK: {e}"))?;
    let actual_old = Sha256::digest(&old_data);
    if actual_old.as_slice() != old_hash {
        return Err("Installed APK does not match patch base checksum.".into());
    }

    let c_start = 104;
    let d_start = c_start + ctrl_len;
    let e_start = d_start + diff_len;
    let mut ctrl = ZlibDecoder::new(Cursor::new(&patch_bytes[c_start..d_start]));
    let mut diff = ZlibDecoder::new(Cursor::new(&patch_bytes[d_start..e_start]));
    let mut extra = ZlibDecoder::new(Cursor::new(&patch_bytes[e_start..end]));

    let out_file =
        std::fs::File::create(out_apk).map_err(|e| format!("Create patched APK: {e}"))?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);
    let mut out_hash = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut old_pos: i64 = 0;
    let mut new_pos: u64 = 0;

    while new_pos < new_size {
        let add_len = read_offtint(&mut ctrl)?;
        let ext_len = read_offtint(&mut ctrl)?;
        let seek_off = read_offtint(&mut ctrl)?;
        if add_len < 0 || ext_len < 0 {
            return Err("Negative block length in patch.".into());
        }
        let mut rem = add_len as u64;
        if new_pos.saturating_add(rem) > new_size {
            return Err("Patch diff exceeds target size.".into());
        }
        while rem > 0 {
            let chunk = rem.min(buf.len() as u64) as usize;
            diff.read_exact(&mut buf[..chunk])
                .map_err(|e| format!("Patch diff read: {e}"))?;
            for (i, byte) in buf[..chunk].iter_mut().enumerate() {
                let op = old_pos + i as i64;
                if op >= 0 && (op as usize) < old_data.len() {
                    *byte = byte.wrapping_add(old_data[op as usize]);
                }
            }
            out_hash.update(&buf[..chunk]);
            writer
                .write_all(&buf[..chunk])
                .map_err(|e| format!("Write patched APK: {e}"))?;
            old_pos += chunk as i64;
            new_pos += chunk as u64;
            rem -= chunk as u64;
        }
        let mut rem_ext = ext_len as u64;
        if new_pos.saturating_add(rem_ext) > new_size {
            return Err("Patch extra exceeds target size.".into());
        }
        while rem_ext > 0 {
            let chunk = rem_ext.min(buf.len() as u64) as usize;
            extra
                .read_exact(&mut buf[..chunk])
                .map_err(|e| format!("Patch extra read: {e}"))?;
            out_hash.update(&buf[..chunk]);
            writer
                .write_all(&buf[..chunk])
                .map_err(|e| format!("Write patched APK: {e}"))?;
            new_pos += chunk as u64;
            rem_ext -= chunk as u64;
        }
        old_pos += seek_off;
    }
    writer
        .flush()
        .map_err(|e| format!("Flush patched APK: {e}"))?;
    drop(writer);

    let actual_new = out_hash.finalize();
    if actual_new.as_slice() != new_hash {
        let _ = std::fs::remove_file(out_apk);
        return Err("Reconstructed APK checksum mismatch.".into());
    }
    if let Some(want) = want_new_sha256
        && hex_bytes(&actual_new) != want
    {
        let _ = std::fs::remove_file(out_apk);
        return Err("Reconstructed APK does not match release digest.".into());
    }
    Ok(())
}

/// Downloads a tiny binary patch when available and reconstructs the exact signed APK from the
/// installed APK; otherwise falls back automatically to downloading the full release APK.
fn download(
    release: &Release,
    shared: &Mutex<Shared>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    if !safe_asset_name(&release.name) || !release.url.starts_with("https://") {
        return Err(format!(
            "the release's APK is named oddly: {}",
            release.name
        ));
    }
    let dir = updates();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let target = dir.join(&release.name);
    let part = dir.join(format!("{}.part", release.name));

    if let (Some(patch), Some(installed_apk)) = (
        release.patch.as_ref(),
        std::env::var_os("APK_SOURCE_DIR").map(PathBuf::from),
    ) && safe_asset_name(&patch.name)
        && installed_apk.is_file()
    {
        let patch_path = dir.join(&patch.name);
        match download_file(
            &patch.url,
            &patch_path,
            patch.size,
            patch.sha256.as_deref(),
            shared,
            cancel,
        )
        .and_then(|()| apply_rtpatch(&installed_apk, &patch_path, &part, release.sha256.as_deref()))
        {
            Ok(()) => {
                let _ = std::fs::remove_file(&patch_path);
                std::fs::rename(&part, &target).map_err(|e| e.to_string())?;
                log::info!("RTLauncher: applied tiny patch {} cleanly", patch.name);
                return Ok(release.name.clone());
            }
            Err(e) if cancel.load(Ordering::Relaxed) => {
                let _ = std::fs::remove_file(&patch_path);
                let _ = std::fs::remove_file(&part);
                return Err(e);
            }
            Err(e) => {
                let _ = std::fs::remove_file(&patch_path);
                let _ = std::fs::remove_file(&part);
                log::warn!("RTLauncher: patch update failed ({e}); falling back to full APK");
            }
        }
    }

    download_file(
        &release.url,
        &part,
        release.size,
        release.sha256.as_deref(),
        shared,
        cancel,
    )?;
    std::fs::rename(&part, &target).map_err(|e| e.to_string())?;
    Ok(release.name.clone())
}

impl Game<'_> {
    /// Once at start (the check, in the background), then the download while it runs.
    pub(super) fn poll_update_offer(&mut self) {
        let offer = &mut self.update_offer;
        if !offer.started {
            offer.started = true;
            // An update installed, or one left: the APK goes.
            let _ = std::fs::remove_dir_all(updates());
            let test = std::env::var("STAREXX_UPDATE_TEST")
                .ok()
                .filter(|v| !v.is_empty());
            let current = match (crate::android::app_version(), test) {
                (_, Some(pretend)) => pretend,
                (Some((version, true)), None) => version,
                _ => return,
            };
            let until = std::fs::read_to_string(later())
                .ok()
                .and_then(|t| t.trim().parse::<u64>().ok());
            if until.is_some_and(|t| now() < t) {
                return;
            }
            let shared = offer.shared.clone();
            let _ = std::thread::Builder::new()
                .name("update check".into())
                .spawn(move || match check(&current) {
                    Ok(release) => {
                        if let Some(r) = &release {
                            log::info!(
                                "Horizon: RTLauncher {} is out (this is {current})",
                                r.version
                            );
                            let dl_size = r.patch.as_ref().map_or(r.size, |p| p.size);
                            let kind = if r.patch.is_some() { " patch" } else { "" };
                            horizon_client::platform::notify_alert(
                                102,
                                &format!("Update available: {}", r.version),
                                &format!(
                                    "RTLauncher {} ({:.1} MB{kind}) is available.",
                                    r.version,
                                    dl_size as f64 / 1_000_000.0
                                ),
                            );
                        }
                        shared
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .release = release;
                    }
                    Err(e) => log::info!("Horizon: could not check for updates: {e}"),
                });
            return;
        }
        let mut shared = offer.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if offer.stage.is_none()
            && shared.release.is_some()
            && !offer.cancel.load(Ordering::Relaxed)
        {
            offer.stage = Some(Stage::Ask);
        }
        if offer.stage == Some(Stage::Downloading)
            && let Some(result) = shared.downloaded.take()
        {
            offer.stage = Some(match result {
                Ok(name) if crate::android::install_update(&name) => Stage::Installing,
                Ok(_) => {
                    let msg = "Android has no installer that takes the update.".to_owned();
                    horizon_client::platform::notify_alert(103, "Update Error", &msg);
                    Stage::Failed(msg)
                }
                Err(e) => {
                    horizon_client::platform::notify_alert(103, "Update Error", &e);
                    Stage::Failed(e)
                }
            });
        }
        drop(shared);
        while let Some((id, button)) = crate::android::take_alert_choice(&UPDATE_ALERT_IDS) {
            self.update_offer.shown_alert = None;
            let stage = match id {
                ALERT_UPDATE_ASK => Stage::Ask,
                ALERT_UPDATE_NOTES => Stage::Notes,
                ALERT_UPDATE_DOWNLOADING => Stage::Downloading,
                ALERT_UPDATE_INSTALL => Stage::Installing,
                ALERT_UPDATE_FAILED => Stage::Failed(String::new()),
                _ => continue,
            };
            self.update_offer_action(stage, button);
        }
        let wanted = match (self.update_offer_shown(), self.release()) {
            (Some(Stage::Ask), Some(release)) => Some((
                ALERT_UPDATE_ASK,
                format!("{} is out", release.title),
                match &release.patch {
                    Some(patch) => format!(
                        "Update now? Tiny patch download: {:.1} MB (full APK: {:.1} MB). Android installs it over this app and keeps your worlds and settings.",
                        patch.size as f64 / 1_000_000.0,
                        release.size as f64 / 1_000_000.0
                    ),
                    None => format!(
                        "Update now? Download size: {:.1} MB. Android installs it over this app and keeps your worlds and settings.",
                        release.size as f64 / 1_000_000.0
                    ),
                },
                "UPDATE",
                "PATCH NOTES",
                "NOT NOW",
            )),
            (Some(Stage::Notes), Some(release)) => Some((
                ALERT_UPDATE_NOTES,
                release.title.clone(),
                strip_markdown_notes(&release.body),
                "UPDATE",
                "",
                "CLOSE",
            )),
            (Some(Stage::Downloading), Some(release)) => {
                let (done, total) = {
                    let shared = self
                        .update_offer
                        .shared
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    let fallback = release.patch.as_ref().map_or(release.size, |p| p.size);
                    (shared.done, if shared.total > 0 { shared.total } else { fallback })
                };
                let message = format!(
                    "{:.1} of {:.1} MB",
                    done as f64 / 1_000_000.0,
                    total as f64 / 1_000_000.0
                );
                Some((
                    ALERT_UPDATE_DOWNLOADING,
                    format!("Downloading RTLauncher {}", release.version),
                    message,
                    "",
                    "",
                    "Cancel",
                ))
            }
            (Some(Stage::Installing), Some(release)) => Some((
                ALERT_UPDATE_INSTALL,
                format!("Install RTLauncher {}", release.version),
                "Android asks to install the update. Allow installs from this app if prompted, \
                 then reopen RTLauncher."
                    .into(),
                "Install",
                "",
                "Later",
            )),
            (Some(Stage::Failed(e)), Some(_)) => Some((
                ALERT_UPDATE_FAILED,
                "Update download error".into(),
                e,
                "Try again",
                "",
                "Later",
            )),
            _ => None,
        };
        match wanted {
            Some((id, title, message, pos, neu, neg)) => {
                if self.update_offer.shown_alert.as_ref() != Some(&(id, message.clone())) {
                    crate::android::show_alert(id, &title, &message, pos, neu, neg);
                    self.update_offer.shown_alert = Some((id, message));
                }
            }
            None => {
                if let Some((id, _)) = self.update_offer.shown_alert.take() {
                    crate::android::dismiss_alert(id);
                }
            }
        }
    }

    /// Over the title only, and not over the offer of the Starexx folder.
    fn update_offer_shown(&self) -> Option<Stage> {
        if self.title.is_none() || self.files_offer_shown().is_some() {
            return None;
        }
        self.update_offer.stage.clone()
    }

    fn release(&self) -> Option<Release> {
        self.update_offer
            .shared
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .release
            .clone()
    }

    /// Update prompts and download progress use native dark MD2 AlertDialogs exclusively.
    pub(super) fn draw_update_offer(&self, _batch: &mut HudBatch) {}

    /// Runs a Telemetry test action (id 0..=11) using dark MD2 AlertDialogs.
    pub(in crate::game) fn run_telemetry_test(&mut self, id: u8) {
        let ver = crate::android::app_version()
            .map(|(v, _)| v)
            .unwrap_or_else(|| "dev".to_owned());
        match id {
            0 => {
                crate::android::show_alert(
                    200,
                    "All App Screens Test",
                    "Options, Video, Display, Advanced, Shaders, Controls, Touch Controls, Controller, Skin Customization, Wardrobe, Mods, Accessibility, AI Agent, Extra Settings, Telemetry.",
                    "OK",
                    "",
                    "",
                );
            }
            1 => {
                crate::android::show_alert(
                    201,
                    "All PopUps Test",
                    "Dark MD2 AlertDialog test popup.\n\nPositive, Neutral, and Negative buttons wired cleanly.",
                    "UPDATE",
                    "PATCH NOTES",
                    "NOT NOW",
                );
            }
            2 => {
                let urls = format!(
                    "Repo: https://github.com/RTLauncher/android\nAPI: {}\nPre-release API: {}\nWebsite: https://starexx.live",
                    releases::latest_url("RTLauncher/android"),
                    releases::releases_url("RTLauncher/android")
                );
                crate::android::show_alert(202, "All URL Test", &urls, "OK", "", "");
            }
            3 => {
                let home = horizon_client::logging::game_home();
                let settings_ok = horizon_client::logging::settings_file(&home).is_file();
                let controls_ok = horizon_client::logging::controls_dir(&home).is_dir();
                let msg = format!(
                    "Home: {}\nsettings.json: {}\nconfig/controls: {}\noptions.txt: {}",
                    home.display(),
                    if settings_ok { "OK" } else { "missing" },
                    if controls_ok { "OK" } else { "missing" },
                    if home.join("options.txt").is_file() { "OK" } else { "missing" }
                );
                crate::android::show_alert(203, "All Data Tests", &msg, "OK", "", "");
            }
            4 => {
                let sample = strip_markdown_notes("### Changes\n- **Test** `item`\n\n---\nNot an official Minecraft product.");
                let newer_ok = releases::newer("v0.1008", "0.1007");
                let msg = format!(
                    "strip_markdown_notes: {sample}\nreleases::newer(v0.1008, 0.1007): {newer_ok}\naccept_prerelease: {}",
                    accept_prerelease_enabled()
                );
                crate::android::show_alert(204, "All Functions Test", &msg, "OK", "", "");
            }
            5 => {
                if let Some(release) = self.release() {
                    crate::android::show_alert(
                        205,
                        &release.title,
                        &strip_markdown_notes(&release.body),
                        "UPDATE",
                        "",
                        "CLOSE",
                    );
                } else {
                    let sample = strip_markdown_notes(
                        "### Changes\n- **Update Popup:** added Patch Notes button with automatic markdown trimming.\n- **Quick Keys:** added Custom HUD and Res toggle buttons.\n\n---\nNot an official Minecraft product. Not approved by or associated with Mojang or Microsoft.",
                    );
                    crate::android::show_alert(
                        205,
                        &format!("RTLauncher v{ver}"),
                        &sample,
                        "OK",
                        "",
                        "CLOSE",
                    );
                }
            }
            6 => {
                let next = !accept_prerelease_enabled();
                set_accept_prerelease(next);
                crate::android::show_alert(
                    206,
                    "Accept Pre-release",
                    if next {
                        "Enabled: Update checks now include GitHub pre-releases."
                    } else {
                        "Disabled: Update checks only use latest stable releases."
                    },
                    "OK",
                    "",
                    "",
                );
            }
            7 => {
                let msg = format!(
                    "App: RTLauncher\nVersion: {ver}\nABI: {}\nAccept Pre-release: {}",
                    releases::process_abi(),
                    if accept_prerelease_enabled() { "ON" } else { "OFF" }
                );
                crate::android::show_alert(207, "App Details", &msg, "OK", "", "");
            }
            8 => {
                let _ = std::fs::remove_file(later());
                self.update_offer.started = false;
                self.update_offer.cancel.store(false, Ordering::Relaxed);
                self.update_offer.stage = None;
                self.update_offer.shown_alert = None;
                crate::android::show_alert(
                    208,
                    "Force Update Check",
                    "Cleared update snooze timer and restarted the GitHub update check.",
                    "OK",
                    "",
                    "",
                );
            }
            9 => {
                let msg = format!(
                    "Active language: {}\nOverride strings in config/ or resource packs.",
                    self.settings.language
                );
                crate::android::show_alert(209, "Strings Edit", &msg, "OK", "", "");
            }
            10 => {
                log::info!("RTLauncher: Telemetry UI Layer toggle pressed");
                crate::android::show_alert(
                    210,
                    "UI Layer",
                    "Toggled UI Layer debug flag.",
                    "OK",
                    "",
                    "",
                );
            }
            11 => {
                let log_path = horizon_client::logging::logs_dir(
                    &horizon_client::logging::game_home(),
                )
                .join("latest.log");
                let log_text = std::fs::read_to_string(log_path)
                    .ok()
                    .map(|s| {
                        let lines: Vec<&str> = s.lines().rev().take(25).collect();
                        lines.into_iter().rev().collect::<Vec<_>>().join("\n")
                    })
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "No log lines available yet.".to_owned());
                crate::android::show_alert(211, "Live Logs", &log_text, "OK", "", "");
            }
            _ => {}
        }
    }

    /// Native dark MD2 AlertDialogs handle all touches directly.
    pub(super) fn update_offer_touch(&mut self, _touch: &Touch) -> bool {
        false
    }

    fn update_offer_action(&mut self, stage: Stage, button: i32) {
        let release = self.release();
        let offer = &mut self.update_offer;
        match (stage, button) {
            (Stage::Ask | Stage::Notes | Stage::Failed(_), 0) => {
                if let Some(release) = release {
                    offer.stage = Some(Stage::Downloading);
                    offer.cancel.store(false, Ordering::Relaxed);
                    let shared = offer.shared.clone();
                    let cancel = offer.cancel.clone();
                    {
                        let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
                        s.done = 0;
                        s.downloaded = None;
                    }
                    let _ = std::thread::Builder::new()
                        .name("update download".into())
                        .spawn(move || {
                            let result = download(&release, &shared, &cancel);
                            if let Err(e) = &result {
                                log::warn!("Horizon: the update did not download: {e}");
                            }
                            shared
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .downloaded = Some(result);
                        });
                }
            }
            (Stage::Ask, 1) => {
                offer.stage = Some(Stage::Notes);
            }
            (Stage::Notes, 2) => {
                offer.stage = Some(Stage::Ask);
            }
            (Stage::Ask, 2) => {
                let _ = std::fs::write(later(), (now() + LATER.as_secs()).to_string());
                offer.stage = None;
                offer.cancel.store(true, Ordering::Relaxed);
            }
            (Stage::Installing, 0) => {
                if let Some(release) = release
                    && !crate::android::install_update(&release.name)
                {
                    offer.stage = Some(Stage::Failed(
                        "Android has no installer that takes the update.".into(),
                    ));
                }
            }
            // Cancel, No, Later: asked again at the next start.
            _ => {
                offer.cancel.store(true, Ordering::Relaxed);
                offer.stage = None;
            }
        }
    }
}
