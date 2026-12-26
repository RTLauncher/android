### Changes
- Applied the `#F0323E` red accent to Material switches, sliders, checkboxes, and mapping radio buttons in the Controls Editor, changed the editor sidebar background to `#111111`, and removed the `./` prefix when saving a control file.
- Updated control preset fetching to import every valid `.json` file from the repository's `controls/` folder (with `default.json` prioritized as default and listed first in the picker).
- Disabled **Quick Keys** by default.
- Locked input mode to **Touch** by default with no automatic controller or keyboard/mouse switching; hardware controllers are now polled only when **Controller** is explicitly selected.
- Switched remaining Android popups and the update download progress dialog to dark Material Design 2 `AlertDialog`s with regular sans-serif body text and in-place progress updates.
- Fixed inventory item selection flicker by placing the cursor on the picked slot immediately, preserving the cursor during slot hit-testing, and preventing duplicate tooltips or cursor mutation during draw.
- Bumped version to `0.1003` (`VERSION_CODE = 4`) for all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
