# Contributing to RTLauncher

Thanks for helping improve RTLauncher. This page covers where changes go, how to build and test, and the rules around code licenses and repository hygiene.

## Where Changes Belong

- **Android client & RTLauncher-specific code:** lives here — `packaging/android/` (`build_apk.py`, `AndroidManifest.xml`, `res/`, `java/live/starexx/`), `crates/android/src/android.rs`, `crates/android/src/android_lib.rs`, `crates/android/src/game/starexx/` (including `mobile_controls/touch_hud.rs`), `crates/starexx-account/`, `crates/starexx-catalog/`, and `controls/default.json`.
- **Shared game engine & vanilla parity fixes:** the main client crate lives at `crates/android/` (its Cargo package name remains `horizon-client` so `horizon_client::` imports and `crate::android` don't collide). Gameplay and rendering shared with desktop belong upstream in [Horizon](https://github.com/ludovic111/horizon) when applicable, where vanilla is the specification and parity harnesses verify behavior.

If you're using an AI coding agent, read [`AGENTS/index.md`](AGENTS/index.md) and [`AGENTS/tree.md`](AGENTS/tree.md) first.

## Building Locally

You need:
- Rust (pinned via `tools/ci/rustup_install.sh`, with `rust-src` and your target ABI)
- [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) (`3.5.4` in CI)
- Android SDK (`build-tools;35.0.0`, `platforms;android-36`, NDK `28.2.13676358`)
- JDK 25
- Python 3.10+

```sh
python3 packaging/android/build_apk.py            # build library and APK (arm64-v8a)
python3 packaging/android/build_apk.py --install  # install over adb
python3 packaging/android/build_apk.py --abi armeabi-v7a
```

The APK contains no Minecraft files. On first launch, sign in and let RTLauncher download and prepare the official files once on the device.

## Testing on a Device

When opening a pull request, mention what you tested and on which Android device and OS version.

- **JNI changes:** any `native` method added or renamed in `packaging/android/java/live/starexx/*.java` must match its `Java_live_starexx_*` export in `crates/android/src/android_lib.rs`.
- **Dialogs & UI:** use `Md2Dialog.light` / `Md2Dialog.dark` for Android dialogs and system `sans-serif` fonts in Android views. Keep `ControlEditorActivity` free of click sounds.
- **Launch arguments:** placing a `horizon-args.txt` file in the app's private files passes extra arguments or `NAME=value` environment variables at startup (remove it afterward).

## Code Licensing Rules

This repository combines code under **PolyForm Shield 1.0.0 + Starling Additional Terms 1.0** (Starling-derived code and modifications to it) and the **MIT License** (upstream Horizon and listed third-party imports). See [LICENSE](LICENSE) for the full combined text.

Only submit original code written by you, or code from projects whose license allows incorporation:

- **Allowed permissive licenses:** MIT, MIT-0, BSD-2-Clause, BSD-3-Clause, 0BSD, ISC, zlib, Apache-2.0, Unlicense, and CC0-1.0.
- **Off limits (do not read, copy, or translate):** GPL, LGPL, AGPL, MPL, EPL, other PolyForm projects, CC BY/BY-SA/BY-NC, "source available" licenses, All Rights Reserved projects, and OpenJDK source (Java's standard library is GPL-2.0; implement against Javadocs or permissive sources instead).
- **Attribution:** keep original copyright/license headers on copied or adapted files, add an entry in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (and `LICENSES/IMPORTS` where applicable), and note the source, commit, and license in your pull request.

## Never Commit Secrets or Game Files

- Never commit keystores, signing passwords, or tokens.
- Never commit Mojang jars, assets, decompiled source, or prepared resources (`.local/`). Enable the repo hook to enforce this locally:

```sh
git config core.hooksPath .githooks
```

## Before Opening a Pull Request

```sh
python3 tools/pr_ready.py
```

Keep pull requests focused, avoid unrelated churn, and write clear English commit messages. Version bumps in `packaging/android/build_apk.py` follow `v0.1{major}{minor}{fix}` (no separator) with an incrementing `VERSION_CODE`.
