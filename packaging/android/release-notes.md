### Changes
- Rebased the Android client onto upstream Horizon `26.4.1` (`PROTOCOL_VERSION 779`, `DataVersion 5141`, `wgpu` `31.0.1`, Rust `1.99.1`, `horizon-prepare` `OUTPUT_VERSION 6`).
- Side-by-side **Preview** build (`live.starexx.preview`, `RTLauncherPreview/`) for `arm64-v8a` only — does **not** replace stable RTLauncher `v0.1004` (`26.3`).
- First launch requires preparing Minecraft: Java Edition **`26.4.1`** game files in the preview folder (do not mix `26.3` files).
- **World upgrade warning:** opening a `26.3` world in `26.4.1` upgrades its save format one-way (`DataVersion 5141`). Back up your worlds before testing.
- Wired Android startup hooks (`AFTER_LOG`, `EventLoopBuilderExtAndroid::with_android_app`, deferred first-run setup flow), touch input and HUD overlay, Pause Menu **Mods...** toggle, **AI: ON / OFF** inside **AI Agent**, and merged `en_us.json` translations.
- Disabled dynamic native mod dylibs (`-C prefer-dynamic` / `android_native_sdk.py prepare`) on Android builds.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
