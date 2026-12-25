# Starling Codebase Map (`PLAN.md`)

Reference map of UI screens, minigames, theming, Play launch flow, and setup progress reporting in `starling-client/starling` (branch `starling`).

---

## 1. Android Launcher Screen

- `crates/horizon-client/src/android.rs` — `android::main` decides whether the process runs the launcher (`Start::Launcher` -> `crate::ha_launcher::run`) or the game (`Start::Game`).
- `crates/horizon-client/src/ha_launcher/mod.rs` — Launcher module root (`ha_launcher::start`, `run`, `play`, `back_to_launcher`, `official_install::ready`, `backend`).
- `crates/horizon-client/src/ha_launcher/launcher.rs` — `Launcher` state and winit `ApplicationHandler` loop, `action`, `launch_game`, text input routing, and frame updates.
- `crates/horizon-client/src/ha_launcher/launcher_pages.rs` — Main launcher UI renderer and action dispatcher (`draw_pages_with`, navigation rail for `Page::Play`, `Page::Mods`, `Page::Packs`, `Page::Shaders`, `Page::Installed`, `Page::Settings`, `Page::Skins`, modals, and `draw_settings_page`).
- `crates/horizon-client/src/ha_launcher/game.rs` — Launcher `Renderer` and `UiResources` over `horizon_client::gfx::boot::BootRenderer`.
- `crates/horizon-client/src/ha_launcher/catalog.rs` — Launcher config (`Config`), page/category enums (`Page`, `SettingsCategory`), and transfer tracking.
- `crates/horizon-client/src/ha_launcher/chooser.rs` — Chooser modal (DPI, control presets, display options).
- `crates/horizon-client/src/ha_launcher/gallery.rs`, `wardrobe.rs`, `browser.rs`, `content_files.rs`, `shader_catalog.rs`, `skins.rs`, `skin_head.rs`, `appearance.rs` — Launcher sub-pages and asset/catalog helpers.
- `packaging/android/java/io/github/juanluci/starling/LauncherActivity.java`, `StarlingActivity.java`, `GameActivity.java` — Android activities bridging process restarts and NativeActivity lifecycle.

## 2. Starling Control Hub Popup

- `crates/horizon-client/src/android_control_ui.rs` —
  - `draw_floating_menu` (lines 2755–2960+) draws the draggable floating bubble (MCPE `HorizonLogo` button vs GoyControl `=` bubble) and the `"Starling Control Hub"` modal dialog (with `"Launcher"` and `"Done"` header buttons and sidebar tabs).
  - Touch handling for the floating bubble and Control Hub starts around line 1770.
- `crates/horizon-client/src/android_control_theme.rs` — Vector icons (`Icon::HorizonLogo`, `Icon::MenuEquals`, etc.), `Ui::mobile`, and `active_theme()`.
- `crates/horizon-client-render/src/android_controls.rs` — Control Hub settings state (`Settings::show_control_hub`, `ControlStyle`, `floating_menu_pos`).

## 3. Loading Screen

- `crates/horizon-client/src/game/runtime/loading_screen.rs` — `Loading` struct, `App::Loading`, `Loading::draw`, `Loading::retry`, `Loading::draw_failure`, `Loading::poll_handoff`, and Android 60 FPS cap (`loading_frame_due`).
- `crates/horizon-client/src/game/runtime/loading_window.rs` — `build_renderer`, `start_game`, and GPU crash-recovery `start_marker`.
- `crates/horizon-client/src/game/runtime/startup_progress.rs` — `ModProgress` (`install`, `shown`) tracking mod startup bars and status lines.
- `crates/horizon-client/src/game/interface/startup_menu.rs` — `StartupMenu::draw_menu` draws `ui_theme::draw_boot` before `UiResources` is ready and `level_loading::draw_loading_overlay` + `draw_mod_progress` while loading into a world/server.
- `crates/horizon-client/src/ui_theme.rs` — `draw_boot` and `draw_boot_log` (boot wordmark and log console).
- `crates/horizon-client-render/src/level_loading.rs` — `draw_loading_overlay`, `draw_mod_progress`, chunk status map, `ServerLoadView`, and `LevelLoadTracker`.

