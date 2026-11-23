//! Runtime party state, inventory, levelling and save files.
use crate::content::data::*;
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub struct Member {
    pub id: String,
    pub level: u32,
    pub xp: i32,
    pub hp: i32,
    pub mp: i32,
    pub weapon: String,
    pub armor: String,
    pub acc: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub max_hp: i32,
    pub max_mp: i32,
    pub pow: i32,
    pub def: i32,
    pub mag: i32,
    pub mdef: i32,
    pub spd: i32,
}

impl Member {
    pub fn new(id: &str, level: u32) -> Self {
        let h = hero(id);
        let mut m = Member {
            id: id.to_string(),
            level,
            xp: xp_for_level(level),
            hp: 1,
            mp: 1,
            weapon: h.weapon.to_string(),
            armor: h.armor.to_string(),
            acc: String::new(),
        };
        let s = m.stats();
        m.hp = s.max_hp;
        m.mp = s.max_mp;
        m
    }

    pub fn name(&self) -> &'static str {
        hero(&self.id).name
    }

    pub fn base_stats(&self) -> Stats {
        let h = hero(&self.id);
        let l = (self.level - 1) as f32;
        Stats {
            max_hp: (h.hp + h.g_hp * l) as i32,
            max_mp: (h.mp + h.g_mp * l) as i32,
            pow: (h.pow + h.g_pow * l) as i32,
            def: (h.def + h.g_def * l) as i32,
            mag: (h.mag + h.g_mag * l) as i32,
            mdef: (h.mdef + h.g_mdef * l) as i32,
            spd: (h.spd + h.g_spd * l) as i32,
        }
    }

    pub fn stats(&self) -> Stats {
        let mut s = self.base_stats();
        for id in [&self.weapon, &self.armor, &self.acc] {
            if id.is_empty() {
                continue;
            }
            let it = item(id);
            s.pow += it.atk;
            s.def += it.def;
            s.mag += it.mag;
            s.mdef += it.mdef;
            s.spd += it.spd;
            s.max_hp += it.hp;
        }
        s
    }

    pub fn known_techs(&self) -> Vec<Tech> {
        techs().into_iter().filter(|t| t.user == self.id && t.partner.is_none() && t.level <= self.level).collect()
    }

    pub fn knows(&self, tech_id: &str) -> bool {
        self.known_techs().iter().any(|t| t.id == tech_id)
    }

    /// Adds xp; returns list of messages for level ups.
    pub fn gain_xp(&mut self, xp: i32) -> Vec<String> {
        let mut msgs = vec![];
        if self.hp <= 0 {
            return msgs; // KO'd members get nothing (classic rules)
        }
        self.xp += xp;
        while self.level < 50 && self.xp >= xp_for_level(self.level + 1) {
            let before = self.stats();
            self.level += 1;
            let after = self.stats();
            self.hp += after.max_hp - before.max_hp;
            self.mp += after.max_mp - before.max_mp;
            msgs.push(crate::i18n::trf("{} reached level {}!", &[&(self.name()).to_string(), &(self.level).to_string()]));
            for t in techs() {
                if t.user == self.id && t.partner.is_none() && t.level == self.level {
                    msgs.push(crate::i18n::trf("{} learned {}!", &[&(self.name()).to_string(), &(t.name).to_string()]));
                }
            }
        }
        msgs
    }
}

#[derive(Clone, Debug, Default)]
pub struct Party {
    pub members: Vec<Member>,
    pub inv: BTreeMap<String, i32>,
    pub gold: i32,
    pub flags: HashSet<String>,
    pub playtime: f64,
}

impl Party {
    pub fn new_game() -> Self {
        let mut p = Party { members: vec![Member::new("wren", 1)], gold: 40, ..Default::default() };
        p.add_item("tonic", 3);
        p
    }

    pub fn has(&self, id: &str) -> bool {
        self.members.iter().any(|m| m.id == id)
    }

    pub fn member(&self, id: &str) -> Option<&Member> {
        self.members.iter().find(|m| m.id == id)
    }

    pub fn join(&mut self, id: &str) {
        if self.has(id) {
            return;
        }
        let avg = (self.members.iter().map(|m| m.level).sum::<u32>() as f32 / self.members.len().max(1) as f32).round() as u32;
        let lvl = avg.max(1);
        self.members.push(Member::new(id, lvl));
    }

