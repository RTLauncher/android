//! The player's own name and skin from Options > Skin Customization (horizon_client::own_skin):
//! the name kept for the next world or server, and the chosen PNG of `skins/` put in one of the
//! atlas's skin slots, where the local player's model (first and third person, the inventory's)
//! and the player list's head take it in place of the profile's skin (`update_remote_skins`).
//! Each profile (Microsoft, Ely.by, offline) wears its own choice; a Microsoft account can upload
//! it to its profile and an Ely.by account changes its own on ely.by, as in Horizon Android's
//! wardrobe.
use super::Game;
use horizon_client::{
    mobs::{Mob, MobData, MobType},
    own_skin::{self, SkinChoice},
};
use horizon_core::geometry::Vec3;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    mpsc::{Receiver, channel},
};
use std::time::{Duration, Instant};

#[cfg(target_os = "android")]
#[path = "own_skin/wardrobe.rs"]
mod wardrobe;

/// The own skin's name in the atlas: one skin slot, written again when the skin changes.
const LOCATION: &str = "horizon/own_skin";

/// The chosen skin and its image, read on first use.
#[derive(Default)]
pub(in crate::game) struct OwnSkin {
    #[cfg(target_os = "android")]
    wardrobe: wardrobe::Wardrobe,
    loaded: bool,
    choice: SkinChoice,
    /// The chosen skin's 64x64 RGBA; None for the default one.
    image: Option<Vec<u8>>,
    /// Whether the slot holds `image` as it is now.
    uploaded: bool,
    /// The player's offline mob preview model (used by Options > Skin Customization).
    title: Option<TitlePlayer>,
    /// Before the world's resources: the player's type read on a thread of its own, and the mob
    /// data its model is drawn with.
    title_model: Option<Receiver<Option<Arc<MobType>>>>,
    title_data: Option<MobData>,
    /// Ely.by's skins by name, kept in `assets/skins/elyby.json` once read, and whether Skin
    /// Customization has them on (read on first use).
    elyby: horizon_client::elyby::Lookup,
    elyby_kept: bool,
    elyby_on: Option<bool>,
    /// The name worlds open with, read again every few seconds.
    worlds_name: Option<(String, Instant)>,
    /// The profile whose own choice is on (`accounts::player_key`): another one playing puts its
    /// own on.
    profile: Option<String>,
}

/// The player preview model wearing the own skin (Options > Skin Customization).
pub(in crate::game) struct TitlePlayer {
    mob: Mob,
}

/// What the player wears where no server gives a skin (`worn`).
enum Worn {
    Skin(String, bool),
    Default,
    /// Ely.by's answer or its skin's download, still to come.
    Waiting,
}