## 4. Fishing & Mining Minigames

- **Fishing minigame (during first-run setup & native mod builds):**
  - `crates/horizon-client/src/game/starling/setup/fishing.rs` — `Fishing` state, `draw_water`, `draw`, `press`, `release`, catch table, and synthesized `Sound` effects.
  - `crates/horizon-client/src/game/starling/setup/mod.rs` — Setup screen integration (`Action::Fish`, `Action::Back`, `setup.fishing`, `setup.pond`).
  - `crates/horizon-client/src/game/starling/native_builds.rs` — Reuses `fishing::Fishing` while compiling native mods on Android.
- **Mining minigame (during native mod builds):**
  - `crates/horizon-client/src/game/starling/build_mining.rs` — `BuildMining` minigame (`Block`, `ORES`, digging and ore discovery).
  - `crates/horizon-client/src/game/starling/native_builds.rs` — Hosts `card.mining` and the `"Mine"` / `"Fish"` toggle button during `Stage::Compiling` (lines 2062–2135).

## 5. Low-Budget Settings Screen (`packaging/lowbudget`)

- **Asset pack & generator:**
  - `packaging/lowbudget/make.py` — Generates `packaging/lowbudget/pack` textures (chalk-on-graphite paper, scribbled buttons).
  - `packaging/lowbudget/hand.py` — Handwritten glyph stroke definitions.
  - `packaging/lowbudget/strings.json` — Low-budget label overrides.
  - `packaging/lowbudget/pack/pack.mcmeta` — Resource pack metadata.
  - `packaging/lowbudget/pack/assets/starling/skin.json` — Skin config (`button_takes`, `pressed_label`).
  - `packaging/lowbudget/pack/assets/minecraft/lang/en_us.json` — Generated pack language file.
- **Packaging & runtime wiring:**
  - `packaging/android/build_apk.py` — Packages `packaging/lowbudget/pack` into APK `assets/lowbudget.zip` (lines 301, 323).
  - `crates/horizon-client/src/preparer.rs` — `preparer::skin()` unpacks `lowbudget.zip` into `preparer/lowbudget` (lines 272–293).
  - `crates/horizon-client/src/game/starling/setup/mod.rs` — Loads `UiResources` from `preparer::skin()` on the `setup-skin` thread (lines 618–640); `Action::Settings` calls `self.open_menu_options(Page::Main)` (line 1117).
  - `crates/horizon-client/src/game/runtime/loading_screen.rs` — Draws the low-budget Options menu when `self.failure.is_some() && self.menu.options_open` (lines 608–611).
  - `crates/horizon-client/src/game/interface/startup_menu.rs` — `open_menu_options`, `draw_menu`, `menu_option_events`.
  - `crates/horizon-client-render/src/ui.rs` (`load_skin`, `button_take`) and `crates/horizon-client-render/src/font.rs` (`glyph_varied`) — Apply `skin.json` button takes and varied handwritten glyphs.

## 6. Title Screen

- `crates/horizon-client/src/title.rs` — `Title` struct, `Mode` state machine, layout helpers, `draw_logo`.
- `crates/horizon-client/src/title/draw.rs` — `Title::draw` and `Title::draw_with_items`.
- `crates/horizon-client/src/title/preset_buttons.rs` — `Title::buttons` for `Mode::Main` (Singleplayer, Multiplayer, Realms, Friends, Language, Accessibility, Options, Quit, and in-game Accounts button) and world selection/edit screens.
- `crates/horizon-client/src/title/splash.rs` — Splash text selection (`choose_splash`, `splash_lines`).
- `crates/horizon-client/src/title/onboarding.rs` — `AccessibilityOnboardingScreen` (`Onboarding`).
- `crates/horizon-client/src/title/account.rs` — Top-left account button label (`main_label`) and account screen.
- `crates/horizon-client/src/title/create_world.rs`, `edit_world.rs`, `flat.rs`, `buffet.rs`, `experiments.rs`, `confirm_experiments.rs`, `missing_mods.rs`, `missing_biome_regions.rs`, `world_folder.rs`, `world_management.rs`, `world_toast.rs`, `preset_editors.rs` — Sub-screens of the title flow.
- `crates/horizon-client/src/game/interface/startup_menu.rs` — Hosts and renders `Title` on startup before `Game` handoff.
- `crates/horizon-client/src/game/starling/own_skin.rs` — Draws the interactive player model and `Customize...` button on the title screen.

