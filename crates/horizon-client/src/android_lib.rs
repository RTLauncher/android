//! Horizon on Android (Starexx): the cdylib's entry points.
//!
//! The crate root of horizon-android (crates/horizon-android/Cargo.toml). Android and the JVM look
//! these up by name in the library, so they live here, in the library that is linked last; each
//! one calls `horizon_client::android`, where the game's Android hooks and its start-up are.
#![cfg(target_os = "android")]

use winit::platform::android::activity::AndroidApp;

/// NativeActivity's entry point (the manifest's `android.app.func_name`): the game of this
/// library, or of the build with native mods MainActivity loaded in its place.
///
/// # Safety
///
/// NativeActivity's call: an `ANativeActivity` and its saved state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn game_on_create(
    activity: *mut std::ffi::c_void,
    saved: *mut std::ffi::c_void,
    saved_size: usize,
) {
    // SAFETY: NativeActivity's own arguments, passed on.
    unsafe { horizon_client::android::on_create(activity, saved, saved_size) }
}

/// android-activity's entry point calls it on the game's thread.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    horizon_client::android::main(app, install_platform, start);
}

/// What the desktop's mod host installs before the engine starts (horizon-mod-host's `main_with`,
/// crates/horizon-mod-host/src/loading.rs), in its order: the engine's seal, the mods'
/// instrumentation, the engine platform socket (packages, registration data, parts, profiler) and
/// the render points. The phone starts the engine from here instead of through `main_with`, which
/// loads native libraries next to an executable the phone does not have; without these the game
/// stops at its first mod guard ("engine platform socket is not installed").
fn install_platform() -> Result<(), String> {
    horizon_pack_formats::install();
    horizon_chunk_native::install();
    mod_platform::__private::initialize()
        .map_err(|error| format!("mod instrumentation is unavailable: {error}"))?;
    horizon_engine_slots::install_platform(horizon_engine_slots::Platform {
        install_packages: mod_platform::__private::install_packages,
        install_registration_data: mod_platform::__private::install_registration_data,
        install_parts: mod_platform::__private::install_parts,
        profiler_is_enabled: mod_platform::__private::profiler::is_enabled,
        profiler_start: mod_platform::__private::profiler::start,
        profiler_stop: mod_platform::__private::profiler::stop,
        profiler_summary: mod_platform::__private::profiler::summary,
        profiler_firefox_profile: mod_platform::__private::profiler::firefox_profile,
        profiler_rotate: mod_platform::__private::profiler::rotate,
        profiler_trace_set: mod_platform::__private::profiler::trace_set,
        profiler_trace_take: mod_platform::__private::profiler::trace_take,
        profiler_set_turn: mod_platform::__private::profiler::set_turn,
    })
    .map_err(|error| error.to_string())?;
    mod_render::render::install();
    horizon_antidupe::install();
    horizon_chat_filter::install();
    Ok(())
}

/// Starts the engine without dynamic native mods (RTLauncher does not support native mods).
fn start(startup: horizon_client::entry::Startup) {
    horizon_client::entry::start(
        horizon_mod_package::runtime::Runtime::default(),
        |_native, _launch| (horizon_mod_package::selection::StartupPackages::read(&[]), ()),
        horizon_client::entry::CodeRuntime {
            refusal: |_| None,
            startup_refused: |_| false,
        },
        startup,
    );
}

/// `MainActivity.onStorage`, called on the UI thread before the game's thread starts.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onStorage(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    folder: jni::objects::JString,
) {
    if folder.is_null() {
        return;
    }
    if let Ok(folder) = env.get_string(&folder) {
        horizon_client::android::set_shared_folder(String::from(folder).into());
    }
}

/// `MainActivity.nativeDocumentResult`: the launcher's file picker answered (request 4101).
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_nativeDocumentResult(
    env: jni::JNIEnv,
    activity: jni::objects::JObject,
    request: i32,
    result: i32,
    uri: jni::objects::JString,
) {
    horizon_client::ha_launcher::document_result(env, activity, request, result, uri);
}

/// `MainActivity.onImeHeight` (packaging/android/java), called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onImeHeight(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    pixels: i32,
) {
    horizon_client::android::set_ime_height(pixels);
}

/// `MainActivity.onSafeInsets` (packaging/android/java), called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onSafeInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    horizon_client::android::set_safe_insets([left, top, right, bottom]);
}

/// `TextMirror.onMirrorEdit`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_TextMirror_onMirrorEdit(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    text: jni::objects::JString,
    cursor: i32,
    anchor: i32,
    generation: i32,
) {
    let Ok(text) = env.get_string(&text) else {
        return;
    };
    horizon_client::android::mirror_edit(String::from(text), cursor, anchor, generation);
}

/// `TextMirror.onMirrorAction`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_TextMirror_onMirrorAction(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    horizon_client::android::mirror_action();
}

/// `TextMirror.onMirrorKey`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_TextMirror_onMirrorKey(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    code: i32,
) {
    horizon_client::android::mirror_key(code);
}

/// `MainActivity.onPointerCaptureLost`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onPointerCaptureLost(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    horizon_client::android::note_pointer_capture_lost();
}

/// `MainActivity.onAlertChoice`, called on the UI thread when a native AlertDialog button is tapped.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onAlertChoice(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    id: i32,
    button: i32,
) {
    horizon_client::android::note_alert_choice(id, button);
}

/// The system diagnostics window calls this on its worker, without starting the game.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_TelemetryActivity_makeReport(
    mut env: jni::JNIEnv,
    activity: jni::objects::JObject,
    private: jni::objects::JString,
    game: jni::objects::JString,
    export: jni::sys::jboolean,
) -> jni::sys::jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let private = std::path::PathBuf::from(String::from(
                env.get_string(&private).map_err(|e| e.to_string())?,
            ));
            let game = std::path::PathBuf::from(String::from(
                env.get_string(&game).map_err(|e| e.to_string())?,
            ));
            horizon_client::android::recovery_report(
                &mut env,
                &activity,
                &private,
                &game,
                export != 0,
            )
        },
    ))
    .unwrap_or_else(|_| Err("Diagnostic worker failed".into()));
    match result {
        Ok(text) => env
            .new_string(text)
            .map_or(std::ptr::null_mut(), |text| text.into_raw()),
        Err(error) => {
            let _ = env.throw_new("java/io/IOException", error);
            std::ptr::null_mut()
        }
    }
}

/// `MainActivity.onScreenshotTaken`, called when Android detects a screenshot.
#[unsafe(no_mangle)]
extern "system" fn Java_live_starexx_MainActivity_onScreenshotTaken(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    horizon_client::android::note_screenshot_taken();
}
