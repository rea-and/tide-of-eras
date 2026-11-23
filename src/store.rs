//! The one paid unlock: Chapter 1 is free, one purchase opens Chapters 2-4.
//!
//! - Android: Google Play Billing, via `Billing.java` (platforms/android/java) over JNI. The result
//!   is cached in the app's files dir so the game stays unlocked offline; it is cleared again if
//!   Play later reports the unlock as not owned (e.g. a refund).
//! - Desktop: the full game, always unlocked. `TOE_LOCKED=1` simulates a locked Android build with a
//!   fake store (purchases succeed after a second) for testing the store screen.
use std::sync::Mutex;

#[derive(Clone, Debug, Default)]
pub struct Status {
    /// connected to the store
    pub ready: bool,
    /// no store on this device (not installed from Play, no Play Store, not signed in...)
    pub unavailable: bool,
    pub owned: bool,
    /// a purchase is waiting for payment (e.g. cash at a shop)
    pub pending: bool,
    /// localised price, e.g. "€4,99" (empty until the store answers)
    pub price: String,
    /// one-off message from the store ("Purchase cancelled.")
    pub message: String,
}

static STATUS: Mutex<Option<Status>> = Mutex::new(None);
static CODE: Mutex<String> = Mutex::new(String::new());

/// A price the pixel font can draw: non-breaking spaces become spaces, and if a symbol has no glyph
/// the number is shown with the ISO currency code ("19,99 PLN").
pub fn display_price(price: &str, has_glyph: impl Fn(char) -> bool) -> String {
    let p: String = price.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    if p.chars().all(|c| c == ' ' || has_glyph(c)) {
        return p.trim().to_string();
    }
    let num: String = p.chars().filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).collect();
    let code = CODE.lock().map(|c| c.clone()).unwrap_or_default();
    format!("{num} {code}").trim().to_string()
}

fn cache_path() -> std::path::PathBuf {
    crate::platform::data_dir().join("unlock.dat")
}

/// The offline cache (Android only; the desktop simulation never touches real files).
fn cached() -> bool {
    cfg!(target_os = "android") && std::fs::read_to_string(cache_path()).is_ok_and(|s| s.trim() == "full_game")
}

/// Is the full game (Chapters 2-4) available?
pub fn unlocked() -> bool {
    if !locked_build() {
        return true;
    }
    STATUS.lock().ok().and_then(|s| s.as_ref().map(|s| s.owned)).unwrap_or(false) || cached()
}

/// Does this build sell the unlock at all? (Android; desktop only with TOE_LOCKED=1.)
pub fn locked_build() -> bool {
    cfg!(target_os = "android") || sim::enabled()
}

/// Ask the store for news. Cheap; call it every frame while the store screen is open and now
/// and then otherwise (the first call starts connecting).
pub fn poll() -> Status {
    let mut st = if cfg!(target_os = "android") { backend::poll() } else { sim::poll() };
    if let Some(st) = &mut st {
        // remember the answer for offline launches
        if cfg!(target_os = "android") && st.owned && !cached() {
            let _ = std::fs::write(cache_path(), "full_game\n");
        } else if st.known_not_owned() && cached() {
            let _ = std::fs::remove_file(cache_path());
        }
        if cached() {
            st.owned = true;
        }
    }
    let st = st.unwrap_or_default();
    // Billing sends "€4,99~EUR"; keep the formatted price, show the code instead of unknown symbols
    let mut st = st;
    if let Some((shown, code)) = st.price.clone().split_once('~') {
        st.price = shown.to_string();
        CODE.lock().map(|mut c| *c = code.to_string()).ok();
    }
    if let Ok(mut g) = STATUS.lock() {
        let mut keep = st.clone();
        keep.message.clear();
        *g = Some(keep);
    }
    st
}

pub fn buy() {
    if cfg!(target_os = "android") {
        backend::command("buy")
    } else {
        sim::buy()
    }
}

pub fn restore() {
    if cfg!(target_os = "android") {
        backend::command("restore")
    } else {
        sim::restore()
    }
}

impl Status {
    fn known_not_owned(&self) -> bool {
        KNOWN.load(std::sync::atomic::Ordering::Relaxed) && !self.owned
    }
}

static KNOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Billing.poll()'s answer: "state|owned|known|pending|price|message".
#[allow(dead_code)]
fn parse(s: &str) -> Status {
    let p: Vec<&str> = s.splitn(6, '|').collect();
    let get = |i: usize| p.get(i).copied().unwrap_or("");
    KNOWN.store(get(2) == "1", std::sync::atomic::Ordering::Relaxed);
    Status {
        ready: get(0) == "1",
        unavailable: get(0) == "2",
        owned: get(1) == "1",
        pending: get(3) == "1",
        price: get(4).to_string(),
        message: get(5).to_string(),
    }
}

#[cfg(target_os = "android")]
mod backend {
    use macroquad::miniquad::native::android::{self, ndk_sys};
    use std::ffi::{CStr, CString};

    /// Must match PACKAGE in platforms/android/build.sh.
    const CLASS: &str = "com.tideoferas.game.Billing";
    static mut CLS: ndk_sys::jclass = std::ptr::null_mut();

