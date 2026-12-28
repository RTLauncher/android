<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/rtlauncher-logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/rtlauncher-logo-light.svg" />
    <img src="docs/media/rtlauncher-logo-light.svg" alt="RTLauncher" width="112" />
  </picture>
</p>

<h1 align="center">RTLauncher</h1>

<p align="center">
  Minecraft: Java Edition 26.3 running natively in Rust on Android.
</p>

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

## Storage Layout

When storage permission is granted, files are stored in:

- `minecraft/` — `assets`, `worlds`, `shaderpacks`, `resourcepacks`, `datapack`, `wardrobe`, `mods`, `screenshots`
- `config/controls/` — saved control presets (`default.json`, `active.txt`, `images/`)
- `diagnostic/` — `reports`, `logs`, `benchmark`
- `cache/` — `terrains`

<br>

<p align="center">
  <a href="https://github.com/RTLauncher/android/releases"><b>Releases</b></a> ·
  <a href="docs/README.md"><b>Developer docs</b></a> ·
  <a href="AGENTS/index.md"><b>Agents</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="GOVERNANCE.md"><b>Governance</b></a>
</p>

<sub>RTLauncher is maintained by Ankit Mehta ([realstarexx](https://github.com/realstarexx)). Combined license terms are in [LICENSE](LICENSE); upstream Horizon code stays under the [MIT licence](LICENSES/MIT-Horizon.txt). Dependencies keep their own licences — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Built for Android on top of [Starling](https://github.com/starling-client/starling) and [Horizon](https://github.com/horizon-rust/horizon).</sub>

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