## 7. Options > Skin Customization

- `crates/horizon-client-render/src/options_ui/layout.rs` — Maps `"options.skinCustomisation"` to `Page::Skin` on `Page::Main` (line 154).
- `crates/horizon-client-render/src/options_ui.rs` — Builds `Page::Skin` rows (`SkinCustomizationScreen` layers, 3D skin layers, Main Hand, player name/profile, skin picker, Ely.by toggle, and cloud upload/cape rows; lines 2056–2058, 4047, 4497–4627).
- `crates/horizon-client-render/src/own_skin.rs` — `SkinChoice`, skin file listing, PNG decoding, and upload helpers.
- `crates/horizon-client/src/game/starling/own_skin.rs` — `OwnSkin` runtime state, title preview, and skin selection/upload actions.
- `crates/horizon-client/src/game/starling/own_skin/wardrobe.rs` — Android wardrobe cloud/cape integration.
- `crates/horizon-client-render/src/elyby.rs` — Ely.by skin lookup and `elyby` toggle persistence.
- *(Launcher wardrobe counterpart)* `crates/horizon-client/src/ha_launcher/wardrobe.rs`, `skins.rs`, `appearance.rs`, `skin_head.rs`.

## 8. Accounts Screen

- **Shared account & auth backend:**
  - `crates/starling-account/src/lib.rs`, `ely.rs`, `profiles.rs`, `skins.rs`, `files.rs`, `java.rs` — Account models, Microsoft & Ely.by auth, offline profiles, official file downloader, and secret storage traits.
- **In-game / Title screen Accounts:**
  - `crates/horizon-client/src/title/account.rs` — `Screen` (`Page::List`, `Add`, `Signing`, `Files`, `Offline`, `Ely`, `Remove`).
  - `crates/horizon-client/src/accounts.rs` — `accounts::state`, `sign_in`, `sign_in_ely`, Android Keystore `SealedStore`, `files`, `download_files`.
  - `crates/horizon-client/src/game/starling/setup/account_form.rs` — First-run setup `Form` for Ely.by and Offline sign-in.
- **Android Launcher Accounts modal:**
  - `crates/horizon-client/src/ha_launcher/login.rs` — `Login` modal (`"Accounts"`, `"Your accounts"`, `"Ely.by account"`, `"Offline profile"`, `"Microsoft account"`).
  - `crates/horizon-client/src/ha_launcher/account.rs` — Launcher adapter (`Accounts`, `SignIn`) over `crate::accounts`.
  - `crates/horizon-client/src/ha_launcher/launcher_pages.rs` — Account triggers (`Action::SavedAccounts`, `Action::Account`).
- **Desktop Launcher Accounts (reference):**
  - `launcher/src/account.rs` and `launcher/src/account/session.rs`.

## 9. Sunrise Settings

> **Branch note:** On this `starling` branch, the Sunrise-based build lives on `sync-sunrise-1` (`README.md` lines 33, 37, 106), while this codebase uses the upstream **Horizon Settings** naming (`"horizon.pages.settings": "Horizon Settings"`).

