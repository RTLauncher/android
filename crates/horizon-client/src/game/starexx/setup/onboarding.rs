//! First-run preference normalization after the Android installer has prepared the game files.
use super::{Loading, Setup};
use crate::ha_launcher::{
    backend,
    catalog::{Config, OnboardingState},
};
use std::path::Path;
use winit::event::WindowEvent;

pub(super) struct Onboarding {
    pub(super) visible: bool,
    pub(super) chosen: bool,
}

impl Setup {
    pub(in crate::game) fn for_launch(_resources: &Path) -> Self {
        let home = backend::data_dir();
        let mut config = Config::load(&home);
        if !config.open_directly || config.onboarding != OnboardingState::Complete {
            config.open_directly = true;
            config.onboarding = OnboardingState::Complete;
            if let Err(error) = config.save(&home) {
                log::warn!("Starexx: could not save direct-launch setup state: {error}");
            }
        }
        Self::default()
    }
}

impl Loading {
    pub(in crate::game) fn show_onboarding(&mut self) -> bool {
        false
    }

    pub(in crate::game) fn onboarding_input(&mut self, _event: &WindowEvent) -> bool {
        false
    }

    pub(in crate::game) fn finish_saved_onboarding(&mut self) -> bool {
        false
    }
}
