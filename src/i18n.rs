//! Translations. English text in the code is the key: `tr("Items")` returns the current language's
//! text for it (or the English itself). The font calls `tr` on everything it draws, so most strings
//! need no code changes; text built with `format!` uses `trf` instead.
//!
//! Files: lang/en.txt is the catalog (tools/i18n_extract.py), lang/<code>.txt the translations,
//! one `@<fnv1a-32 of the English> <text>` line per string, embedded at build time (build.rs).
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

mod files {
    include!(concat!(env!("OUT_DIR"), "/lang_files.rs"));
}

/// Every language the game can offer, in menu order: (code, name in that language).
/// Only those with a translation file are offered (plus English).
pub const ALL: &[(&str, &str)] = &[
    ("en", "English"),
    ("es", "Español"),
    ("pt", "Português (BR)"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("cs", "Čeština"),
    ("ro", "Română"),
    ("hu", "Magyar"),
    ("sv", "Svenska"),
    ("da", "Dansk"),
    ("nb", "Norsk"),
    ("fi", "Suomi"),
    ("el", "Ελληνικά"),
    ("tr", "Türkçe"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "简体中文"),
];

struct Lang {
    code: &'static str,
    name: &'static str,
    table: HashMap<u32, &'static str>,
}

fn langs() -> &'static Vec<Lang> {
    static L: OnceLock<Vec<Lang>> = OnceLock::new();
    L.get_or_init(|| {
        ALL.iter()
            .filter_map(|&(code, name)| {
                if code == "en" {
                    return Some(Lang { code, name, table: HashMap::new() });
                }
                let (_, text) = files::FILES.iter().find(|(c, _)| *c == code)?;
                Some(Lang { code, name, table: parse(text) })
            })
            .collect()
    })
}

fn parse(text: &'static str) -> HashMap<u32, &'static str> {
    let mut m = HashMap::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.len() > 10 && line.starts_with('@') && line.as_bytes()[9] == b' ' {
            if let Ok(h) = u32::from_str_radix(&line[1..9], 16) {
                if !line[10..].trim().is_empty() {
                    m.insert(h, &line[10..]);
                }
            }
        }
    }
    m
}

static CUR: AtomicUsize = AtomicUsize::new(0);

pub fn fnv1a(s: &str) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h
}

/// The current language's text for an English string (the English itself if untranslated).
pub fn tr(s: &str) -> &str {
    let i = CUR.load(Ordering::Relaxed);
    if i == 0 || s.is_empty() {
        return s;
    }
    match langs().get(i).and_then(|l| l.table.get(&fnv1a(s))) {
        Some(t) => t,
        None => s,
    }
}

/// Translate a `format!`-style template and fill it: `{}` take the args in order, `{1}` `{2}`...
/// pick one (translations may reorder). Args are translated too (names of items, places...).
pub fn trf(template: &str, args: &[&str]) -> String {
    let t = tr(template);
    let mut out = String::with_capacity(t.len() + 16);
    let mut next = 0;
    let mut rest = t;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) if after[..close].chars().all(|c| c.is_ascii_digit()) => {
                let idx = if close == 0 {
                    next += 1;
                    next - 1
                } else {
                    after[..close].parse::<usize>().unwrap_or(1).saturating_sub(1)
                };
                out.push_str(args.get(idx).map(|a| tr(a)).unwrap_or(""));
                rest = &after[close + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Languages on offer: (code, own name).
pub fn available() -> Vec<(&'static str, &'static str)> {
    langs().iter().map(|l| (l.code, l.name)).collect()
}

pub fn current() -> &'static str {
    langs().get(CUR.load(Ordering::Relaxed)).map(|l| l.code).unwrap_or("en")
}

/// Chinese, Japanese and Korean use the CJK pixel fonts and a little more line spacing.
pub fn is_cjk() -> bool {
    matches!(current(), "ja" | "ko" | "zh")
}

/// Switch language by code; unknown codes fall back to English. Returns the code in use.
pub fn set(code: &str) -> &'static str {
    let i = langs().iter().position(|l| l.code == code).unwrap_or(0);
    CUR.store(i, Ordering::Relaxed);
    langs()[i].code
}