    pub fn add_item(&mut self, id: &str, n: i32) {
        *self.inv.entry(id.to_string()).or_insert(0) += n;
        if self.inv[id] <= 0 {
            self.inv.remove(id);
        }
    }

    pub fn count(&self, id: &str) -> i32 {
        *self.inv.get(id).unwrap_or(&0)
    }

    /// Count equipped copies too (for shop display).
    pub fn owned(&self, id: &str) -> i32 {
        self.count(id) + self.members.iter().filter(|m| m.weapon == id || m.armor == id || m.acc == id).count() as i32
    }

    pub fn flag(&self, f: &str) -> bool {
        self.flags.contains(f)
    }

    pub fn heal_all(&mut self) {
        for m in &mut self.members {
            let s = m.stats();
            m.hp = s.max_hp;
            m.mp = s.max_mp;
        }
    }

    pub fn serialize(&self, map: &str, x: f32, y: f32) -> String {
        let mut s = String::new();
        s.push_str("TIDE_OF_ERAS_SAVE 1\n");
        s.push_str(&format!("map {}\npos {} {}\ngold {}\ntime {}\n", map, x, y, self.gold, self.playtime));
        for m in &self.members {
            s.push_str(&format!(
                "member {} {} {} {} {} {} {} {}\n",
                m.id,
                m.level,
                m.xp,
                m.hp,
                m.mp,
                m.weapon,
                m.armor,
                if m.acc.is_empty() { "-" } else { &m.acc }
            ));
        }
        for (k, v) in &self.inv {
            s.push_str(&format!("item {} {}\n", k, v));
        }
        let mut flags: Vec<_> = self.flags.iter().collect();
        flags.sort();
        for f in flags {
            s.push_str(&format!("flag {}\n", f));
        }
        s
    }

    pub fn deserialize(text: &str) -> Option<(Party, String, f32, f32)> {
        let mut p = Party::default();
        let mut map = String::new();
        let (mut x, mut y) = (0.0, 0.0);
        let mut lines = text.lines();
        if !lines.next()?.starts_with("TIDE_OF_ERAS_SAVE") {
            return None;
        }
        for line in lines {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["map", m] => map = m.to_string(),
                ["pos", a, b] => {
                    x = a.parse().ok()?;
                    y = b.parse().ok()?;
                }
                ["gold", g] => p.gold = g.parse().ok()?,
                ["time", t] => p.playtime = t.parse().ok()?,
                ["member", id, l, xp, hp, mp, w, a, acc] => p.members.push(Member {
                    id: id.to_string(),
                    level: l.parse().ok()?,
                    xp: xp.parse().ok()?,
                    hp: hp.parse().ok()?,
                    mp: mp.parse().ok()?,
                    weapon: w.to_string(),
                    armor: a.to_string(),
                    acc: if *acc == "-" { String::new() } else { acc.to_string() },
                }),
                ["item", id, n] => {
                    p.inv.insert(id.to_string(), n.parse().ok()?);
                }
                ["flag", f] => {
                    p.flags.insert(f.to_string());
                }
                _ => {}
            }
        }
        if p.members.is_empty() || map.is_empty() {
            return None;
        }
        Some((p, map, x, y))
    }
}

pub fn save_dir() -> std::path::PathBuf {
    crate::platform::data_dir()
}

pub fn save_path(slot: usize) -> std::path::PathBuf {
    save_dir().join(format!("save{}.txt", slot))
}

pub fn write_save(slot: usize, data: &str) -> bool {
    std::fs::write(save_path(slot), data).is_ok()
}

pub fn read_save(slot: usize) -> Option<String> {
    std::fs::read_to_string(save_path(slot)).ok()
}

/// Short summary for the save/load menu.
pub fn save_summary(slot: usize) -> Option<String> {
    let txt = read_save(slot)?;
    let (p, map, _, _) = Party::deserialize(&txt)?;
    let lead = &p.members[0];
    let t = p.playtime as u64;
    Some(format!("{} Lv{}  {}  {:02}:{:02}", lead.name(), lead.level, crate::content::world::map_title(&map), t / 3600, (t / 60) % 60))
}
