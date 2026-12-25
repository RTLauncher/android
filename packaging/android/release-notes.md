### Changes
- Hardened Android keyboard input (`TextMirror`) and fixed intermittent crashes when typing, opening, or dismissing the keyboard.
- Fixed a per-frame JNI local reference leak in the touch controls overlay (`update_controls_overlay`) that could crash the game after extended play.
- Prevented the keyboard from closing immediately before Android finishes reporting its height.
- Fixed the Cancel and Back buttons during Microsoft login to return to **Choose an account type** instead of **Accounts**.
- Bumped version to `0.1001` (`VERSION_CODE = 2`) for all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