/// Map a system locale tag ("de-DE", "pt_BR", "zh-Hans-CN", "nb-NO", "no") to a game language.
pub fn from_locale(tag: &str) -> &'static str {
    let t = tag.replace('_', "-").to_ascii_lowercase();
    let primary = t.split('-').next().unwrap_or("");
    let code = match primary {
        "no" | "nn" | "nb" => "nb",
        "iw" | "he" => "he",
        "in" => "id",
        p => p,
    };
    langs().iter().find(|l| l.code == code).map(|l| l.code).unwrap_or("en")
}

/// The device / OS language as a game language code.
pub fn system_language() -> &'static str {
    // TOE_LANG=de overrides the system language (testing)
    if let Ok(l) = std::env::var("TOE_LANG") {
        return from_locale(&l);
    }
    from_locale(&system_locale().unwrap_or_default())
}

#[cfg(target_os = "macos")]
fn system_locale() -> Option<String> {
    // the user's first preferred language (System Settings > General > Language & Region)
    use objc2_foundation::NSLocale;
    let list = NSLocale::preferredLanguages();
    list.iter().next().map(|s| s.to_string())
}

#[cfg(target_os = "android")]
fn system_locale() -> Option<String> {
    // getResources().getConfiguration().getLocales().get(0).toLanguageTag(): includes the per-app
    // language chosen in Android 13+ Settings > Apps > Tide of Eras > Language
    use macroquad::miniquad::native::android::{self, ndk_utils};
    unsafe {
        let env = android::attach_jni_env();
        if android::ACTIVITY.is_null() {
            return None;
        }
        let res = ndk_utils::call_object_method!(env, android::ACTIVITY, "getResources", "()Landroid/content/res/Resources;");
        if res.is_null() {
            return None;
        }
        let conf = ndk_utils::call_object_method!(env, res, "getConfiguration", "()Landroid/content/res/Configuration;");
        if conf.is_null() {
            return None;
        }
        let locales = ndk_utils::call_object_method!(env, conf, "getLocales", "()Landroid/os/LocaleList;");
        if locales.is_null() {
            return None;
        }
        let loc = ndk_utils::call_object_method!(env, locales, "get", "(I)Ljava/util/Locale;", 0 as i32);
        if loc.is_null() {
            return None;
        }
        let tag = ndk_utils::call_object_method!(env, loc, "toLanguageTag", "()Ljava/lang/String;");
        if tag.is_null() {
            return None;
        }
        let chars = (**env).GetStringUTFChars.unwrap()(env, tag, std::ptr::null_mut());
        let s = std::ffi::CStr::from_ptr(chars).to_string_lossy().into_owned();
        (**env).ReleaseStringUTFChars.unwrap()(env, tag, chars);
        let e = &**env;
        for o in [tag, loc, locales, conf, res] {
            e.DeleteLocalRef.unwrap()(env, o);
        }
        Some(s)
    }
}

#[cfg(target_os = "windows")]
fn system_locale() -> Option<String> {
    std::env::var("LANG").ok()
}

#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "windows")))]
fn system_locale() -> Option<String> {
    std::env::var("LC_ALL").or_else(|_| std::env::var("LC_MESSAGES")).or_else(|_| std::env::var("LANG")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_matches_extractor() {
        // tools/i18n_extract.py: "Some say time is a river." -> 222891c6
        assert_eq!(format!("{:08x}", fnv1a("Some say time is a river.")), "222891c6");
    }

    #[test]
    fn templates() {
        assert_eq!(trf("Found {}!", &["Tonic"]), "Found Tonic!");
        assert_eq!(trf("{} learned {}!", &["Wren", "Gaff Strike"]), "Wren learned Gaff Strike!");
        assert_eq!(trf("Controls - {title}", &["x"]), "Controls - {title}");
    }

    #[test]
    fn locales() {
        assert_eq!(from_locale("en-US"), "en");
        assert_eq!(from_locale("xx-YY"), "en");
    }
}
