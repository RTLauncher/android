// game-module-cfg: target_os = "android"
//! Android: the offer, over the title screen, to keep the game folder in shared storage (a
//! Starexx folder any file manager opens). Android's "all files" setting does the allowing, in a
//! task of its own; once allowed, a restart moves the player's files (android.rs
//! `game_folder`). Turned down, it comes back from the folder buttons (Open Pack Folder...).
//!
//! After it, the offer of Horizon Android's worlds and resource packs (LegacyImport.java), for a
//! player who set Starexx up before the setup made it (game/setup.rs): on a start while Horizon
//! Android is installed, until they answer it (Bring them over, then Done; or Not now).
use super::Game;
use horizon_client::hud::HudBatch;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use winit::event::Touch;

/// How often the setting is looked at while the player is away in it.
const CHECK: Duration = Duration::from_millis(700);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Ask,
    Waiting,
    Restart,
}

#[derive(Default)]
pub(super) struct FilesOffer {
    started: bool,
    checked: Option<Instant>,
}

/// The restart that moves the player's files into the Storage folder (android.rs
/// `game_folder`), without showing any intermediate prompt.
pub(super) fn restart_moving_files() {
    crate::android::restart_app_saying("");
}

/// Legacy marker helper retained for call compatibility.
pub(super) fn declined() -> PathBuf {
    horizon_client::logging::private_home().join("files-offer-declined")
}

pub(super) fn texts(stage: Stage) -> [&'static str; 4] {
    match stage {
        Stage::Ask => [
            "Storage permission",
            "Allow storage access so RTLauncher can store worlds, packs, and settings in the shared storage folder.",
            "Allow",
            "Retry",
        ],
        Stage::Waiting => [
            "Storage permission",
            "Allow storage access for RTLauncher in Android settings, then return here.",
            "Open settings",
            "Retry",
        ],
        Stage::Restart => ["", "", "", ""],
    }
}

impl Game<'_> {
    /// Automatically uses the shared Storage folder once permission is allowed, or asks for
    /// permission automatically on launch without showing any startup prompt cards.
    pub(super) fn poll_files_offer(&mut self) {
        let offer = &mut self.files_offer;
        let private =
            horizon_client::logging::game_home() == horizon_client::logging::private_home();
        if !private {
            return;
        }
        if offer.checked.is_none_or(|t| t.elapsed() >= CHECK) {
            offer.checked = Some(Instant::now());
            if crate::android::file_access_allowed() {
                restart_moving_files();
                return;
            }
            if !offer.started {
                offer.started = true;
                crate::android::open_file_access_settings();
            }
        }
    }

    /// Triggered from a folder button while storage permission is missing.
    pub(super) fn ask_files_offer(&mut self) {
        if crate::android::file_access_allowed() {
            restart_moving_files();
        } else {
            crate::android::open_file_access_settings();
        }
    }

    /// Startup/title cards are disabled; everything is automated in `poll_files_offer`.
    pub(super) fn files_offer_shown(&self) -> Option<()> {
        None
    }

    pub(super) fn draw_files_offer(&self, _batch: &mut HudBatch) {}

    /// No files-offer card overlays the title screen.
    pub(super) fn files_offer_touch(&mut self, _touch: &Touch) -> bool {
        false
    }
}
