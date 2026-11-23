//! All generated textures, built once at startup.
use crate::art::chars::{look_for, CharSheet};
use crate::art::monsters::monster_frames;
use crate::art::tiles::{object_sprite, Theme};
use crate::engine::font::Font;
use crate::engine::gfx::*;
use macroquad::prelude::*;
use std::collections::HashMap;

pub const LOOKS: &[&str] = &[
    "wren", "izzy", "sela", "odile", "mayor", "sailor", "sailor2", "merchant", "merchant2", "innkeep", "kid", "kid2", "woman", "oldman", "guard", "salvager", "villager",
    "villager2", "elder", "priestess", "fisher", "acolyte_npc", "hask_npc", "orin", "thessaly", "villager_past", "villager2_past", "fisher_past", "merchant_past", "kid_past",
    // chapters 2-4
    "kael", "forger", "forger2", "ember_kid", "ember_elder", "vesper", "ilse", "rime_citizen", "rime_citizen2", "rime_guard", "rime_kid",
    "echo_villager", "sigrun",
];

pub const PORTRAITS: &[&str] = &["Wren", "Izzy", "Sela", "Odile", "Mayor Pell", "Thessaly", "Master Orin", "Hask", "Innkeeper", "Merchant", "Kael", "Vesper", "Ilse", "Hilde", "Sigrun", "Old Gerta", "Echo", "The Last Keeper", "Fisher"];

pub const MONSTERS: &[&str] = &[
    "gullhawk", "tidejelly", "shellback", "mossback", "thornling", "acolyte", "wisp", "reefcrab", "spineel", "coralgolem", "hask", "gorrak_body", "gorrak_claw",
    // chapter 2
    "cinderling", "ashhound", "magmaslug", "obsidian_golem", "forge_imp", "scorchwing", "cinderjaw", "pyraxis_body", "pyraxis_vent",
    // chapter 3
    "frostfang", "rimewisp", "icebeetle", "clock_sentry", "snowwraith", "glacier_golem", "vesper", "rime_colossus", "colossus_arm",
    // chapter 4
    "hollow_shade", "echo_knight", "voidray", "time_eater", "bell_wraith", "hollow_tide", "hollow_hand",
    // optional bosses
    "glass_matriarch", "lamp_specter",
];

pub struct Assets {
    pub font: Font,
    sheets: HashMap<String, CharSheet>,
    monsters: HashMap<String, Vec<Texture2D>>,
    monster_rims: HashMap<String, Vec<Texture2D>>,
    objects: HashMap<(char, u8, u32), Texture2D>,
    pub props: HashMap<&'static str, Texture2D>,
    pub chest: [Texture2D; 2],
    pub lantern: Vec<Texture2D>,
    pub shadow: Texture2D,
    portraits: HashMap<String, Texture2D>,
}

impl Assets {
    pub fn new() -> Self {
        let mut sheets = HashMap::new();
        for id in LOOKS {
            sheets.insert(id.to_string(), CharSheet::new(&look_for(id)));
        }
        let mut monsters = HashMap::new();
        let mut monster_rims = HashMap::new();
        for id in MONSTERS {
            let frames = monster_frames(id);
            monsters.insert(id.to_string(), frames.iter().map(|c| c.to_texture()).collect());
            monster_rims.insert(id.to_string(), frames.iter().map(|c| c.halo().to_texture()).collect());
        }
        let mut objects = HashMap::new();
        for theme in [Theme::Present, Theme::Past, Theme::Kelp, Theme::Cave, Theme::Shrine, Theme::Overworld, Theme::Ember, Theme::EmberCave, Theme::Frost, Theme::FrostCave, Theme::Hollow, Theme::EmberWorld, Theme::FrostWorld, Theme::HollowWorld] {
            for ch in ['T', 'P', 'K', 'I', 'l', 'E', 'J', 'U', 'F', '8'] {
                for v in 0..3 {
                    objects.insert((ch, theme_key(theme), v), object_sprite(ch, theme, v).to_texture());
                }
            }
        }
        let mut props = HashMap::new();
        for k in ["winch", "bell", "bellframe", "ow_shrine", "ow_village", "ow_cave", "ow_maw", "wrench", "ember_bell", "frost_bell", "dawn_bell", "bellmold", "bellheart", "great_lamp"] {
            props.insert(k, prop_art(k).to_texture());
        }
        for k in [
            "ow_beach", "ow_forge_village", "ow_volcano", "ow_wastes", "ow_grotto", "ow_ice_city", "ow_glacier", "ow_frozen_bay", "ow_echo_halls", "ow_spire",
            "ow_garden", "ow_hollow_shore",
        ] {
            if let Some(c) = crate::art::tiles::world_icon(k) {
                props.insert(k, c.to_texture());
            }
        }
        let mut sh = Canvas::new(16, 6);
        sh.ellipse(8.0, 3.0, 7.0, 2.5, Color::new(0.05, 0.05, 0.15, 0.35));
        Assets {
            font: Font::new(),
            sheets,
            monsters,
            monster_rims,
            objects,
            props,
            chest: [chest_art(false).to_texture(), chest_art(true).to_texture()],
            lantern: (0..4).map(|f| lantern_art(f).to_texture()).collect(),
            shadow: sh.to_texture(),
            portraits: PORTRAITS.iter().filter_map(|s| crate::art::chars::portrait(s).map(|c| (s.to_string(), c.to_texture()))).collect(),
        }
    }

