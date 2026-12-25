# RTLauncher

Minecraft: Java Edition 26.3 running natively in Rust on Android.

RTLauncher compiles directly to native machine code and renders with Vulkan instead of running the game on a Java virtual machine. First-time setup downloads a temporary Java 25 runtime once to prepare official game files on your phone; after that, playing doesn't use a JVM.

This is an unofficial, free, open-source project. It contains no Minecraft code, assets, or data.

## What You Can Do

- **Singleplayer:** Vanilla-format worlds with world generation, mobs, villagers, raids, redstone, and commands. Existing 1.8–26.2 worlds upgrade automatically.
- **Multiplayer:** Join servers using a Microsoft account (required to download Mojang files and play on online-mode servers), Ely.by, or an offline profile.
- **Shaders & Packs:** Drop Iris/OptiFine shader packs (such as Complementary, BSL, MakeUp, Photon, and Bliss) into `minecraft/shaderpacks/` and resource packs into `minecraft/resourcepacks/`, or open pack ZIPs directly with RTLauncher. Shader resolution, options, and FPS limits live in Video Settings > Shader Packs.
- **Touch Controls & Editor:** Move, resize, restyle, or add custom buttons and joysticks directly on screen, assign raw keyboard/mouse/special inputs, use custom PNG images, switch between fixed and floating joysticks (with auto-sprint and hard-push forward lock), enable Hold-and-Aim on action buttons, and save layouts as JSON presets in `config/controls/`.
- **Controllers:** USB and Bluetooth gamepads work out of the box with customizable bindings and radial menu settings.
- **Skins & Capes:** Import classic or slim skins and capes from device storage into `minecraft/wardrobe/`, or sync owned capes from your account.
- **Diagnostics & Drivers:** View logs, export local diagnostic ZIP reports, reset custom GPU drivers (`arm64-v8a`), and switch between Vulkan and OpenGL ES on non-arm64 builds.

## Requirements

- **Android:** 8.0 (API 26) or newer
- **Architectures:** `arm64-v8a` (primary), `armeabi-v7a`, `x86_64`, `x86`
- **Graphics:** Vulkan required on `arm64-v8a`; optional on other ABIs
- **Storage:** About 1.5–2 GB free
- **Account:** Your own legally obtained copy of Minecraft: Java Edition 26.3 to download game files from Mojang and join online-mode servers

## Installing

1. Download the `rtlauncher-v<version>_<abi>.apk` for your phone (usually `arm64-v8a`) from the [Releases](https://github.com/RTLauncher/android/releases) page.
2. Open the APK and allow installation from your browser or file manager.
3. Grant storage access and sign in with Microsoft, Ely.by, or an offline profile.
4. Wait once while game files are downloaded and prepared on your device.

**Package ID:** `live.starexx`  
**Version format:** `v0.1{major}{minor}{fix}` (e.g., `v0.1000`, `v0.1010`).

## Storage Layout

When storage permission is granted, files are stored in:

- `minecraft/` — `assets`, `worlds`, `shaderpacks`, `resourcepacks`, `datapack`, `wardrobe`, `mods`, `screenshots`
- `config/controls/` — saved control presets (`default.json`, `active.txt`, `images/`)
- `diagnostic/` — `reports`, `logs`, `benchmark`
- `cache/` — `terrains`

## Building from Source

You need Rust (pinned via `tools/ci/rustup_install.sh`), `cargo-ndk` (`3.5.4` in CI), Android SDK (`build-tools;35.0.0`, `platforms;android-36`), NDK `28.2.13676358`, JDK 25, and Python 3.10 or newer.

```sh
git clone https://github.com/RTLauncher/android.git
cd android
python3 packaging/android/build_apk.py
```

The built APK is written to `target/android/rtlauncher-v<VERSION_NAME>_<ABI>.apk`.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for code guidelines and device testing notes. Contributor and AI-agent documentation lives in [`AGENTS/`](AGENTS/index.md).

## License

Maintained by Ankit Mehta ([`realstarexx`](https://github.com/realstarexx)).

Based on [Starling](https://github.com/starling-client/starling). Full combined license terms and upstream notices are in [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