- `crates/horizon-client-render/src/options_ui/layout.rs` — Maps `"horizon.pages.open.horizon_settings"` to `Page::Horizon` on `Page::Main` (line 173).
- `crates/horizon-client-render/src/options_ui.rs` — `Page::Horizon` (`"horizon.pages.settings"`, lines 2049–2051, 4083, 4458) and `Page::Extras` / `Page::Pvp` / `Page::Agent` / `Page::Studio`.
- `crates/horizon-client-render/src/options_ui_pages.rs` — `OptionsUi::horizon_rows` builds the Horizon Settings hub and registered `horizon_hooks::pages` (`Place::HorizonSettings`).
- `crates/horizon-client-render/src/options_ui/shell_pages.rs` — `OptionsUi::shell` / `shell_mut` routes `Page::Extras`, `Page::Graphics*`, `Page::Controller*`, `Page::Shader*`, and `Page::PackOptions` onto `settings_shell`.
- `crates/horizon-client-render/src/extras_ui.rs` & `crates/horizon-client/src/game/interface/extras.rs` — Horizon Extras settings page and runtime state.

## 10. Video Settings

- **In-game / Startup Options Video Settings:**
  - `crates/horizon-client-render/src/options_ui/layout.rs` — Maps `"options.video"` to `Page::Graphics` (line 158; replaces vanilla's screen with Horizon's graphics settings).
  - `crates/horizon-client-render/src/graphics_ui.rs` — Horizon Graphics / Video Settings UI (`Page::General`, `Display` on Android, `Quality`, `Performance`, `Shaders`, `Advanced`, `Hdr`).
  - `crates/horizon-client-render/src/options_ui.rs` — Also retains vanilla `Page::Video` (lines 4628–4685) plus `Page::Graphics`, `Page::GraphicsAdvanced`, `Page::GraphicsHdr`, `Page::HdrCalibration`, `Page::PerfCalibration`, and `Page::GpuDrivers`.
  - `crates/horizon-client-render/src/settings_shell.rs` — Shared settings shell widget/panel renderer.
  - `crates/horizon-client/src/game/interface/options.rs` & `crates/horizon-client/src/game/interface/render_settings.rs` — Apply video settings to the renderer/window.
- **Android Launcher Video Settings:**
  - `crates/horizon-client/src/ha_launcher/launcher_pages.rs` — `SettingsCategory::Video` (`"Video Settings"`, line 3810+).
  - `crates/horizon-client/src/ha_launcher/display_settings.rs` — Controls for `DisplayOption` (`"Shared with the game's Video Settings"`).
  - `crates/horizon-client/src/ha_launcher/display.rs` — `migrate_preferences` and `RenderScale`.

## 11. Controls Editor

- **Android Touch Controls Editor (MCPE + GoyControl):**
  - `crates/horizon-client-render/src/android_controls/editor.rs` — `Editor` state, `EditorDragKind` (move, resize, floating pod, keyboard scroll, property sliders), and `PickerStep`.
  - `crates/horizon-client-render/src/android_controls.rs`, `crates/horizon-client-render/src/android_controls/custom.rs`, `crates/horizon-client-render/src/android_controls/layout.rs` — `TouchControls`, `Control`, `ControlStyle`, and layout persistence.
  - `crates/horizon-client/src/android_control_ui.rs` — `draw_hud_editor` (line 4576), `touch_hud_editor` (line 6805), and `apply_editor_or_preset_output` (line 281).
  - `crates/horizon-client/src/ha_launcher/launcher.rs` & `crates/horizon-client/src/ha_launcher/launcher_pages.rs` — Launcher `control_editor` host (`Action::OpenControlEditor`, `Action::CloseControlEditor`, lines 1112–1187, 4830–4907, 5708–5735, 7017–7065).
- **In-game / Startup Touch Layout & HUD Editors:**
  - `crates/horizon-client-render/src/touch/layout.rs` — `LayoutConfig`, `LayoutEditor`, `Mode`, `Control`.
  - `crates/horizon-client/src/game/interface/startup_menu.rs` — `touch_editor` and `draw_menu_touch_editor` (lines 23–26, 586).
  - `crates/horizon-client/src/game/starling/touch/mod.rs` — In-game touch input and in-place `touch-layout.json` editing.
  - `crates/horizon-client/src/game/interface/hud_editor.rs` — `HudEditor` for PvP & HUD widgets.
  - `crates/horizon-client-render/src/radial_editor.rs` — Controller radial menu editor.