impl Game<'_> {
    /// Root game/player folder (`home_of` config/).
    pub(in crate::game) fn player_dir() -> PathBuf {
        horizon_client::logging::home_of(
            Self::options_path()
                .parent()
                .unwrap_or(std::path::Path::new(".")),
        )
        .to_path_buf()
    }

    /// `minecraft/skins/` in the game folder.
    pub(in crate::game) fn skins_dir() -> PathBuf {
        horizon_client::logging::skins_dir(&Self::player_dir())
    }

    /// Wear `choice`: its image read now; why not, for a file that is no skin (the default skin
    /// shows then).
    fn put_on_skin(&mut self, choice: SkinChoice) -> Result<(), String> {
        let image = choice
            .file
            .as_deref()
            .map(|file| own_skin::load(&Self::skins_dir(), file))
            .transpose()?;
        self.skin_3d.borrow_mut().forget(LOCATION);
        let skin = &mut self.own_skin;
        skin.loaded = true;
        skin.image = image;
        skin.uploaded = false;
        skin.choice = choice;
        Ok(())
    }

    /// The local player's own skin in the atlas, and whether its model is slim; None for the
    /// profile's skin (the account's, else the default one).
    pub(in crate::game) fn own_skin_sprite(&mut self) -> Option<(String, bool)> {
        self.follow_skin_profile();
        if !self.own_skin.loaded
            && let Err(e) = self.put_on_profile_skin()
        {
            log::warn!("Horizon: own skin: {e}");
        }
        // None for the default skin.
        self.own_skin.image.as_ref()?;
        // In its slot, marked shown; else (changed, evicted, or the atlas made again with the
        // packs) written there again.
        if !self.own_skin.uploaded
            || !self.gui.atlas.sprites.contains_key(LOCATION)
            || !self.show_skin(LOCATION)
        {
            let rgba = self.own_skin.image.clone()?;
            self.store_skin(LOCATION.to_owned(), rgba);
            self.own_skin.uploaded = true;
        }
        Some((LOCATION.to_owned(), self.own_skin.choice.slim))
    }

    /// Skin Customization's name: kept for the next world or server.
    pub(in crate::game) fn keep_player_name(&mut self, name: &str) {
        if let Err(e) = horizon_client_render::offline_name::choose(&Self::player_dir(), name) {
            log::warn!("Horizon: {e}");
            self.ui.options.skin_warning(e);
        }
        self.own_skin.worlds_name = None;
        self.own_skin.title = None;
    }

    /// Skin Customization's Ely.by Skins: kept, and the skins shown again.
    pub(in crate::game) fn keep_elyby(&mut self, on: bool) {
        if let Err(e) = horizon_client::elyby::set_enabled(&Self::player_dir(), on) {
            log::warn!("Horizon: could not keep Ely.by Skins: {e}");
        }
        self.own_skin.elyby_on = Some(on);
        self.own_skin.title = None;
    }

    fn elyby_enabled(&mut self) -> bool {
        if !self.own_skin.elyby_kept {
            self.own_skin.elyby_kept = true;
            let file = Self::player_dir().join("assets/skins/elyby.json");
            self.own_skin.elyby.keep_in(file);
        }
        *self
            .own_skin
            .elyby_on
            .get_or_insert_with(|| horizon_client::elyby::enabled(&Self::player_dir()))
    }

    /// `name`'s skin on Ely.by, where Skin Customization has Ely.by Skins on and it answered.
    pub(in crate::game) fn elyby_textures(
        &mut self,
        name: &str,
    ) -> Option<horizon_client::skins::Textures> {
        if !self.elyby_enabled() {
            return None;
        }
        self.own_skin.elyby.textures(name)
    }

    /// The playing Ely.by account's own skin: the one Ely.by named with the account, else its
    /// name's once Ely.by answered. Ely.by is where that account keeps it, whether or not Skin
    /// Customization looks other names up there. None for another account or none.
    pub(in crate::game) fn own_elyby_textures(
        &mut self,
    ) -> Option<horizon_client::skins::Textures> {
        let session = horizon_client::auth::current();
        if session.as_ref().is_some_and(|a| !a.is_ely()) {
            return None;
        }
        if let Some(textures) = Self::ely_account_textures() {
            return Some(textures);
        }
        let account = session?;
        // Its answers are kept in the same file.
        self.elyby_enabled();
        self.own_skin.elyby.textures(&account.name)
    }

    /// The playing Ely.by account's own skin as Ely.by named it at its sign-in or last renewal
    /// (`accounts::ely_skin`): there at once, with no lookup by name, no session yet and whether
    /// or not Ely.by Skins is on. None for another profile.
    fn ely_account_textures() -> Option<horizon_client::skins::Textures> {
        let (url, slim) = horizon_client::accounts::ely_skin()?;
        Some(horizon_client::skins::Textures {
            skin: Some(url),
            slim,
            ..Default::default()
        })
    }

    /// The name worlds open with (`horizon_client_render::offline_name::for_worlds`), read at most every few seconds.
    fn worlds_name(&mut self) -> String {
        if let Some(name) = horizon_client::accounts::player_name() {
            return name;
        }
        if let Some((name, read)) = &self.own_skin.worlds_name
            && read.elapsed() < Duration::from_secs(5)
        {
            return name.clone();
        }
        let name = horizon_client_render::offline_name::for_worlds(&Self::player_dir());
        self.own_skin.worlds_name = Some((name.clone(), Instant::now()));
        name
    }

    /// The skin the player wears where no server gives one (single player, the title screen):
    /// the file Skin Customization chose for the playing profile, else a Microsoft account's own,
    /// else, playing offline or as Ely.by, the one the name worlds open with has on Ely.by. None
    /// for the default skin.
    pub(in crate::game) fn worn_skin(&mut self) -> Option<(String, bool)> {
        match self.own_worn() {
            Worn::Skin(skin, slim) => Some((skin, slim)),
            Worn::Default | Worn::Waiting => None,
        }
    }

    /// `worn_skin`, telling a skin still to come from the default one.
    fn own_worn(&mut self) -> Worn {
        if let Some((skin, slim)) = self.own_skin_sprite() {
            return Worn::Skin(skin, slim);
        }
        // A Microsoft account's skin comes from its profile (remote.rs, `own_profile`; here the
        // one the accounts keep). An Ely.by account's is the one Ely.by named at its sign-in or
        // last renewal, else looked up on Ely.by by its name like an offline one's.
        let ely = match horizon_client::auth::current() {
            Some(account) if !account.is_ely() => return self.account_worn(),
            Some(_) => true,
            None => false,
        };
        let textures = if let Some(textures) = Self::ely_account_textures() {
            textures
        } else {
            if !self.elyby_enabled() && !ely {
                return Worn::Default;
            }
            let name = self.worlds_name();
            let Some(textures) = self.own_skin.elyby.textures(&name) else {
                return if self.own_skin.elyby.waiting(&name) {
                    Worn::Waiting
                } else {
                    Worn::Default
                };
            };
            textures
        };
        self.worn_textures(&textures)
    }

    /// A Microsoft account's own skin as its profile last had it (`accounts::player_skin`, read
    /// again after an upload), where no file of the skins folder is chosen.
    fn account_worn(&mut self) -> Worn {
        let Some((url, slim)) = horizon_client::accounts::player_skin() else {
            return Worn::Default;
        };
        let textures = horizon_client::skins::Textures {
            skin: Some(url),
            slim,
            ..Default::default()
        };
        self.worn_textures(&textures)
    }

    /// `textures`' skin, once downloaded and in its atlas slot.
    fn worn_textures(&mut self, textures: &horizon_client::skins::Textures) -> Worn {
        use horizon_client::skins::{Download, Kind};
        let Some(url) = textures.skin.clone() else {
            return Worn::Default;
        };
        match self.skin_downloads.borrow_mut().state(Kind::Skin, &url) {
            Download::Pending => return Worn::Waiting,
            Download::Failed => return Worn::Default,
            Download::Ready => {}
        }
        let location = {
            let mut downloads = self.skin_downloads.borrow_mut();
            horizon_client::skins::lookup(textures, false, |kind, url| downloads.state(kind, url))
        };
        // The title screen has nothing else to put a download in the atlas: without this the skin
        // only came once a world had stored it.
        self.store_ready_skins();
        let Some(location) = location else {
            return Worn::Default;
        };
        // In its atlas slot; if not, queued again (the slot went to another skin) for the next frame.
        if self.again_skin(&location) {
            Worn::Skin(location, textures.slim)
        } else {
            Worn::Waiting
        }
    }

    /// The skins downloaded since the last call, put in the atlas's skin slots.
    pub(in crate::game) fn store_ready_skins(&mut self) {
        let ready: Vec<_> = self.skin_downloads.borrow_mut().take_ready();
        for (location, rgba) in ready {
            self.store_skin(location, rgba);
        }
    }

    /// Skin Customization's skin or model: kept and put on.
    pub(in crate::game) fn choose_own_skin(&mut self, choice: SkinChoice) {
        if let Err(error) = self.put_on_skin(choice.clone()) {
            log::warn!("Horizon: own skin: {error}");
            self.ui.options.refresh_skin_page();
            self.ui.options.skin_warning(error);
            return;
        }
        if let Err(e) = self.keep_skin_choice(&choice) {
            log::warn!("Horizon: could not keep the skin: {e}");
            self.ui
                .options
                .skin_warning(format!("Could not keep the skin: {e}"));
        }
    }

    /// Skin Customization's Choose a File...: the system's picker, whose file comes through the
    /// import inbox (`own_skin_imported`).
    pub(in crate::game) fn pick_skin_file(&mut self) {
        #[cfg(target_os = "android")]
        self.pick_wardrobe_png(crate::ha_launcher::skins::library::Kind::Skin);
        #[cfg(not(target_os = "android"))]
        if !horizon_client::platform::pick_file() {
            self.ui
                .options
                .skin_warning("No file picker opened: put the skin in the skins folder".into());
        }
    }

    /// A skin the import inbox put in `skins/`: worn at once, the page showing it.
    pub(in crate::game) fn own_skin_imported(&mut self, path: &Path) {
        let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
            return;
        };
        if !self.own_skin.loaded {
            let _ = self.put_on_profile_skin();
        }
        let choice = SkinChoice {
            file: Some(file.to_owned()),
            slim: self.own_skin.choice.slim,
        };
        if let Err(e) = self.keep_skin_choice(&choice) {
            log::warn!("Horizon: could not keep the skin: {e}");
        }
        let worn = self.put_on_skin(choice);
        self.ui.options.refresh_skin_page();
        if let Err(e) = worn {
            log::warn!("Horizon: own skin: {e}");
            self.ui.options.skin_warning(e);
        }
    }

    /// The playing profile's own choice (`SkinChoice::for_profile`), put on, the profile noted.
    fn put_on_profile_skin(&mut self) -> Result<(), String> {
        let key = horizon_client::accounts::player_key();
        let choice = if cfg!(target_os = "android") {
            SkinChoice::for_game(&Self::player_dir(), key.as_deref())
        } else {
            SkinChoice::for_profile(&Self::player_dir(), key.as_deref())
        };
        self.own_skin.profile = key;
        if let Err(error) = self.put_on_skin(choice) {
            self.put_on_skin(SkinChoice::default())?;
            return Err(error);
        }
        Ok(())
    }

    /// Another profile plays than the one whose choice is on: its own goes on at the next look.
    fn follow_skin_profile(&mut self) {
        if self.own_skin.loaded && self.own_skin.profile != horizon_client::accounts::player_key() {
            self.own_skin.loaded = false;
        }
    }

    /// Keep `choice` as the playing profile's own (beside the name, without profiles).
    fn keep_skin_choice(&mut self, choice: &SkinChoice) -> std::io::Result<()> {
        let key = horizon_client::accounts::player_key();
        let kept = if cfg!(target_os = "android") {
            choice.save_for_game(&Self::player_dir(), key.as_deref())
        } else {
            choice.save_for_profile(&Self::player_dir(), key.as_deref())
        };
        self.own_skin.profile = key;
        kept
    }

    /// Skin Customization's account rows follow the playing profile and its upload.
    pub(in crate::game) fn show_skin_cloud(&mut self) {
        self.ui.options.skin_cloud = horizon_client::accounts::skin_cloud();
        #[cfg(target_os = "android")]
        self.show_wardrobe();
    }

    /// Skin Customization's upload: the chosen skin, written anew, to the playing Microsoft
    /// account's profile (`accounts::upload_skin`), for every server to show.
    pub(in crate::game) fn upload_own_skin(&mut self, choice: SkinChoice) -> Result<(), String> {
        let key = horizon_client::accounts::player_key().ok_or("starexx.skin.error.signed_out")?;
        let file = choice.file.ok_or("starexx.skin.upload_choose")?;
        let png = own_skin::upload_png(&Self::skins_dir(), &file)?;
        if !horizon_client::accounts::upload_skin(key, png, choice.slim) {
            return Err("starexx.skin.error.busy".into());
        }
        Ok(())
    }

    /// Skin Customization's ely.by button: the page where an Ely.by account changes its skin.
    pub(in crate::game) fn open_ely_skins(&mut self) {
        self.open_link(horizon_client::accounts::ELY_SKINS);
    }

    /// Whether the title screen is on its main page, where its player stands.
    /// The player's offline mob preview model (used by Options > Skin Customization).
    fn read_title_player(&mut self) {
        let kind = if self.res.rest_ready() {
            self.res.player_type().clone()
        } else if let Some(receive) = &self.own_skin.title_model {
            receive.try_recv().ok().flatten()
        } else {
            let (send, receive) = channel();
            let root = self.options.resources.clone();
            let read = std::thread::Builder::new()
                .name("title player".into())
                .spawn(move || {
                    let _ = send.send(super::perspective::player_type(&root));
                });
            if let Err(e) = read {
                log::warn!("Horizon: the title screen's player: {e}");
            }
            self.own_skin.title_model = Some(receive);
            None
        };
        let Some(kind) = kind else {
            return;
        };
        if !self.res.rest_ready() {
            self.own_skin.title_data = Some(MobData::fallback(self.res.facts()));
        }
        self.own_skin.title_model = None;
        self.own_skin.title = Some(TitlePlayer {
            mob: Mob::new(0, kind, Vec3::ZERO, 0.0),
        });
    }
}