    pub fn portrait(&self, speaker: &str) -> Option<&Texture2D> {
        self.portraits.get(speaker)
    }

    pub fn sheet(&self, look: &str) -> &CharSheet {
        self.sheets.get(look).unwrap_or_else(|| &self.sheets["villager"])
    }

    pub fn monster(&self, id: &str) -> &Vec<Texture2D> {
        self.monsters.get(id).unwrap_or_else(|| &self.monsters["tidejelly"])
    }

    /// Light halo around a monster frame (1px larger on each side), for dark backdrops.
    pub fn monster_rim(&self, id: &str) -> &Vec<Texture2D> {
        self.monster_rims.get(id).unwrap_or_else(|| &self.monster_rims["tidejelly"])
    }

    pub fn object(&self, ch: char, theme: Theme, variant: u32) -> &Texture2D {
        let key = (ch, theme_key(theme), variant % 3);
        self.objects.get(&key).unwrap_or_else(|| &self.objects[&(ch, theme_key(Theme::Present), variant % 3)])
    }
}

fn theme_key(t: Theme) -> u8 {
    match t {
        Theme::Present | Theme::Interior => 0,
        Theme::Past => 1,
        Theme::Kelp => 2,
        Theme::Cave => 3,
        Theme::Shrine => 4,
        Theme::Overworld => 5,
        Theme::Ember => 6,
        Theme::EmberCave => 7,
        Theme::Frost => 8,
        Theme::FrostCave => 9,
        Theme::Hollow => 10,
        Theme::EmberWorld => 11,
        Theme::FrostWorld => 12,
        Theme::HollowWorld => 13,
    }
}

fn chest_art(open: bool) -> Canvas {
    let mut c = Canvas::new(16, 16);
    let wood = hex("#a0602a");
    let wood_d = hex("#6a3a1a");
    let gold = hex("#f0c040");
    c.rect(1, 6, 14, 9, wood);
    c.rect(1, 12, 14, 3, wood_d);
    c.rect(1, 9, 14, 1, wood_d);
    c.rect(7, 6, 2, 9, gold);
    if open {
        c.rect(1, 2, 14, 4, wood_d);
        c.rect(2, 6, 12, 2, hex("#2a1a10"));
        c.rect(1, 1, 14, 2, wood);
    } else {
        c.rect(1, 3, 14, 4, wood);
        c.rect(1, 3, 14, 1, mix(wood, WHITE, 0.3));
        c.rect(7, 3, 2, 4, gold);
        c.rect(7, 7, 2, 2, hex("#fff0a0"));
    }
    c.outline(hex("#1a1c2c"));
    c
}

fn lantern_art(f: u32) -> Canvas {
    let mut c = Canvas::new(16, 24);
    // stone base
    c.rect(4, 18, 8, 5, hex("#8a8aa0"));
    c.rect(4, 18, 8, 1, hex("#b0b0c8"));
    c.rect(6, 13, 4, 5, hex("#6a6a80"));
    // blue flame
    let h = [0.0, 1.0, 0.0, -1.0][f as usize];
    c.ellipse(8.0, 9.0 + h * 0.5, 4.0, 5.5 + h, hex("#3a7aff"));
    c.ellipse(8.0, 10.0 + h * 0.5, 2.5, 3.5 + h, hex("#7ad0ff"));
    c.ellipse(8.0, 11.0, 1.2, 2.0, hex("#ffffff"));
    c.outline(Color::new(0.1, 0.1, 0.2, 0.8));
    c
}

