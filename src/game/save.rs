//! Save slots and settings on disk.
//!
//! A save is written to a temporary file and renamed into place, so a crash or a full disk never
//! leaves a half-written slot. The previous good save stays next to it as `save<N>.bak` and is used
//! automatically if the main file is missing or damaged.
use crate::game::party::Party;
use crate::game::Settings;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Slot 0 is written by the game itself; 1..=3 are the player's.
pub const AUTOSAVE: usize = 0;
pub const SLOTS: usize = 4;

/// What the save/load menu shows for a slot.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotInfo {
    Empty,
    /// neither the save nor its backup can be read
    Damaged,
    Saved { lead: String, level: u32, map: String, playtime: f64 },
}

/// A loaded save: party, map id and the position on it.
type Loaded = (Party, String, f32, f32);

fn save_path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(if slot == AUTOSAVE { "autosave.txt".to_string() } else { format!("save{slot}.txt") })
}

/// Replace `path` with `data` in one step.
fn write_atomic(path: &Path, data: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(data.as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

fn parse_file(path: &Path) -> Option<Loaded> {
    Party::deserialize(&std::fs::read_to_string(path).ok()?)
}

fn write_in(dir: &Path, slot: usize, data: &str) -> std::io::Result<()> {
    let path = save_path(dir, slot);
    // keep the last good save; never replace a good backup with a damaged file
    if parse_file(&path).is_some() {
        std::fs::copy(&path, path.with_extension("bak"))?;
    }
    write_atomic(&path, data)
}

fn read_in(dir: &Path, slot: usize) -> Result<Loaded, SlotInfo> {
    let path = save_path(dir, slot);
    let bak = path.with_extension("bak");
    parse_file(&path).or_else(|| parse_file(&bak)).ok_or(if path.exists() || bak.exists() { SlotInfo::Damaged } else { SlotInfo::Empty })
}

fn info_in(dir: &Path, slot: usize) -> SlotInfo {
    match read_in(dir, slot) {
        Ok((p, map, _, _)) => SlotInfo::Saved { lead: p.members[0].name().to_string(), level: p.members[0].level, map, playtime: p.playtime },
        Err(e) => e,
    }
}

/// Slot summaries, re-read only after a save (the menus ask for them every frame).
static INFO: Mutex<Option<Vec<SlotInfo>>> = Mutex::new(None);

pub fn write_save(slot: usize, data: &str) -> bool {
    let ok = write_in(&crate::platform::data_dir(), slot, data).is_ok();
    if let Ok(mut c) = INFO.lock() {
        *c = None;
    }
    ok
}

pub fn read_save(slot: usize) -> Option<Loaded> {
    read_in(&crate::platform::data_dir(), slot).ok()
}

pub fn slot_info(slot: usize) -> SlotInfo {
    let Ok(mut c) = INFO.lock() else { return SlotInfo::Empty };
    let all = c.get_or_insert_with(|| {
        let dir = crate::platform::data_dir();
        (0..SLOTS).map(|s| info_in(&dir, s)).collect()
    });
    all[slot].clone()
}

/// Is there anything to continue from?
pub fn any_save() -> bool {
    (0..SLOTS).any(|s| matches!(slot_info(s), SlotInfo::Saved { .. }))
}

// ---------------------------------------------------------------------- settings

fn settings_path() -> PathBuf {
    crate::platform::data_dir().join("settings.txt")
}

/// Set once the player has picked a screen format themselves (Options / F2).
/// Until then phones default to 16:9, which fills a phone screen far better than 4:3.
pub static SCREEN_CHOSEN: AtomicBool = AtomicBool::new(false);

pub fn load_settings() -> Settings {
    let mut s = Settings { wide: crate::platform::MOBILE, music: 0.7, sfx: 0.8, fullscreen: false, pad_labels: 0, lang: String::new() };
    if let Ok(txt) = std::fs::read_to_string(settings_path()) {
        for line in txt.lines() {
            let p: Vec<&str> = line.split_whitespace().collect();
            match p.as_slice() {
                ["wide", v] => s.wide = *v == "1",
                ["music", v] => s.music = v.parse().unwrap_or(0.7),
                ["sfx", v] => s.sfx = v.parse().unwrap_or(0.8),
                ["fullscreen", v] => s.fullscreen = *v == "1",
                ["pad_labels", v] => s.pad_labels = v.parse::<u8>().unwrap_or(0).min(3),
                ["lang", v] => s.lang = if *v == "auto" { String::new() } else { v.to_string() },
                ["screen_chosen", v] => SCREEN_CHOSEN.store(*v == "1", Ordering::Relaxed),
                _ => {}
            }
        }
    }
    if crate::platform::MOBILE && !SCREEN_CHOSEN.load(Ordering::Relaxed) {
        s.wide = true;
    }
    s
}

pub fn save_settings(s: &Settings) {
    let chosen = SCREEN_CHOSEN.load(Ordering::Relaxed) as i32;
    let lang = if s.lang.is_empty() { "auto" } else { s.lang.as_str() };
    let txt = format!("wide {}\nmusic {}\nsfx {}\nfullscreen {}\nscreen_chosen {}\npad_labels {}\nlang {}\n", s.wide as i32, s.music, s.sfx, s.fullscreen as i32, chosen, s.pad_labels, lang);
    let _ = write_atomic(&settings_path(), &txt);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder per test, removed when it goes out of scope.
    struct Tmp(PathBuf);
    impl Tmp {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("toe-save-{}-{}", name, std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            Tmp(d)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn save_with_gold(gold: i32) -> String {
        let mut p = Party::new_game();
        p.gold = gold;
        p.serialize("saltmere", 100.0, 120.0)
    }

    fn gold(dir: &Path) -> Option<i32> {
        read_in(dir, 1).ok().map(|s| s.0.gold)
    }

    #[test]
    fn damaged_save_falls_back_to_the_previous_one() {
        let t = Tmp::new("backup");
        assert_eq!(info_in(&t.0, 1), SlotInfo::Empty);
        write_in(&t.0, 1, &save_with_gold(111)).unwrap();
        write_in(&t.0, 1, &save_with_gold(222)).unwrap();
        assert_eq!(gold(&t.0), Some(222));
        // cut off half way, as an interrupted plain write would leave it
        let full = save_with_gold(333);
        std::fs::write(save_path(&t.0, 1), &full[..full.len() / 2]).unwrap();
        assert_eq!(gold(&t.0), Some(111));
        // saving over the damaged file must not destroy the good backup
        write_in(&t.0, 1, &save_with_gold(444)).unwrap();
        std::fs::write(save_path(&t.0, 1), "").unwrap();
        assert_eq!(gold(&t.0), Some(111));
    }

    #[test]
    fn unreadable_slot_is_reported_not_shown_as_empty() {
        let t = Tmp::new("damaged");
        std::fs::write(save_path(&t.0, 1), "garbage").unwrap();
        assert_eq!(info_in(&t.0, 1), SlotInfo::Damaged);
        assert_eq!(info_in(&t.0, 2), SlotInfo::Empty);
    }
}
