//! Platform differences live here, so the rest of the game stays portable:
//! where saves go, whether the device is touch-first, and how quitting works.
use std::path::PathBuf;

/// Phones and tablets: touch controls on, no window/fullscreen options, no "Quit" on the title screen.
pub const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Writable per-user directory for saves and settings (created if missing).
pub fn data_dir() -> PathBuf {
    let p = data_dir_impl();
    let _ = std::fs::create_dir_all(&p);
    p
}

#[cfg(target_os = "macos")]
fn data_dir_impl() -> PathBuf {
    home().join("Library/Application Support/TideOfEras")
}

#[cfg(target_os = "windows")]
fn data_dir_impl() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home).join("TideOfEras")
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "ios"))))]
fn data_dir_impl() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("tide-of-eras")
}

#[cfg(target_os = "android")]
fn data_dir_impl() -> PathBuf {
    android_files_dir().unwrap_or_else(|| PathBuf::from("/data/data/com.tideoferas.game/files"))
}

#[cfg(target_os = "ios")]
fn data_dir_impl() -> PathBuf {
    home().join("Library/Application Support")
}

#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    // Context.getFilesDir().getAbsolutePath() through JNI
    use macroquad::miniquad::native::android::{self, ndk_utils};
    unsafe {
        let env = android::attach_jni_env();
        if android::ACTIVITY.is_null() {
            return None;
        }
        let file = ndk_utils::call_object_method!(env, android::ACTIVITY, "getFilesDir", "()Ljava/io/File;");
        if file.is_null() {
            return None;
        }
        let path = ndk_utils::call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
        if path.is_null() {
            return None;
        }
        Some(PathBuf::from(ndk_utils::get_utf_str!(env, path)))
    }
}

#[allow(dead_code)]
fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// Leave the app. On Android the activity has to be torn down from the native side.
pub fn exit() -> ! {
    std::process::exit(0)
}
