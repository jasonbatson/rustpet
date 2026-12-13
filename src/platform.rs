//! The few things that differ between desktop and Android: where saves go,
//! and what leaving the game means.
//!
//! Phase 3 of the multiplatform plan moves these behind a `Platform` trait.

use std::path::PathBuf;

/// The folder saves live in.
///
/// Desktop: `$XDG_DATA_HOME/rustpet`, falling back to
/// `~/.local/share/rustpet`. Android: the app's private internal storage
/// (`/data/data/<package>/files`), asked of the activity.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        android::files_dir()
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("rustpet")
    }
}

/// Whether the game can end its own process. Android apps don't quit
/// themselves; they go to the background and the system ends them later.
pub const CAN_QUIT: bool = cfg!(not(target_os = "android"));

/// Leave the game without quitting: on Android, send the app to the
/// background as the home button would. Does nothing elsewhere.
pub fn hide() {
    #[cfg(target_os = "android")]
    android::move_task_to_back();
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
    use macroquad::miniquad::{call_bool_method, call_object_method, get_utf_str};
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// `Activity.getFilesDir()`, looked up once.
    pub fn files_dir() -> PathBuf {
        static DIR: OnceLock<PathBuf> = OnceLock::new();
        DIR.get_or_init(|| unsafe {
            let env = attach_jni_env();
            let file = call_object_method!(env, ACTIVITY, "getFilesDir", "()Ljava/io/File;");
            assert!(!file.is_null(), "getFilesDir returned null");
            let path = call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
            PathBuf::from(get_utf_str!(env, path))
        })
        .clone()
    }

    /// `Activity.moveTaskToBack(true)`.
    pub fn move_task_to_back() {
        unsafe {
            let env = attach_jni_env();
            call_bool_method!(env, ACTIVITY, "moveTaskToBack", "(Z)Z", 1 as std::ffi::c_int);
        }
    }
}
