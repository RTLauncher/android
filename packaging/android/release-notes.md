### Changes
- **Download & Update Popups:** replaced `Minecraft 26.3` / `Mojang servers` with `RTLauncher` / `servers` in the download prompt, updated the Update dialog buttons to **PATCH NOTES**, **NOT NOW**, and **UPDATE**, and added a **Patch Notes** popup showing the release title and auto-trimmed description (without markdown, `Changes` header, or footer notice) with **CLOSE** and **UPDATE** buttons.
- **Mods Screen:** added a **Mod Details** button to the left of **Done** that stays disabled until a mod is selected.
- **Quick Keys & Virtual Mouse:** added **Custom HUD** (closes Quick Keys and opens the Controls Editor) and **Res: <current>%** (cycles down by 10%, wrapping back to 100% after 20%), removed **LMB** / **RMB** buttons when Mouse is active, and restricted the virtual mouse pointer strictly to menus.
- **Video Settings, Controls & Controller Layout:** renamed **Power** to **Performance** in **Video Settings > Advanced**, moved **Performance Overlay** next to **Battery Mode**, widened **Calibrate**, **Opaque Ice**, and **Copper Golem Statues**, placed **Extra Settings** and **Input Device** in one top row in **Controls**, and enforced single-button rows at full width (310 px) and paired rows at 150 px each.
- **Wardrobe Screen:** simplified the top layout into three minimal rows (**Auto-Rotate** | **Model**, **Skin** | **Import Skin**, **Capes** | **Import Cape**), disabling **Import Skin** for `Ely.by`/`Default` and **Import Cape** for `Account`/`Hidden`.
- **Telemetry Tools:** added two-per-row test and utility buttons (**All App Screens Test**, **All PopUps Test**, **All URL Test**, **All Data Tests**, **All Functions Test**, **Patch Notes**, **Accept Pre-release**, **App Details**, **Force Update Check**, **Strings Edit**, **UI Layer**, and **View Live Logs**).
- **Control Editor & Agent Docs:** switched color values and labels from `#` to `0x` (still parsing legacy `#` JSON files), and moved `.claude/skills/vanilla-parity/SKILL.md` to `AGENTS/vanilla-parity/SKILL.md` referenced from `AGENTS/CLAUDE.md`.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
