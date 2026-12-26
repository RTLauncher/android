### Changes
- Detached the touch controls overlay window whenever the on-screen keyboard or `TextMirror` is active (and when hidden), fixing the Android "displaying over other apps" popup and frozen keyboard input across devices.
- Removed `FLAG_LAYOUT_NO_LIMITS` and `FLAG_FULLSCREEN` from the touch controls panel window so it stays strictly inside the app window.
- Bumped version to `0.1002` (`VERSION_CODE = 3`) for all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
