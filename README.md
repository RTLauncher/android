<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/rtlauncher-logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/rtlauncher-logo-light.svg" />
    <img src="docs/media/rtlauncher-logo-light.svg" alt="RTLauncher" width="92" />
  </picture>
</p>

<h1 align="center">RTLauncher</h1>

<p align="center">
  Minecraft: Java Edition 26.3 running natively in Rust on Android.
</p>

RTLauncher compiles directly to native machine code and renders with Vulkan instead of running the game on a Java virtual machine. First-time setup downloads a temporary Java 25 runtime once to prepare official game files on your phone; after that, playing doesn't use a JVM.

<p align="left">
  This is an unofficial, free, open-source project. It contains no Minecraft code, assets, or data. Your own legally obtained copy of Minecraft: Java Edition 26.3 is required to download game files from Mojang and join online-mode servers.
</p>

---
- **Singleplayer:** Enjoy vanilla-format worlds featuring world generation, mobs, villagers, raids, redstone, and commands. Existing 1.8–26.2 worlds upgrade automatically.
- **Multiplayer:** Connect to online multiplayer servers using your Microsoft account, Ely.by, or an offline profile. A Microsoft account is required to download official Minecraft game files and access online-mode servers.
- **Shaders & Packs:** Install Iris/OptiFine shader packs (such as Complementary, BSL, Solas, Photon, and Bliss) by placing them in `minecraft/shaderpacks`, and resource packs in `minecraft/resourcepacks`. You can also open pack ZIP files directly with RTLauncher. Customize shader resolution, settings, and FPS limits through Shader Packs.
- **Pojav-Style Touch Controls & Editor:** Enjoy familiar PojavLauncher-style touch controls with easy customization. Move, resize, restyle, or add custom buttons and joysticks directly on screen. Assign raw keyboard, mouse, and special inputs, use custom PNG images, switch between fixed and floating joysticks (with auto-sprint and hard-push forward lock), enable Hold-and-Aim on action buttons, and save layouts as JSON presets in `config/controls`.
- **Controllers:** Connect USB and Bluetooth gamepads with out-of-the-box support, customizable button bindings, and configurable radial menu settings.
- **Skins & Capes:** Import classic or slim skins and capes from device storage into `minecraft/wardrobe`, or synchronize owned capes from your account.
- **Diagnostics & Drivers:** Access logs, export diagnostic ZIP reports, reset custom GPU drivers (`arm64-v8a`), and switch between Vulkan and OpenGL ES on non-arm64 builds.

---

<p align="center">
  <a href="https://github.com/RTLauncher/android/releases"><b>Releases</b></a> ·
  <a href="https://starexx.live/#home"><b>Website</b></a> ·
  <a href="AGENTS/index.md"><b>Agents</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="GOVERNANCE.md"><b>Governance</b></a>
</p>

<sub>RTLauncher is maintained by [Ankit Mehta](https://github.com/realstarexx). The combined license terms are available in [LICENSE](LICENSE). Upstream Horizon code remains licensed under the [MIT License](LICENSES/MIT-Horizon.txt). Third-party dependencies retain their respective licenses; see [Third Party Notices](THIRD_PARTY_NOTICES.md) for details. RTLauncher is built for Android with the support of [Starling](https://github.com/starling-client/starling) and [Horizon](https://github.com/horizon-rust/horizon).</sub>

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR AFFILIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB. All Minecraft code and assets are the property of Mojang and Microsoft and are subject to the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