fn prop_art(kind: &str) -> Canvas {
    let k = hex("#1a1c2c");
    match kind {
        "bellmold" => {
            // clay casting mould, glowing at the seams
            let mut c = Canvas::new(44, 40);
            c.ellipse(22.0, 36.0, 20.0, 4.0, hex("#3a2418"));
            for y in 4..36 {
                let t = (y - 4) as f32 / 32.0;
                let hw = 10.0 + t * t * 10.0;
                for x in (22.0 - hw) as i32..=(22.0 + hw) as i32 {
                    let rel = (x as f32 - (22.0 - hw)) / (2.0 * hw);
                    let col = if rel < 0.2 { hex("#5a3424") } else if rel > 0.78 { hex("#4a2a1c") } else { hex("#8a5a3a") };
                    c.set(x, y, col);
                }
            }
            for y in [12, 22, 31] {
                for x in 0..44 {
                    if c.get(x, y)[3] > 0 {
                        c.set(x, y, hex("#ffb040"));
                    }
                }
            }
            c.rect(19, 0, 6, 5, hex("#5a3424"));
            c.rect(20, 1, 4, 2, hex("#ffd060"));
            c.outline(k);
            c
        }
        "great_lamp" => {
            // the Lantern Bell: a great keeper's lamp, cold and dark until relit
            let mut c = Canvas::new(30, 40);
            c.rect(6, 34, 18, 6, hex("#4a4e5e"));
            c.rect(6, 34, 18, 1, hex("#8a90a8"));
            c.rect(9, 10, 12, 24, hex("#2a3040"));
            for y in 11..33 {
                for x in 10..20 {
                    let shine = (x == 12) || (y % 7 == 0);
                    c.set(x, y, if shine { hex("#b8d0e8") } else { hex("#6a88a8") });
                }
            }
            c.rect(7, 6, 16, 4, hex("#3a3e4e"));
            c.rect(11, 1, 8, 5, hex("#3a3e4e"));
            c.rect(14, 0, 2, 2, hex("#c8a040"));
            c.rect(13, 18, 4, 8, hex("#e8f4ff"));
            c.outline(k);
            c
        }
        "bellheart" => {
            let mut c = Canvas::new(16, 16);
            c.circle(8.0, 8.0, 7.0, hex("#5a6a7a"));
            c.circle(8.0, 8.0, 5.0, hex("#c8a040"));
            c.circle(8.0, 8.0, 3.0, hex("#9af0ff"));
            c.circle(7.0, 7.0, 1.2, WHITE);
            c.outline(k);
            c
        }
        "bell" | "ember_bell" | "frost_bell" | "dawn_bell" => {
            let mut c = Canvas::new(40, 44);
            let (bronze, bronze_d, bronze_l, band, rune) = match kind {
                "ember_bell" => (hex("#c0602a"), hex("#6a2a14"), hex("#ffb070"), hex("#ffe080"), hex("#fff4b0")),
                "frost_bell" => (hex("#7aa8c8"), hex("#34506e"), hex("#d8f0ff"), hex("#c8d8e8"), hex("#ffffff")),
                "dawn_bell" => (hex("#e0c070"), hex("#8a6a30"), hex("#fff4c8"), hex("#ffffff"), hex("#80e0ff")),
                _ => (hex("#4f9a8a"), hex("#2a5a5a"), hex("#9ad8b8"), hex("#d8b850"), hex("#7af0e0")),
            };
            // crown
            c.rect(16, 0, 8, 6, k);
            c.rect(17, 1, 6, 4, bronze_d);
            // bell body: flare towards bottom
            for y in 5..40 {
                let t = (y - 5) as f32 / 35.0;
                let hw = 9.0 + t * t * 10.0 + if y > 34 { 1.5 } else { 0.0 };
                for x in (20.0 - hw) as i32..=(20.0 + hw) as i32 {
                    let rel = (x as f32 - (20.0 - hw)) / (2.0 * hw);
                    let col = if rel < 0.15 { bronze_d } else if rel < 0.35 { bronze_l } else if rel > 0.8 { bronze_d } else { bronze };
                    c.set(x, y, col);
                }
            }
            // bands & runes
            for y in [12, 30, 36] {
                for x in 0..40 {
                    if c.get(x, y)[3] > 0 {
                        c.set(x, y, band);
                    }
                }
            }
            for i in 0..5 {
                c.set(12 + i * 4, 21, rune);
                c.set(12 + i * 4, 22, rune);
            }
            // barnacles
            for (x, y) in [(10, 33), (27, 26), (15, 16), (30, 35)] {
                c.circle(x as f32, y as f32, 1.5, hex("#c8c0a8"));
            }
            c.rect(18, 39, 4, 4, bronze_d);
            c.outline(k);
            c
        }
        "bellframe" => {
            let mut c = Canvas::new(64, 60);
            let wood = hex("#6a4a3a");
            c.rect(4, 2, 56, 6, wood);
            c.rect(4, 2, 56, 1, hex("#9a7a5a"));
            c.rect(6, 8, 6, 52, wood);
            c.rect(52, 8, 6, 52, wood);
            c.rect(7, 8, 1, 52, hex("#9a7a5a"));
            c.rect(53, 8, 1, 52, hex("#9a7a5a"));
            c.rect(30, 8, 4, 6, hex("#3a3a4a"));
            c.outline(k);
            c
        }
        "winch" => {
            let mut c = Canvas::new(28, 30);
            c.rect(2, 14, 24, 14, hex("#6a6a7a"));
            c.rect(2, 14, 24, 2, hex("#9a9aaa"));
            c.circle(14.0, 15.0, 8.0, hex("#a07a3a"));
            c.circle(14.0, 15.0, 5.0, hex("#5a4020"));
            c.rect(12, 0, 4, 10, hex("#4a4a5a"));
            c.rect(6, 2, 16, 3, hex("#c06030"));
            c.rect(20, 20, 4, 4, hex("#e04040"));
            c.rect(4, 20, 3, 3, hex("#60e080"));
            c.outline(k);
            c
        }
        "ow_shrine" => {
            let mut c = Canvas::new(24, 22);
            c.rect(2, 10, 20, 10, hex("#a0a8c0"));
            c.rect(0, 6, 24, 5, hex("#5a6a9a"));
            c.rect(4, 2, 16, 5, hex("#4a5a8a"));
            for x in [4, 10, 16] {
                c.rect(x, 11, 3, 9, hex("#d0d8e8"));
            }
            c.rect(10, 0, 4, 3, hex("#4ad0d0"));
            c.outline(k);
            c
        }
        "ow_village" => {
            let mut c = Canvas::new(30, 22);
            for (x, y) in [(2, 8), (16, 4), (12, 12)] {
                c.rect(x + 1, y + 6, 10, 6, hex("#a88a5a"));
                c.rect(x + 4, y + 9, 3, 3, hex("#5a3a2a"));
                for r in 0..6 {
                    c.rect(x + 6 - r, y + r, r * 2 + 1, 1, hex("#c8a050"));
                }
            }
            c.outline(k);
            c
        }
        "ow_cave" => {
            let mut c = Canvas::new(26, 20);
            c.ellipse(13.0, 12.0, 12.0, 9.0, hex("#7a6a6a"));
            c.ellipse(13.0, 15.0, 6.0, 6.0, hex("#120a18"));
            c.rect(2, 18, 22, 2, hex("#7a6a6a"));
            c.outline(k);
            c
        }
        "ow_maw" => {
            let mut c = Canvas::new(36, 24);
            c.ellipse(18.0, 16.0, 16.0, 8.0, hex("#3a4a5a"));
            c.ellipse(18.0, 12.0, 10.0, 9.0, hex("#4a5a6a"));
            c.rect(16, 0, 4, 8, hex("#6a4a3a"));
            c.rect(12, 2, 12, 2, hex("#6a4a3a"));
            c.circle(18.0, 7.0, 2.5, hex("#4f9a8a"));
            c.outline(k);
            c
        }
        "wrench" => {
            let mut c = Canvas::new(14, 8);
            c.rect(3, 3, 9, 2, hex("#d8a840"));
            c.rect(0, 1, 4, 6, hex("#d8a840"));
            c.rect(1, 3, 2, 2, Color::new(0.0, 0.0, 0.0, 0.0));
            c.rect(3, 3, 9, 1, hex("#ffe080"));
            c.outline(k);
            c
        }
        _ => Canvas::new(8, 8),
    }
}
