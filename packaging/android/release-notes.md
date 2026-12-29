### Changes
- **Accounts & First Login:** removed the blank `Done` / `Playing as` screen after creating a profile or signing in (in both first-launch setup and the title **Accounts** screen), and showed `Let's sign in to` **RTLauncher** only on first login while keeping `Choose an account type` when opened from **Accounts**.
- **Skin Customization & Wardrobe:** moved the **Wardrobe** button to the bottom left of **Done** in **Skin Customization**, kept **Open Skin Folder** to the bottom left of **Done** in **Wardrobe**, merged **Skins** and **Capes** alongside the top controls with no `Capes` heading, and removed the skin viewer background box and **Auto-rotate** button.
- **Display, Video & Performance Overlay:** unified all safe-zone sliders under a single **Safe Zone** heading, added the **Screen Resolution** slider (20–100%) in **Display...**, placed **Fullbright** directly to the right of **Screen Resolution**, and removed **Full Stats** from the **Performance Overlay** cycle.
- **Controls, Extra Settings & Storage Cleanup:** added a wide **Extra Settings** button at the bottom of **Controls** opening all extra settings not already directly accessible elsewhere, fixed the **Virtual / Special Mouse** (`SPECIAL_MOUSE` / `VIRTUAL_MOUSE`) toggle button, exempted **Quick Keys** and the **GUI** button from global controls transparency, migrated and deleted legacy `config/controls/touch.json` automatically, and removed local hardcoded `default.json` creation so controls are fetched directly from GitHub (`controls/`).
- **Accessibility:** placed the **AI Agent** button directly to the right of **High Contrast Block Outlines**.
- **Shaders Screen:** removed the search box.
- **Realms:** replaced `launcher` with `RTLauncher` in the sign-in notice.
- **Splash Screen:** replaced the fallback `MOJANG STUDIOS` text with the app's isometric cube vector logo before game files load.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