    unsafe fn clear_exception(env: *mut ndk_sys::JNIEnv) -> bool {
        unsafe {
            if (**env).ExceptionCheck.unwrap()(env) != 0 {
                (**env).ExceptionClear.unwrap()(env);
                return true;
            }
        }
        false
    }

    /// The Billing class, loaded through the activity's class loader (FindClass on a native
    /// thread only sees system classes).
    unsafe fn class(env: *mut ndk_sys::JNIEnv) -> ndk_sys::jclass {
        unsafe {
            if !CLS.is_null() {
                return CLS;
            }
            if android::ACTIVITY.is_null() {
                return std::ptr::null_mut();
            }
            let e = &**env;
            let act_cls = e.GetObjectClass.unwrap()(env, android::ACTIVITY);
            let m = e.GetMethodID.unwrap()(env, act_cls, c"getClassLoader".as_ptr(), c"()Ljava/lang/ClassLoader;".as_ptr());
            let loader = e.CallObjectMethod.unwrap()(env, android::ACTIVITY, m);
            if clear_exception(env) || loader.is_null() {
                return std::ptr::null_mut();
            }
            let loader_cls = e.GetObjectClass.unwrap()(env, loader);
            let load = e.GetMethodID.unwrap()(env, loader_cls, c"loadClass".as_ptr(), c"(Ljava/lang/String;)Ljava/lang/Class;".as_ptr());
            let name = CString::new(CLASS).unwrap();
            let jname = e.NewStringUTF.unwrap()(env, name.as_ptr());
            let cls = e.CallObjectMethod.unwrap()(env, loader, load, jname);
            if clear_exception(env) || cls.is_null() {
                return std::ptr::null_mut();
            }
            CLS = e.NewGlobalRef.unwrap()(env, cls) as _;
            CLS
        }
    }

    pub fn poll() -> Option<super::Status> {
        unsafe {
            let env = android::attach_jni_env();
            let cls = class(env);
            if cls.is_null() {
                return None;
            }
            let e = &**env;
            let m = e.GetStaticMethodID.unwrap()(env, cls, c"poll".as_ptr(), c"(Landroid/app/Activity;)Ljava/lang/String;".as_ptr());
            if clear_exception(env) || m.is_null() {
                return None;
            }
            let s = e.CallStaticObjectMethod.unwrap()(env, cls, m, android::ACTIVITY);
            if clear_exception(env) || s.is_null() {
                return None;
            }
            let chars = e.GetStringUTFChars.unwrap()(env, s, std::ptr::null_mut());
            let text = String::from_utf8_lossy(CStr::from_ptr(chars).to_bytes()).into_owned();
            e.ReleaseStringUTFChars.unwrap()(env, s, chars);
            e.DeleteLocalRef.unwrap()(env, s);
            Some(super::parse(&text))
        }
    }

    pub fn command(what: &str) {
        unsafe {
            let env = android::attach_jni_env();
            let cls = class(env);
            if cls.is_null() {
                return;
            }
            let e = &**env;
            let m = e.GetStaticMethodID.unwrap()(env, cls, c"command".as_ptr(), c"(Ljava/lang/String;)V".as_ptr());
            if clear_exception(env) || m.is_null() {
                return;
            }
            let w = CString::new(what).unwrap();
            let jw = e.NewStringUTF.unwrap()(env, w.as_ptr());
            e.CallStaticVoidMethod.unwrap()(env, cls, m, jw);
            clear_exception(env);
            e.DeleteLocalRef.unwrap()(env, jw);
        }
    }
}

#[cfg(not(target_os = "android"))]
mod backend {
    pub fn poll() -> Option<super::Status> {
        None
    }
    pub fn command(_: &str) {}
}

/// Desktop stand-in for testing the store flow (TOE_LOCKED=1; TOE_LOCKED=nostore for "no Play Store").
mod sim {
    use std::sync::Mutex;
    use std::time::Instant;

    static STATE: Mutex<(bool, Option<Instant>, String)> = Mutex::new((false, None, String::new()));

    pub fn enabled() -> bool {
        !cfg!(target_os = "android") && std::env::var("TOE_LOCKED").is_ok_and(|v| !v.is_empty() && v != "0")
    }

    pub fn poll() -> Option<super::Status> {
        if !enabled() {
            return None;
        }
        let nostore = std::env::var("TOE_LOCKED").is_ok_and(|v| v == "nostore");
        let mut s = STATE.lock().ok()?;
        if let Some(t) = s.1 {
            if t.elapsed().as_secs_f32() > 1.0 {
                s.0 = true;
                s.1 = None;
            }
        }
        let st = super::Status { ready: !nostore, unavailable: nostore, owned: s.0, pending: s.1.is_some(), price: if nostore { String::new() } else { "€4.99".into() }, message: std::mem::take(&mut s.2) };
        super::KNOWN.store(!nostore, std::sync::atomic::Ordering::Relaxed);
        Some(st)
    }

    pub fn buy() {
        if let Ok(mut s) = STATE.lock() {
            s.1 = Some(Instant::now());
        }
    }

    pub fn restore() {
        if let Ok(mut s) = STATE.lock() {
            s.2 = if s.0 { String::new() } else { "No previous purchase found on this account.".into() };
        }
    }
}
