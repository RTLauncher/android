### Changes
- **Patch Update System:** added verified `RTPATCH1` (zlib-compressed `bsdiff`) binary APK patch generation and in-app patching so updates download tiny deltas from previous releases while keeping full APKs published and falling back automatically if a patch is unavailable or fails verification.
- **GUI Button & Quick Keys Refactor:** toggling **GUI** from either **Controls** (`SPECIAL_GUI`) or built-in **Quick Keys** (`Action::ToggleGui`) now uses one shared handler and never hides **Quick Keys** or its buttons. **Virtual / Special Mouse** is also unified into one shared toggle handler.
- **Accounts & First Login:** removed the blank `Done` / `Playing as` screen after creating a profile or signing in, and showed `Let's sign in to` **RTLauncher** only on first login while keeping `Choose an account type` from **Accounts**.
- **Skin Customization & Wardrobe:** moved **Wardrobe** to the bottom left of **Done** in **Skin Customization**, kept **Open Skin Folder** to the bottom left of **Done** in **Wardrobe**, merged **Skins** and **Capes** alongside the top controls without a `Capes` heading, and removed the skin viewer background box and **Auto-rotate** button.
- **Display, Video & Performance Overlay:** unified all safe-zone sliders under a single **Safe Zone** heading, added the **Screen Resolution** slider (20–100%) in **Display...**, placed **Fullbright** next to **Screen Resolution**, and removed **Full Stats** from **Performance Overlay**.
- **Controls, Extra Settings & Storage Cleanup:** added **Extra Settings** at the bottom of **Controls**, migrated/deleted legacy `config/controls/touch.json`, and removed local hardcoded `default.json` creation so controls fetch from GitHub (`controls/`).
- **Accessibility, Shaders, Realms & Splash:** placed **AI Agent** next to **High Contrast Block Outlines**, removed the **Shaders** search box, replaced `launcher` with `RTLauncher` in Realms, and replaced fallback `MOJANG STUDIOS` splash text with the app's isometric cube vector logo.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