## 12. Theme Colors and Fonts

- **Design system & bundled fonts:**
  - `crates/horizon-theme/src/lib.rs` — `FONT` (`"Geist"`), `MONO` (`"Geist Mono"`), `PIXEL` (`"Pixelify Sans"`), `fonts::*` (`include_bytes!` for Geist, Pixelify Sans, Bricolage Grotesque), and base `DARK` / `LIGHT` tokens.
  - `crates/horizon-theme/src/night.rs` — `NIGHT` and `DAWN` palettes and `Bricolage Grotesque` type scale.
  - `crates/horizon-theme/src/glass.rs` — `Glass` palette (`ACCENT`, `PAGE`, `LIVE`, `WARN`, `DANGER`, radii, ink/fill opacities).
  - `crates/horizon-theme/tokens.css` — Generated CSS custom properties for tokens and font stacks.
  - `crates/horizon-theme/fonts/` — Bundled `.ttf` files (`Geist-*`, `GeistMono-*`, `PixelifySans-*`, `BricolageGrotesque*`).
- **Game overlays & settings styling:**
  - `crates/horizon-client-render/src/menu_style.rs` — `MenuStyle`, `SettingsColours`, `OverlayColours`, `Sizes`, `Fonts`, and `NEUTRAL`.
  - `crates/horizon-client/src/ui_theme.rs` — `color` module (`bg`, `raised`, `hover`, `border`, `text`, `muted`, `accent`, `on_accent`, `MUTED`, `ACCENT`, `DANGER`, `SUCCESS`), `sizes()`, `Ui`, `Face`.
- **Android Launcher & Control Hub themes/fonts:**
  - `crates/horizon-client/src/android_control_theme.rs` — `Fonts::load` (loads `horizon_theme::fonts::GEIST_*`), `ThemePreset` (`ObsidianViolet`, `CyberCyan`, `EmeraldForest`, `CrimsonEmber`, `SolarGold`, `SakuraRose`, `DaylightFrost`, `Custom`), `ThemeAppearance`, `LauncherThemeConfig`, `ResolvedTheme`, `active_theme()`, `set_active_theme()`.
  - `crates/horizon-client/src/ha_launcher/launcher_pages.rs` — `my3_*` palette accessors (lines 24–85) delegating to `active_theme()`.
- **In-game & low-budget fonts / colors:**
  - `crates/horizon-client-render/src/font.rs` — `FontManager` / `FontSet` (`space`, `bitmap`, `unihex`, `ttf`, `glyph_varied`).
  - `packaging/lowbudget/make.py` (`PAPER`, `LEAD`, `CHALK`, `WHITE`, `PRESSED_LABEL`), `packaging/lowbudget/hand.py`, `packaging/lowbudget/pack/assets/starling/skin.json`.
- **Android native restart / XML themes:**
  - `packaging/android/res/values/themes.xml`, `packaging/android/res/values-v31/themes.xml`.
  - `crates/horizon-client/src/android.rs` (`keep_restart_look`, ~line 560) & `packaging/android/java/io/github/juanluci/starling/LauncherActivity.java` (`RestartView`).

## 13. How the Play Button Starts the Game

