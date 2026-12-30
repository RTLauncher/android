> **ONLY FOR DEVELOPER TESTINGS**

### Changes
- **Minecraft 26.4 / 26.4.1 Upstream (`v0.2` branch):** release-signed pre-release build (`live.starexx`, all 4 ABIs) for testing. Opening a `26.3` world upgrades its save format one-way (`DataVersion 5141`) — back up your worlds first.
- **Vanilla Menus & Options:** disabled Horizon shell screens across options pages, restored the top-aligned vanilla `Main Options` grid (removed `Horizon Settings` and `Mods` buttons), restored vanilla `Video Settings` (`Display...`, `Advanced...`, `Shaders...` beside `Weather Radius`), placed `Resolution Scale` (20–100%) next to `Fullbright` with all six safe-zone sliders under a single **Safe Zone** heading, removed the **Shaders** search box, placed **AI Agent** beside **High Contrast Block Outlines** with `AI: ON/OFF` inside **AI Agent**, kept **Touch Controls...** and **Mods Button: ON/OFF** with a wide **Extra Settings** button at the bottom of **Controls**, and restored vanilla **Skin Customization**.
- **Chat Screen Buttons & Keyboard Helper:** wired `draw_slot_touch` and `draw_chat_bar` (arrows, `Tab`, `Paste`), added `ChatScreen::set_text` / `chat_set_text` / `chat_paste` / `chat_pointer`, lifted chat above the on-screen keyboard, and wired Android IME text mirroring for chat.
- **Controls, Storage & Splash:** unified `GUI` and **Virtual Mouse** toggles, kept **Quick Keys** visible when `GUI` is hidden and exempt from global transparency, removed `config/controls/pocket` and `config/controls/classic`, migrated `touch.json` into `config/settings.json["touch"]`, stopped creating hardcoded local `default.json`, synced Android Java activities (`MainActivity`, `LauncherActivity`, `ControlEditorActivity`, `ControlsOverlayView`), replaced `MOJANG STUDIOS` splash text with the vector isometric cube logo, and removed `mojang_studios.png`.
- **Note:** `title/account.rs` updates are included, while `Mode::Account` wiring in `title.rs` and the separate `Page::Wardrobe` screen are still pending on `upgrade/26.4`.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
