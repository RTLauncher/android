# RTLauncher — Agent Index

Start here before editing the repository.

## Identity & Constants
- **App name:** `RTLauncher` (`LAUNCHER_NAME = "rtlauncher"`)
- **Android package:** `live.starexx` (`packaging/android/java/live/starexx/`)
- **Version scheme:** `v0.1(000 + n)` — increments by `+1` each release (`v0.1000`, `v0.1001`, `v0.1002`, ...) in `packaging/android/build_apk.py`
- **Target repo:** `RTLauncher/android` (`main` branch, `v*` release tags)
- **ABIs:** `arm64-v8a` (primary, Vulkan required, native-mod dylibs + `libadrenotools`), `armeabi-v7a`, `x86_64`, `x86`

## Key Documentation
- [`tree.md`](tree.md) — actual directory layout of crates, Android Java sources, packaging, workflows, and tools
- [`CLAUDE.md`](CLAUDE.md) — concise rules for Claude Code agents
- [`GEMINI.md`](GEMINI.md) — concise rules for Gemini / Antigravity agents
- [`../README.md`](../README.md) — user-facing overview, requirements, build command, and credits/license
- [`../CONTRIBUTING.md`](../CONTRIBUTING.md) — contributor guidelines, device testing, and licensing rules
- Shared config, controls, branding, and conventions live in [`RTLauncher/shared`](https://github.com/RTLauncher/shared) (`config/rtlauncher.json`, `controls/default.json`, `agents/conventions.md`).

## Where Things Live
| Area | Path | Notes |
| --- | --- | --- |
| Main client crate | `crates/android/` | Cargo package name stays `horizon-client` (so `horizon_client::` and `crate::android` don't collide). |
| Android cdylib entry | `crates/horizon-android/` | Points `lib.path` to `../android/src/android_lib.rs`. |
| JNI exports | `crates/android/src/android_lib.rs` | Exported as `Java_live_starexx_*`; must match `native` methods in `packaging/android/java/live/starexx/*.java`. |
| Starexx game modules | `crates/android/src/game/starexx/` | Auto-discovered by `.game-area` (`crates/horizon-game-discovery`). |
| Touch HUD (Rust side) | `crates/android/src/game/starexx/mobile_controls/touch_hud.rs` | Analog joystick (`PadState`), auto-sprint, forward lock, `Aim` toggle, overlay JNI sync. |
| Accounts & downloads | `crates/starexx-account/` | Microsoft, Ely.by, offline profiles, Mojang file pins, Java 25 setup runtime. |
| Mod catalog | `crates/starexx-catalog/` | Headless catalog search/install helpers. |
| Updater & release rules | `crates/android/src/starexx_releases.rs` | Checks `RTLauncher/android`, matches `rtlauncher-v{version}_{abi}.apk`. |
| Options / Menus UI | `crates/horizon-client-render/src/options_ui.rs` | Vanilla-style Options screens (Radial, PackOptions, Video, Controls). |
| UI Theme / Fonts | `crates/horizon-theme/` | Uses `Geist` / `Geist Mono` (`Monocraft` removed from app UI). |
| Android Java UI | `packaging/android/java/live/starexx/` | `MainActivity`, `GameActivity`, `LauncherActivity`, `ControlEditorActivity`, `ControlsOverlayView`, `Md2Dialog`, `TelemetryActivity`, etc. |
| APK builder | `packaging/android/build_apk.py` | Sets `APPLICATION_ID`, `LAUNCHER_NAME`, `LABEL`, `VERSION_NAME`, `VERSION_CODE`. |
| CI & Releases | `.github/workflows/android.yml` | Manual-only (`workflow_dispatch`) build for all 4 ABIs; publishes releases on `v*` tags or when `publish_release` is enabled using the `release` environment signing secrets. |
| Default touch layout | `controls/default.json` | Canonical copy is `RTLauncher/shared/controls/default.json` (fetched by Control Editor); this mirror stays for already-installed `v0.1006` builds. |

## Hard Rules
- **Never commit** keystores, signing passwords, or Mojang game files/assets/jars.
- **Never push** to upstream `starling-client/starling` or `ludovic111/horizon`.
- **Keep signing secrets unchanged:** `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEY_ALIAS`, `ANDROID_STORE_PASSWORD`, `ANDROID_KEY_PASSWORD`.
- **Preserve external URLs & legal notices:** do not rewrite real upstream URLs (`starling-client/starling`, `starling-client/mod-builds`, `ludovic111/horizon`, `build-server.txt`) or Starling's `LICENSE` required notice.
- **Keep `.local/horizon-client` unchanged:** that is the local prepared-resources folder name, not `crates/android`.
- **Always validate before pushing:** verify every Java `native` method matches `android_lib.rs`, `AndroidManifest.xml` classes exist, all `Cargo.toml` / `include_str!` / `include_bytes!` paths resolve to `crates/android`, and `build_apk.py` parses cleanly.
- **CI honesty:** never claim a build succeeded until GitHub Actions reports `"conclusion": "success"`.
