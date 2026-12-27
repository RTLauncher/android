# GEMINI.md (RTLauncher)

Read [`index.md`](index.md) and [`tree.md`](tree.md) first.

## Workflow & Environment Notes
- On storage-constrained devices (e.g. Termux), use shallow blobless sparse checkouts (`git clone --depth 1 --filter=blob:none --sparse`) and delete temporary checkouts only **after** `git push` exits 0.
- Never run `git grep ... HEAD` on a blobless clone (it triggers full object downloads). Use local `grep` on checked-out files or single-file `gh api` calls.
- Never commit keystores, passwords, or Mojang game files (`.local/`).
- Push only to `RTLauncher/android` (`main` and `v*` tags) once the new repository is created and confirmed.

## Architecture Guardrails
- `crates/android/` holds the main client crate (`package.name = "horizon-client"` intentionally kept).
- Android package is `live.starexx` (`packaging/android/java/live/starexx/`, JNI prefix `Java_live_starexx_`).
- Internal branding uses `Starexx` / `starexx` (not `Starling`); keep real external upstream URLs (`starling-client/*`, `ludovic111/horizon`) and `LICENSE` notices intact.
- Use `Md2Dialog` for all Android `AlertDialog`s; keep `Monocraft` out of app UI (`Geist` in Rust UI, `sans-serif` in Android views).
- Version bumps follow `v0.1{major}{minor}{fix}` in `packaging/android/build_apk.py` with incrementing `VERSION_CODE`.
- Verify all modified Rust/Java delimiters, Python syntax, `Cargo.toml` / `include_str!` / `include_bytes!` paths, `AndroidManifest.xml` class names, and JNI exports before pushing.
- Report CI status honestly — never claim a GitHub Actions build passed until `gh run list` / `gh run view` shows `"conclusion": "success"`.
