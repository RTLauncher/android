### Changes
- **3D Title Edition Banner:** ported the 3D `RUST EDITION` title banner renderer (`rust_edition.obj`) from Horizon 26.4.1 into 26.3, shaded from the player's own `edition.png` palette.
- **No Bundled Mojang Logo PNGs:** removed shipped `mojang_studios.png` / `mojangstudios.png` files; the splash screen renders in code until the player's own game files are loaded.
- **Controls Storage Cleanup:** stopped creating legacy `config/controls/pocket`, `config/controls/classic`, and `config/controls/touch.json`; active touch settings now live in `config/settings.json` under `"touch"`, `touch-layout.json` stays in `config/controls`, and `horizon-controller.txt` is renamed to `controller.txt` (with legacy read fallback).
- **Skin Customization & Wardrobe:** moved the 3D skin preview, **Import Skin**, **Import Cape**, **Ely.by Skins**, skin **Model** selector, and **Open Skin Folder** into a dedicated **Wardrobe** screen; removed the `Account:` button from **Skin Customization** and centered the normal buttons (2 per row).
- **Online Options:** the **Accounts** button now shows the selected account (`Accounts (<SelectedAccount>)`).
- **Ely.by Sign-in:** aligned the bottom **Back** button width with the **Log in** / **Register** row to fix the three-button layout inconsistency.
- **Controls Editor:** added a dark Material Design 2 unsaved-changes confirmation alert (**Save** / **Discard** / **Cancel**) when exiting without saving.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
