//! Native mods are disabled in RTLauncher.
use super::Game;

impl Game<'_> {
    pub(super) fn poll_native_builds(&mut self) {}
}