1. **Tap Play in launcher UI:** In `crates/horizon-client/src/ha_launcher/launcher_pages.rs` (lines 1470–1508, 6206), tapping the Play button (`"Play Minecraft 26.3"` when `official_install::ready` is true, `"Set up Starling"` otherwise, or `"Try again"` on error) emits `Action::Play`, which invokes `Launcher::action` (`crates/horizon-client/src/ha_launcher/launcher.rs`).
2. **Enter launching state:** `Launcher::action` sets `self.launching = true` and `self.launch_pending_tick = true` (lines 430–435) so the button redraws with `"Starting Starling…"` / `"Opening setup…"`.
3. **Prepare config & trigger restart:** On the next tick, `Launcher::launch_game` (`crates/horizon-client/src/ha_launcher/launcher.rs` lines 439–479) configures input mode and device runtime, saves `catalog.config`, migrates/applies settings and wardrobe choice if installed, and calls `crate::ha_launcher::play(installed)`.
4. **Write marker & ask Android to restart:** `ha_launcher::play` (`crates/horizon-client/src/ha_launcher/mod.rs` lines 315–329) writes the `launcher-play` marker file in `private_home()` and calls `crate::android::call_restart(&message)`.
5. **JNI -> `StarlingActivity.restart` -> `LauncherActivity` -> `GameActivity`:** `android::call_restart` (`crates/horizon-client/src/android.rs` lines 544–557) persists restart colors and invokes `StarlingActivity.restart(message)`. Android launches `LauncherActivity` (`packaging/android/java/io/github/juanluci/starling/LauncherActivity.java` lines 46–66, 89–97), which waits for the old process PID (`AFTER`) to exit and starts `GameActivity`.
6. **Fresh process boots the game:** In the new process, `android::main` (`crates/horizon-client/src/android.rs` lines 1554–1667) calls `ha_launcher::start(&private, &folder)` (`crates/horizon-client/src/ha_launcher/mod.rs` lines 286–302). Seeing `launcher-play` (and no `launcher-open`), it returns `Start::Game(instance)`, sets `IN_GAME = true` and `HORIZON_HOME`, and starts the game via `start(crate::entry::prepare())`.
7. **Clear Play marker on first frame:** `android::first_frame_shown` (`crates/horizon-client/src/android.rs` lines 484–501) calls `ha_launcher::acknowledge_play(&private)` to remove `launcher-play`.

## 14. Where Setup Progress Is Reported

- **Account sign-in & Mojang file download progress:**
  - `crates/starling-account/src/files.rs` — Defines `Progress` (`bytes`, `bytes_total`, `files`, `files_total`, `downloaded_bytes`, `transfer_started`, `last_transfer`).
  - `crates/starling-account/src/lib.rs` — Defines `SignInStage`.
  - `crates/horizon-client/src/accounts.rs` — Exposes `Files` (`Checking`, `Downloading(Progress)`, `Ready`, `Failed`) and `State` (`Starting`, `Resuming`, `Progress(SignInStage)`, `Code { code, link }`, `SignedIn`, `Failed`).
- **On-device Java runtime & resource preparation progress:**
  - `crates/horizon-client/src/preparer.rs` — Defines `Stage` (`Idle`, `Java(u64, u64, Instant)`, `Unpacking`, `Preparing(String)`, `Done`, `Failed(String)`), updated by callbacks from `starling_account::java::install`, `horizon_prepare::prepare`, `copy_sounds`, and `android_control_assets::fetch`.
- **Setup screen state mapping & rendering:**
  - `crates/horizon-client/src/game/starling/setup/mod.rs`:
    - `step(&Setup, failure)` (lines 209–243) maps `preparer::stage()`, `accounts::files()`, and `accounts::state()` into `Step`.
    - `texts(&step)` (lines 370–473) formats status titles, MB/file counts, transfer speed/ETA (`transfer_details`), and the active preparer line.
    - `fraction(&step)` (lines 477–485) computes the `0.0..=1.0` progress bar fraction for `Step::Download` and `Step::Java`.
    - `Loading::draw_setup` (lines 668–804) renders the card, status text, and progress bar.
- **Post-setup / normal startup & world loading progress:**
  - `crates/horizon-client/src/game/runtime/loading_screen.rs` (`Loading::progress`), `crates/horizon-client/src/game/runtime/startup_progress.rs` (`ModProgress::shown`), `crates/horizon-client/src/game/interface/startup_menu.rs` (`StartupMenu::draw_menu` lines 1715–1724), and `crates/horizon-client-render/src/level_loading.rs` (`draw_loading_overlay`, `draw_mod_progress`, `ServerLoadView`).

---

## 15. Launcher Settings & Experimental Stuff (Preserved)

