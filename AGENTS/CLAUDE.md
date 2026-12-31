# CLAUDE.md (RTLauncher)

Read [`index.md`](index.md) and [`tree.md`](tree.md) first.
Skill reference: [`AGENTS/vanilla-parity/SKILL.md`](vanilla-parity/SKILL.md).

## Quick Conventions
- **App:** `RTLauncher` (`live.starexx`), version format `v0.1{major}{minor}{fix}` (no separator).
- **Main client path:** `crates/android/` (Cargo package name remains `horizon-client`).
- **Java sources:** `packaging/android/java/live/starexx/` — use `Md2Dialog.light` / `Md2Dialog.dark` for all dialogs and system `sans-serif` font in Android views (no Monocraft).
- **Touch controls:** `ControlsOverlayView.java` renders natively above Vulkan; `ControlEditorActivity.java` stays silent (`setSoundEffectsEnabled(false)`), `#99333333` backdrop with 5px blur on API 31+, solid `#333333` sidebar.
- **JNI sync:** any `native` method change in `packaging/android/java/live/starexx/*.java` must match `Java_live_starexx_*` in `crates/android/src/android_lib.rs`.
- **Assets & builds:** `crates/horizon-client-core/src/lang.rs` and `crates/horizon-client-render/src/hud.rs` include files from `../../android/assets/...`. Update relative paths whenever moving files.
- **Release & signing:** push tags `v0.1xxx` only to `RTLauncher/android`. Never commit keystores or print passwords.
- **Never commit** Mojang files (`.local/`). Respect `LICENSE` (PolyForm Shield + Starling Additional Terms 1.0) and Horizon's MIT notice.
