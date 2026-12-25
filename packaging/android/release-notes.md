## RTLauncher v0.1020

### Changes
- **Repository Reorganization:**
  - Moved `crates/horizon-client/` → **`crates/android/`** (internal Rust crate package name remains `horizon-client` for compatibility with `horizon_client::` imports and native mod hooks).
  - Renamed remaining internal `starling` references across `tools/`, `tests/`, and `docs/` to **`starexx`** (including `tools/android_native_sdk.py` placeholder crate and entry module). External upstream URLs and `LICENSE` notices remain intact.
- **Android Package Rename:**
  - Changed package ID from `live.starexx.rt` → **`live.starexx`** (`packaging/android/java/live/starexx/`, `AndroidManifest.xml`, `build_apk.py`, and JNI exports in `crates/android/src/android_lib.rs`).
  - Signed with the **same release signing key**.
- **Documentation:**
  - Rewrote `README.md`, `AGENTS/index.md`, `AGENTS/tree.md`, `AGENTS/CLAUDE.md`, `AGENTS/GEMINI.md`, and root agent pointers (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`).
- **Version Bump:**
  - Bumped to **`v0.1020`** (`VERSION_CODE = 21`) for **all 4 ABIs** (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).

> **Note:** Because the Android package changed from `live.starexx.rt` to `live.starexx`, Android installs `v0.1020` as a new app ID alongside any previous `live.starexx.rt` install. Shared storage files stay intact.

---
Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