Both `Launcher Settings` (`SettingsCategory::Launcher` + `SettingsCategory::Theme`) and `Experimental Stuff` (`SettingsCategory::Experimental`) are persisted in `android-launcher.json` via `Config` in `crates/horizon-client/src/ha_launcher/catalog.rs` and rendered/handled in `crates/horizon-client/src/ha_launcher/launcher_pages.rs`.

### What Launcher Settings Controls (`SettingsCategory::Launcher` & `SettingsCategory::Theme`)
- **Theme (`config.theme`, `SettingsCategory::Theme`):** Selects `ThemePreset` (`ObsidianViolet`, `CyberCyan`, `EmeraldForest`, `CrimsonEmber`, `SolarGold`, `SakuraRose`, `DaylightFrost`, `Custom`), `ThemeAppearance` (`Dark` / `Light`), `BackgroundMode` (solid vs gradient), `GradientDirection`, 2- or 3-stop gradients, midpoint position, and custom hex/swatch colors for accent, background, surface, and gradient stops (`ui_theme::set_active_theme`). Also drives the Control Hub and Android restart screen look.
- **Launcher UI scale (Phone DPI) (`config.ui_scale_percent`):** Adaptive DPI scaling (`Auto`, `85%`, `100%`, `115%`, `130%`) applied via `ui_theme::set_ui_scale_percent`.
- **Disable Launcher Animations (`config.disable_launcher_animations`):** Disables launcher page transitions, nav rail pill slides, shimmer, and modal animations (`motion::set_launcher_animations_disabled`).
- **Disable In-Game Animations (`config.disable_game_animations`):** Disables animated textures, chunk fade, view bobbing, menu blur (`menu_blur = 0`), and HUD/UI animations (`motion::set_game_animations_disabled`, `options.txt`, and `horizon-touch.json`).
- **Active game profile (`config.profile`):** Selects which isolated profile folder (`home` for Profile 1, or `profiles/profile-<N>`) holds worlds, mods, and options.
- **Open directly in the game (`config.open_directly`):** Controls whether the app skips the launcher on startup and opens directly into the selected instance (now always opened directly into the game).
- **Input host mode (`config.input_host`):** Switches between touchscreen HUD (`InputHost::Touch`) and physical mouse/keyboard (`InputHost::KeyboardMouse`) via `configure_input_mode`.
- **Chunk worker thread ceiling (`config.worker_limit`):** Caps background worldgen and chunk meshing worker threads (`settings.horizon.workers` in `options.txt` / `horizon-graphics.txt`).
- **Reusable RAM cache budget (`config.cache_budget_mib`):** Sets the pooled decoded sound & empty mesh buffer cache ceiling (`0` = engine default 80 MiB, or `16`/`32`/`64`/`128`/`256` MiB).
- **Quick-join server address (`config.server`):** Optional `IP:port` to connect directly on launch.
- **Open game & world folders (`Action::GameFiles`):** Opens the active profile's saves, resource packs, and mods in the Android Files provider.

