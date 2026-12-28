### Changes
- Isolated Preview storage (`.minecraft.preview`) so Preview no longer migrates or opens old `26.3` (`starexx.minecraft` / `Starling` / `Horizon`) folders, preventing world `session.lock` conflicts and mixed `26.3`/`26.4.1` resource texture corruption.
- Restored RTLauncher `v0.1004` Options & Video Settings layout on `26.4.1`:
  - **Video Settings** opens the vanilla-style page with top **Display...** and **Advanced...** buttons, **Preset**, and all upstream `26.4.1` graphics features (`BetterGrass`, HDR, shaders).
  - **Controls** adds **Input device** (default `Touch`), **Touch Controls...**, **Other Controls...**, **Auto Sprint**, **In-game animations**, and **Mods Button: ON / OFF**.
  - **Touch Controls** adds **Quick Keys** (OFF by default), **Preset** selector (loads all `.json` files in `controls/`, prioritizing `default.json`), **Customize Controls...** (native Android Control Editor), sensitivity, gyroscope, opacity, analog movement, and vibration options.
  - **Mouse Settings** adds **Virtual mouse scale** and **Virtual mouse sensitivity** sliders on Android.
- Routed `entry::prepare()` startup errors to `logcat` and `diagnostics::fatal_error` so failures are never silent on Android.
- Side-by-side **Preview** build (`live.starexx.preview`, `arm64-v8a` only) — does **not** replace stable RTLauncher `v0.1004` (`26.3`).
- **World upgrade warning:** opening a `26.3` world in `26.4.1` upgrades its save format one-way (`DataVersion 5141`). Back up your worlds before testing.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