### What Experimental Stuff Controls (`SettingsCategory::Experimental` & `Config::apply_experimental_to_game`)
- **Super Performance Mode (`config.super_perf_mode`):** Mutually exclusive with `battery_perf_mode`; selects `RendererMode::Vulkan` (`Vulkan / GPU batching`), enables `motion::set_reduced_motion(true)`, caps `render_distance <= 8` and `simulation_distance <= 6`, sets `menu_blur = 0`, `clouds = "false"`, `particles = 2` (Minimal), `entity_shadows = false`, `cutout_leaves = false`, `smooth_lighting = false`, `graphics_preset = "fast"`, and `horizon.upload_budget_kib = 1536` (boosted to 4096 if `fast_chunk_upload` is enabled).
- **Battery Performance Mode (`config.battery_perf_mode`):** Mutually exclusive with `super_perf_mode` and `max_fps_mode`; enables `motion::set_reduced_motion(true)`, caps `render_distance <= 8` and `simulation_distance <= 5`, sets `max_fps = 60`, `vsync = true`, and `menu_blur = 0`.
- **Max FPS Mode (`config.max_fps_mode`):** Mutually exclusive with `battery_perf_mode`; sets `max_fps = 260` (uncapped) and `vsync = false`.
- **Zero-Latency Touch Pipeline (`config.zero_latency_touch`):** Default `true`; toggles low-latency touch pointer dispatch bypassing redundant filtering.
- **Fast Chunk Mesh Upload Boost (`config.fast_chunk_upload`):** Default `true`; ensures `horizon.upload_budget_kib >= 4096` (4 MiB per-frame GPU mesh upload budget).
- **Android ADPF Performance Hints (`config.device.performance_hints`):** Enables/disables Android `APerformanceHint` CPU thermal and frame-work hints in `device_runtime::configure`.
- **Detailed GPU Pass Profiling (`config.device.gpu_profile`):** Enables per-pass GPU timing capture in diagnostic/performance reports (`performance::start`).
- **Experimental Leaf Culling (`config.experimental_leaf_culling`):** Calls `android_runtime::set_experimental_leaf_culling(...)` and switches `settings.horizon.leaf_culling` between `LeafCullingMode::Off` and `LeafCullingMode::Hidden` when not overridden by another mode.

---

## 16. Direct Launch, Mojang Loading Screen & `Minecraft Rust` State

- **Direct Launch & Removed Launcher UI:**
  - `crates/horizon-client/src/android.rs` + `crates/horizon-client/src/ha_launcher/mod.rs` — `ha_launcher::start` always returns `Start::Game(instance)` (`open_directly = true`, `OnboardingState::Complete` in `setup/onboarding.rs`), skipping the Android launcher and first-run destination prompt straight into `Loading` -> `Title`.
  - Removed `Page::{Play, Mods, Packs, Shaders, Installed, Settings, Skins}`, `Action::Repository` (`GitHub` button) + `platform::open_repository`, and the Control Hub `"Launcher"` button (`InGameMenuAction::OpenLauncher`) plus all routes into them (`title.rs`, `screens.rs`, `startup_menu.rs`, `world_session.rs`, `mobile_controls/mod.rs`, `loading_screen.rs`).
  - Kept `SettingsCategory::{Launcher, Theme, Experimental}` and their `Config` persistence/runtime application in `ha_launcher/catalog.rs` and `ha_launcher/launcher_pages.rs`.
- **Mojang-Style Loading Screen & Diagnostics Raw Logs:**
  - `crates/horizon-client/src/ui_theme.rs` — Added `draw_mojang_loading` (uses `level_loading::draw_loading_overlay` with `gui/title/mojangstudios` when loaded, and Mojang red `#EF323D` / `darkMojangStudiosBackground` fallback wordmark + 83.25% white progress bar before prepared resources exist, without raw console logs).
  - `crates/horizon-client/src/game/runtime/loading_screen.rs`, `startup_menu.rs`, `setup/mod.rs` — Replaced `draw_boot` calls with `draw_mojang_loading` driven by `self.progress` during launch and by `setup_loading_display` during first-run `Downloading`, `Extracting`, and `Preparing` stages (`preparer::prepare_with_progress` / `preparer::progress()`).
  - `crates/horizon-client-render/src/options_ui.rs` — Displays buffered `logging::recent_lines()` under `Options > Diagnostics` (`starling.diagnostics.logs`).
- **Setup Backgrounding & APK Identity:**
  - `crates/horizon-client/src/platform.rs`, `accounts.rs`, `preparer.rs`, `setup/mod.rs` — `KeepWorking` now holds Android `WorkService` continuously across file download, Java runtime download/extraction, and `horizon-prepare` preparation (`StarlingActivity.onDestroy()` still terminates the process if explicitly closed).
  - `packaging/android/build_apk.py` — Set `APPLICATION_ID = "com.minecraft.rust"`, `LABEL = "Minecraft Rust"`, and `VERSION_NAME = "1.26.3-0.0.1"` while keeping the existing launcher icon.


