//! Character sprites: a layered paper-doll renderer producing late-SNES style
//! 24x32 field/battle sprites (4 directions, walk cycle, battle poses) and
//! 40x40 dialogue portraits.
//!
//! Every frame is assembled in a *material buffer* (material + tone per pixel),
//! so parts can shade each other (cast shadows, selective inner outlines) before
//! the buffer is resolved through per-character 4-tone ramps and outlined.
#![allow(dead_code)]
use crate::engine::gfx::*;
use macroquad::prelude::*;

pub const FW: f32 = 24.0;
pub const FH: f32 = 32.0;
const W: i32 = 24;
const H: i32 = 32;

/// Frame indices (columns of the sheet). Rows: 0 down, 1 up, 2 left.
pub const F_STAND: usize = 0; // 1..=4 walk cycle
pub const F_ATTACK: usize = 5;
pub const F_CAST: usize = 6;
pub const F_HURT: usize = 7;
pub const F_VICTORY: usize = 8;
const NFRAMES: usize = 9;
/// KO cell (lying down), stored under the three direction rows.
const KO_W: i32 = 32;
const KO_H: i32 = 16;

/// Frame index for a walk animation phase (`anim` = seconds spent walking).
pub fn walk_frame(anim: f32) -> usize {
    1 + ((anim.max(0.0) * 8.0) as usize % 4)
}

// ------------------------------------------------------------------ looks

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hair {
    Tousled,
    Long,
    Braid,
    Short,
    Bun,
    Hood,
    Bald,
    Cap,
    Bob,
    Spiky,
    Wavy,
    Ponytail,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hat {
    None,
    Cap,
    Helmet,
    Hood,
    Kerchief,
    Brimmed,
    /// fur-lined hood framing the face (hair hidden)
    FurHood,
    /// fur cap with a fur brim and ear flaps
    FurCap,
    /// big knitted bobble hat with ear flaps (kids)
    Bobble,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    None,
    Goggles,
    Circlet,
    Beard,
    Moustache,
    Scarf,
    Mask,
    Apron,
    Shawl,
    Chain,
    Beads,
    Satchel,
    ToolBelt,
    Sash,
    /// heavy leather smith's apron (uses `cloth` colour), bib + strap
    LeatherApron,
    /// gloves / mittens (hands drawn in the boots colour)
    Gloves,
    /// soot / ash smudges on face and clothes
    Soot,
    /// fur collar, cuffs and hem trim (uses `cloth` colour)
    FurTrim,
    /// brass prosthetic left hand (metal colour)
    BrassHand,
    /// ragged, torn coat hem
    Tatters,
    /// downcast brows (sorrowful face)
    Sorrow,
    /// crystal shard pendant on a cord (gem colour)
    Shard,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outfit {
    /// long open coat over a shirt
    Coat,
    /// short work jacket
    Jacket,
    /// plain shirt + trousers
    Tunic,
    /// striped sailor shirt
    Striped,
    /// shirt with a vest
    Vest,
    /// bodice + long skirt
    Dress,
    /// floor-length robe with bell sleeves
    Robe,
    /// mail + tabard
    Armor,
    /// past-era woven tunic, knee length
    Woven,
    /// long closed frock coat (portly gentlemen)
    Frock,
    /// heavy calf-length double-breasted greatcoat
    Greatcoat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    Normal,
    Child,
    Stout,
    Old,
    /// tall, slender adult
    Tall,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prop {
    None,
    Boathook,
    Crossbow,
    Staff,
    Spear,
    Lantern,
    Cane,
    /// forge hammer
    Hammer,
    /// bell-shaped lantern with a ghostly glow (uses `glow` colour)
    BellLantern,
    /// spear with a brass steam canister
    SteamLance,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hero {
    None,
    Wren,
    Izzy,
    Sela,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub skin: Color,
    pub hair: Color,
    pub eyes: Color,
    pub style: Hair,
    pub hat: Hat,
    pub outfit: Outfit,
    pub body: Body,
    pub top: Color,
    pub top2: Color,
    pub accent: Color,
    pub pants: Color,
    pub boots: Color,
    pub belt: Color,
    pub metal: Color,
    pub hat_col: Color,
    pub cloth: Color,
    pub extras: [Extra; 4],
    pub prop: Prop,
    pub hero: Hero,
    pub female: bool,
    pub rolled: bool,
    /// override for the glow ramp base (None = classic tide-teal)
    pub glow: Option<Color>,
    /// override for the gem ramp base (None = classic sea-glass blue)
    pub gem: Option<Color>,
    /// ghostly echo: palette drained to pale grey-cyan, feet fade out
    pub ghost: bool,
    /// legacy flags (kept for compatibility with older callers)
    pub robe: bool,
    pub extra: Extra,
    pub short: bool,
}

pub const SKIN_LIGHT: &str = "#f4c8a4";
pub const SKIN_MED: &str = "#d89c6a";
pub const SKIN_DARK: &str = "#9a6444";

impl Look {
    pub fn new(skin: &str, hair: &str, style: Hair, top: &str, accent: &str, pants: &str) -> Self {
        let (style, hat) = match style {
            Hair::Cap => (Hair::Short, Hat::Cap),
            Hair::Hood => (Hair::Bald, Hat::Hood),
            s => (s, Hat::None),
        };
        Look {
            skin: hex(skin),
            hair: hex(hair),
            eyes: hex("#3a5a8a"),
            style,
            hat,
            outfit: Outfit::Tunic,
            body: Body::Normal,
            top: hex(top),
            top2: hex("#e8e0cc"),
            accent: hex(accent),
            pants: hex(pants),
            boots: hex("#5a3a2a"),
            belt: hex("#6a4a30"),
            metal: hex("#e0b850"),
            hat_col: hex(accent),
            cloth: hex("#ece6d6"),
            extras: [Extra::None; 4],
            prop: Prop::None,
            hero: Hero::None,
            female: false,
            rolled: false,
            glow: None,
            gem: None,
            ghost: false,
            robe: false,
            extra: Extra::None,
            short: false,
        }
    }
    pub fn robe(mut self) -> Self {
        self.robe = true;
        self.outfit = Outfit::Robe;
        self
    }
    pub fn outfit(mut self, o: Outfit) -> Self {
        self.outfit = o;
        self.robe = matches!(o, Outfit::Robe | Outfit::Dress);
        self
    }
    pub fn extra(mut self, e: Extra) -> Self {
        if self.extra == Extra::None {
            self.extra = e;
        }
        for s in self.extras.iter_mut() {
            if *s == Extra::None {
                *s = e;
                break;
            }
        }
        self
    }
    pub fn has(&self, e: Extra) -> bool {
        self.extras.contains(&e)
    }
    pub fn boots(mut self, c: &str) -> Self {
        self.boots = hex(c);
        self
    }
    pub fn child(mut self) -> Self {
        self.short = true;
        self.body = Body::Child;
        self
    }
    pub fn body(mut self, b: Body) -> Self {
        self.body = b;
        self.short = b == Body::Child;
        self
    }
    pub fn hat(mut self, h: Hat, c: &str) -> Self {
        self.hat = h;
        self.hat_col = hex(c);
        self
    }
    pub fn top2(mut self, c: &str) -> Self {
        self.top2 = hex(c);
        self
    }
    pub fn eyes(mut self, c: &str) -> Self {
        self.eyes = hex(c);
        self
    }
    pub fn belt(mut self, c: &str) -> Self {
        self.belt = hex(c);
        self
    }
    pub fn metal(mut self, c: &str) -> Self {
        self.metal = hex(c);
        self
    }
    pub fn cloth(mut self, c: &str) -> Self {
        self.cloth = hex(c);
        self
    }
    pub fn prop(mut self, p: Prop) -> Self {
        self.prop = p;
        self
    }
    pub fn female(mut self) -> Self {
        self.female = true;
        self
    }
    pub fn rolled(mut self) -> Self {
        self.rolled = true;
        self
    }
    pub fn glow(mut self, c: &str) -> Self {
        self.glow = Some(hex(c));
        self
    }
    pub fn gem(mut self, c: &str) -> Self {
        self.gem = Some(hex(c));
        self
    }
    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }
    fn hero(mut self, h: Hero) -> Self {
        self.hero = h;
        self
    }
}

/// Named looks for every character. Unknown ids get a generic villager.
pub fn look_for(id: &str) -> Look {
    use Hair::*;
    use Outfit::*;
    match id {
        "wren" => Look::new(SKIN_LIGHT, "#2c6c74", Tousled, "#2e4a86", "#ee7a30", "#4a4560")
            .hero(Hero::Wren)
            .outfit(Coat)
            .top2("#d8d4c0")
            .eyes("#2a7a8a")
            .boots("#6a4030")
            .belt("#7a5434")
            .metal("#b8c0c8")
            .extra(Extra::Scarf)
            .extra(Extra::Satchel)
            .prop(Prop::Boathook),
        "izzy" => Look::new(SKIN_MED, "#7c3226", Braid, "#d0a040", "#6a4a3a", "#5a5a48")
            .hero(Hero::Izzy)
            .outfit(Jacket)
            .top2("#e8dcc0")
            .eyes("#4a7a3a")
            .boots("#4a3228")
            .belt("#6a4428")
            .metal("#d8a840")
            .female()
            .rolled()
            .extra(Extra::Goggles)
            .extra(Extra::ToolBelt)
            .prop(Prop::Crossbow),
        "sela" => Look::new(SKIN_LIGHT, "#dfe6f2", Long, "#2f9aa8", "#8ae0e0", "#2a7088")
            .hero(Hero::Sela)
            .outfit(Robe)
            .top2("#f2f2ea")
            .eyes("#3a8ab0")
            .boots("#c8a868")
            .metal("#f0c858")
            .female()
            .extra(Extra::Circlet)
            .extra(Extra::Sash)
            .prop(Prop::Staff),
        "odile" => Look::new(SKIN_LIGHT, "#d4d4dc", Bun, "#5a4a7a", "#c8b088", "#4a3a5a")
            .outfit(Dress)
            .body(Body::Old)
            .female()
            .top2("#e0d8c8")
            .eyes("#4a4a6a")
            .boots("#3a2a2a")
            .extra(Extra::Shawl)
            .prop(Prop::Lantern),
        "mayor" => Look::new(SKIN_MED, "#8a8a8a", Bald, "#9a2a34", "#e8c050", "#3a2a2a")
            .outfit(Frock)
            .body(Body::Stout)
            .top2("#e8dcc0")
            .boots("#2a1e1e")
            .extra(Extra::Beard)
            .extra(Extra::Chain),
        "sailor" => Look::new(SKIN_MED, "#3a2a1a", Short, "#f0f0f4", "#2a3a7a", "#2a3a6a")
            .outfit(Striped)
            .top2("#2a4a8a")
            .hat(Hat::Cap, "#f0f0f4")
            .boots("#3a2a22")
            .extra(Extra::Scarf),
        "sailor2" => Look::new(SKIN_DARK, "#1a1a1a", Short, "#4a6aa0", "#d04040", "#3a3a40")
            .outfit(Vest)
            .top2("#e0dcd0")
            .hat(Hat::Kerchief, "#c03a3a")
            .extra(Extra::Beard),
        "merchant" => Look::new(SKIN_LIGHT, "#8a5a2a", Short, "#4a7a44", "#e8d8b0", "#4a3a2a").outfit(Tunic).cloth("#ece2c8").extra(Extra::Apron).extra(Extra::Moustache),
        "merchant2" => Look::new(SKIN_MED, "#2a2026", Bob, "#a04a6a", "#e8d8b0", "#4a3a4a").outfit(Dress).female().cloth("#f0e6cc").extra(Extra::Apron),
        "innkeep" => Look::new(SKIN_LIGHT, "#c0603a", Bun, "#8a6a4a", "#e0e0d0", "#5a4a3a").outfit(Dress).female().cloth("#f2eee0").extra(Extra::Apron),
        "kid" => Look::new(SKIN_LIGHT, "#e0b040", Spiky, "#d05050", "#f0f0f0", "#4a5a8a").outfit(Tunic).child().eyes("#3a6aa0"),
        "kid2" => Look::new(SKIN_DARK, "#2a1a1a", Bob, "#50a070", "#f0e080", "#6a4a3a").outfit(Dress).female().child().eyes("#4a3a2a"),
        "woman" => Look::new(SKIN_MED, "#4a2a1a", Wavy, "#c07a9a", "#f0e0c0", "#6a3a5a").outfit(Dress).female().eyes("#5a3a2a"),
        "oldman" => Look::new(SKIN_LIGHT, "#e4e4e4", Bald, "#7a7a52", "#a08a5a", "#4a4a3a").outfit(Vest).top2("#d8ccb0").body(Body::Old).extra(Extra::Beard).prop(Prop::Cane),
        "guard" => Look::new(SKIN_MED, "#3a3a3a", Short, "#3a5a8a", "#e0c060", "#3a3a4a").outfit(Armor).hat(Hat::Helmet, "#a8b0c0").metal("#a8b0c0").prop(Prop::Spear),
        "salvager" => Look::new(SKIN_DARK, "#1a1a1a", Short, "#b08a40", "#5a4a3a", "#3e4a5a").outfit(Jacket).rolled().metal("#c89838").extra(Extra::Goggles).extra(Extra::ToolBelt),
        "villager" => Look::new(SKIN_MED, "#6a4a2a", Short, "#8a7a5a", "#5a7a4a", "#5a4a3a").outfit(Tunic).top2("#d8ccb0"),
        "villager2" => Look::new(SKIN_LIGHT, "#a06a3a", Ponytail, "#7a8aa0", "#c0b090", "#4a4a5a").outfit(Dress).female(),
        // past-era (Old Mere) folk: undyed woven clothes, sandals
        "villager_past" => Look::new(SKIN_MED, "#5a3a22", Short, "#a89060", "#4a7a8a", "#6a5a40").outfit(Woven).boots("#8a6a40").belt("#7a4a2a"),
        "villager2_past" => Look::new(SKIN_LIGHT, "#8a4a2a", Bun, "#7a8a5a", "#c0603a", "#5a4a3a").outfit(Dress).female().hat(Hat::Kerchief, "#c8b890").boots("#8a6a40"),
        "fisher_past" => Look::new(SKIN_DARK, "#2a2018", Short, "#5a7a7a", "#c09050", "#5a5040").outfit(Woven).hat(Hat::Brimmed, "#d8c080").rolled().boots("#8a6a40"),
        "merchant_past" => Look::new(SKIN_MED, "#3a2a1a", Ponytail, "#8a5a4a", "#e0c070", "#5a4a3a").outfit(Woven).cloth("#d8ccaa").extra(Extra::Apron).boots("#8a6a40"),
        "kid_past" => Look::new(SKIN_MED, "#4a2a1a", Spiky, "#b09060", "#4a8a6a", "#6a5a40").outfit(Woven).child().boots("#8a6a40"),
        // past-era (Old Mere) folk: woven clothes
        "elder" | "thessaly" => Look::new(SKIN_MED, "#f0f0f4", Long, "#4a7a6a", "#d8b060", "#3a5a4a")
            .outfit(Robe)
            .body(Body::Old)
            .female()
            .top2("#e8dcc0")
            .eyes("#4a6a5a")
            .extra(Extra::Beads)
            .extra(Extra::Shawl),
        "orin" => Look::new(SKIN_LIGHT, "#dcdcdc", Bald, "#7a5a3a", "#d0a050", "#4a3a2a").outfit(Robe).body(Body::Old).top2("#c8b898").extra(Extra::Beard).extra(Extra::Sash),
        "priestess" => Look::new(SKIN_LIGHT, "#4a3a6a", Long, "#eeeef4", "#3aa0b0", "#c0c0d0").outfit(Robe).female().top2("#3aa0b0").extra(Extra::Circlet),
        "fisher" => Look::new(SKIN_DARK, "#2a2a2a", Short, "#a06a40", "#5a6a3a", "#4a4a3a").outfit(Vest).top2("#c8c0a0").hat(Hat::Brimmed, "#c8b070").rolled(),
        "acolyte_npc" => Look::new(SKIN_LIGHT, "#1a3a3a", Bald, "#2f6a5a", "#a0b090", "#203a34")
            .outfit(Robe)
            .hat(Hat::Hood, "#2f6a5a")
            .top2("#1e4a40")
            .eyes("#40f0d0")
            .extra(Extra::Mask),
        "hask_npc" => Look::new(SKIN_LIGHT, "#1a2a3a", Bald, "#1e2e52", "#d8a840", "#16203a")
            .outfit(Robe)
            .hat(Hat::Hood, "#1e2e52")
            .top2("#141c34")
            .eyes("#40f0d0")
            .metal("#d8a840")
            .extra(Extra::Mask)
            .extra(Extra::Sash),
        // ---------------- Chapter 2: Emberhold, year 88
        "kael" => Look::new("#b47a52", "#b0482a", Braid, "#c8a070", "#d86a2a", "#4a3a34")
            .outfit(Tunic)
            .body(Body::Stout)
            .female()
            .rolled()
            .top2("#e0c8a0")
            .eyes("#6a4a2a")
            .cloth("#7a4a2c")
            .belt("#4a3020")
            .boots("#3a2a24")
            .metal("#d89a48")
            .extra(Extra::LeatherApron)
            .extra(Extra::Gloves)
            .extra(Extra::Soot)
            .prop(Prop::Hammer),
        "forger" => Look::new(SKIN_DARK, "#3a2a22", Short, "#a8885e", "#c84a2a", "#3e3a38")
            .outfit(Tunic)
            .rolled()
            .hat(Hat::Kerchief, "#b83a26")
            .cloth("#6e4a30")
            .boots("#2e2622")
            .metal("#c89040")
            .extra(Extra::LeatherApron)
            .extra(Extra::Goggles)
            .extra(Extra::Gloves)
            .extra(Extra::Soot)
            .prop(Prop::Hammer),
        "forger2" => Look::new(SKIN_MED, "#4a2a1c", Ponytail, "#8a6a4e", "#e09030", "#4a3e36")
            .outfit(Tunic)
            .female()
            .rolled()
            .eyes("#5a3a22")
            .cloth("#5e3e2a")
            .boots("#3a2a22")
            .metal("#c89040")
            .hat(Hat::Kerchief, "#a8502a")
            .extra(Extra::LeatherApron)
            .extra(Extra::Gloves)
            .extra(Extra::Soot),
        "sigrun" => Look::new("#c88a5e", "#c4482a", Tousled, "#9a8a76", "#e07030", "#5a4e46")
            .outfit(Tunic)
            .female()
            .rolled()
            .eyes("#6a4a22")
            .cloth("#7a4a2c")
            .belt("#4a3020")
            .boots("#3a2a24")
            .metal("#c89040")
            .gem("#ff8a2a")
            .extra(Extra::LeatherApron)
            .extra(Extra::Soot)
            .extra(Extra::Shard),
        "ember_kid" => Look::new(SKIN_MED, "#3a2418", Spiky, "#9a8a76", "#c8582a", "#5a4e46")
            .outfit(Tunic)
            .child()
            .eyes("#6a3a1a")
            .boots("#4a3a30")
            .extra(Extra::Soot),
        "ember_elder" => Look::new("#a86e4a", "#dcd6d0", Bald, "#5a4a44", "#c8402a", "#3a302c")
            .outfit(Robe)
            .body(Body::Old)
            .top2("#9a8a7a")
            .eyes("#6a4a3a")
            .boots("#4a3a30")
            .gem("#ff8a2a")
            .glow("#ff9a3a")
            .extra(Extra::Beard)
            .extra(Extra::Shawl)
            .prop(Prop::Staff),
        "vesper" => Look::new("#ecdcdc", "#e8e6f2", Long, "#6a5e84", "#4e4664", "#3a3448")
            .outfit(Greatcoat)
            .body(Body::Tall)
            .female()
            .top2("#2e2a3c")
            .eyes("#8a6ab8")
            .boots("#2a2434")
            .belt("#3a3448")
            .metal("#b8b0c8")
            .glow("#b48cff")
            .extra(Extra::Tatters)
            .extra(Extra::Sorrow)
            .prop(Prop::BellLantern),
        // ---------------- Chapter 3: Rimehaven, year 1650
        "ilse" => Look::new(SKIN_MED, "#7a3426", Ponytail, "#5a4436", "#d0a040", "#4a4a40")
            .outfit(Coat)
            .female()
            .top2("#e8dcc0")
            .eyes("#4a7a3a")
            .cloth("#ece2cc")
            .boots("#3a2a24")
            .belt("#5a3a26")
            .metal("#d8a840")
            .extra(Extra::Goggles)
            .extra(Extra::FurTrim)
            .extra(Extra::Scarf)
            .extra(Extra::BrassHand)
            .cloth("#d8c8a8"),
        "rime_citizen" => Look::new(SKIN_LIGHT, "#6a4a30", Short, "#7a5a40", "#4a7aa0", "#4a4048")
            .outfit(Greatcoat)
            .top2("#d8ccb0")
            .hat(Hat::FurHood, "#6a4a34")
            .cloth("#e8dcc4")
            .boots("#3a2e2a")
            .metal("#c0a060")
            .extra(Extra::Scarf)
            .extra(Extra::Gloves),
        "rime_citizen2" => Look::new(SKIN_MED, "#2a1c1c", Bob, "#7a4a6a", "#e0b040", "#3e3646")
            .outfit(Greatcoat)
            .female()
            .top2("#e0d4c0")
            .eyes("#4a3a5a")
            .hat(Hat::FurCap, "#5a3a4a")
            .cloth("#d8cebc")
            .boots("#3a2a30")
            .metal("#d0b070")
            .extra(Extra::FurTrim)
            .extra(Extra::Scarf)
            .extra(Extra::Gloves),
        "rime_guard" => Look::new(SKIN_LIGHT, "#7a5436", Short, "#34466a", "#c83a3a", "#2a2e3e")
            .outfit(Greatcoat)
            .top2("#c8c8d0")
            .hat(Hat::FurCap, "#2a3450")
            .cloth("#d0c8b8")
            .boots("#24222a")
            .belt("#4a3424")
            .metal("#d8b050")
            .extra(Extra::FurTrim)
            .extra(Extra::Gloves)
            .prop(Prop::SteamLance),
        "rime_kid" => Look::new(SKIN_LIGHT, "#c08040", Short, "#d05a3a", "#f0d050", "#4a4a6a")
            .outfit(Greatcoat)
            .child()
            .eyes("#3a6aa0")
            .hat(Hat::Bobble, "#3a7ab0")
            .cloth("#f4f0e8")
            .boots("#5a3a2a")
            .metal("#f0d050")
            .belt("#3a5a8a")
            .extra(Extra::Scarf)
            .extra(Extra::Gloves),
        // ---------------- Chapter 4: the Hollow
        "echo_villager" => Look::new(SKIN_MED, "#6a4a2a", Short, "#8a7a5a", "#5a7a4a", "#5a4a3a").outfit(Tunic).top2("#d8ccb0").ghost(),
        _ => Look::new(SKIN_LIGHT, "#5a3a2a", Short, "#8a8478", "#a0a0a0", "#505058").outfit(Tunic),
    }
}

// ------------------------------------------------------------------ materials

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mt {
    Skin,
    Hair,
    Top,
    Top2,
    Acc,
    Pants,
    Boots,
    Belt,
    Metal,
    Hat,
    Wood,
    Cloth,
    Bone,
    Gem,
    Eye,
    White,
    Mouth,
    Glow,
    Ink,
    Iron,
}
const NM: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Px {
    m: Mt,
    t: u8,
    l: u8,
}

/// Char → (material, tone). Tones: 0 highlight, 1 base, 2 shadow, 3 deep.
fn ch_px(c: char) -> Option<(Mt, u8)> {
    use Mt::*;
    Some(match c {
        '+' => (Skin, 0),
        's' => (Skin, 1),
        'S' => (Skin, 2),
        '$' => (Skin, 3),
        '^' => (Hair, 0),
        'h' => (Hair, 1),
        'H' => (Hair, 2),
        '#' => (Hair, 3),
        '*' => (Top, 0),
        'c' => (Top, 1),
        'C' => (Top, 2),
        '%' => (Top, 3),
        ':' => (Top2, 0),
        'i' => (Top2, 1),
        'I' => (Top2, 2),
        ';' => (Top2, 3),
        '\'' => (Acc, 0),
        'a' => (Acc, 1),
        'A' => (Acc, 2),
        '&' => (Acc, 3),
        ',' => (Pants, 0),
        'p' => (Pants, 1),
        'P' => (Pants, 2),
        '=' => (Pants, 3),
        '`' => (Boots, 0),
        'b' => (Boots, 1),
        'B' => (Boots, 2),
        '~' => (Boots, 3),
        '"' => (Belt, 0),
        'l' => (Belt, 1),
        'L' => (Belt, 2),
        '_' => (Belt, 3),
        '!' => (Metal, 0),
        'm' => (Metal, 1),
        'M' => (Metal, 2),
        '|' => (Metal, 3),
        '{' => (Hat, 0),
        'y' => (Hat, 1),
        'Y' => (Hat, 2),
        '}' => (Hat, 3),
        '\\' => (Wood, 0),
        'd' => (Wood, 1),
        'D' => (Wood, 2),
        '/' => (Wood, 3),
        'u' => (Cloth, 0),
        'v' => (Cloth, 1),
        'V' => (Cloth, 2),
        '@' => (Cloth, 3),
        'j' => (Bone, 0),
        'n' => (Bone, 1),
        'N' => (Bone, 2),
        'q' => (Gem, 0),
        'g' => (Gem, 1),
        'G' => (Gem, 2),
        'Q' => (Eye, 0),
        'E' => (Eye, 1),
        'K' => (Eye, 3),
        'F' => (Eye, 2),
        'w' => (White, 0),
        'W' => (White, 1),
        'r' => (Mouth, 1),
        'R' => (Mouth, 2),
        'T' => (Glow, 0),
        't' => (Glow, 1),
        '7' => (Iron, 0),
        '8' => (Iron, 1),
        '9' => (Iron, 2),
        '0' => (Iron, 3),
        'k' => (Ink, 0),
        'o' => (Ink, 1),
        _ => return None,
    })
}

struct Doll {
    px: Vec<Option<Px>>,
    cur: u8,
    w: i32,
    h: i32,
}

impl Doll {
    fn new() -> Self {
        Self::sized(W, H)
    }
    fn sized(w: i32, h: i32) -> Self {
        Doll { px: vec![None; (w * h) as usize], cur: 0, w, h }
    }
    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { None } else { Some((y * self.w + x) as usize) }
    }
    fn set(&mut self, x: i32, y: i32, m: Mt, t: u8) {
        if let Some(i) = self.idx(x, y) {
            self.px[i] = Some(Px { m, t, l: self.cur });
        }
    }
    fn get(&self, x: i32, y: i32) -> Option<Px> {
        self.idx(x, y).and_then(|i| self.px[i])
    }
    fn clear(&mut self, x: i32, y: i32) {
        if let Some(i) = self.idx(x, y) {
            self.px[i] = None;
        }
    }
    fn tone(&mut self, x: i32, y: i32, t: u8) {
        if let Some(i) = self.idx(x, y) {
            if let Some(p) = self.px[i].as_mut() {
                p.t = t;
            }
        }
    }
    fn darken(&mut self, x: i32, y: i32, t: u8) {
        if let Some(i) = self.idx(x, y) {
            if let Some(p) = self.px[i].as_mut() {
                if !matches!(p.m, Mt::Ink | Mt::Eye | Mt::White | Mt::Glow) {
                    p.t = p.t.max(t);
                }
            }
        }
    }
    fn has(&self, x: i32, y: i32) -> bool {
        self.get(x, y).is_some()
    }
    fn is(&self, x: i32, y: i32, m: Mt) -> bool {
        self.get(x, y).map(|p| p.m == m).unwrap_or(false)
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, m: Mt, t: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, m, t);
            }
        }
    }
    /// Start a new depth layer.
    fn layer(&mut self) {
        self.cur = self.cur.saturating_add(1);
    }
    /// Give pixels of older layers that touch the current layer a darker tone
    /// (selective inner outline / contact shadow).
    fn separate(&mut self, t: u8) {
        let cur = self.cur;
        let mut marks = vec![];
        for y in 0..self.h {
            for x in 0..self.w {
                if let Some(p) = self.get(x, y) {
                    if p.l == cur {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            if let Some(q) = self.get(x + dx, y + dy) {
                                if q.l < cur {
                                    marks.push((x + dx, y + dy));
                                }
                            }
                        }
                    }
                }
            }
        }
        for (x, y) in marks {
            self.darken(x, y, t);
        }
    }
    /// Paint a text map. `flip` mirrors horizontally within the map width.
    fn paint(&mut self, ox: i32, oy: i32, rows: &[&str], flip: bool) {
        for (y, row) in rows.iter().enumerate() {
            let n = row.chars().count() as i32;
            for (x, ch) in row.chars().enumerate() {
                let px = if flip { ox + n - 1 - x as i32 } else { ox + x as i32 };
                let py = oy + y as i32;
                if ch == 'x' {
                    self.clear(px, py);
                } else if let Some((m, t)) = ch_px(ch) {
                    self.set(px, py, m, t);
                }
            }
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, m: Mt, t: u8) {
        let (mut x0, mut y0) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set(x0, y0, m, t);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
    fn line_pts(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
        let mut v = vec![];
        let (mut x0, mut y0) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            v.push((x0, y0));
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
        v
    }
}

struct Pal {
    r: [[Color; 4]; NM],
}

fn lift(c: Color, f: f32) -> Color {
    Color::new((c.r * f).min(1.0), (c.g * f).min(1.0), (c.b * f).min(1.0), 1.0)
}

/// 4-tone ramp: warm highlight, base, cool hue-shifted shadow, deep shadow.
fn ramp(b: Color) -> [Color; 4] {
    let warm = Color::new(1.0, 0.95, 0.80, 1.0);
    let cool = Color::new(0.20, 0.14, 0.38, 1.0);
    let deep = Color::new(0.10, 0.08, 0.24, 1.0);
    [mix(lift(b, 1.2), warm, 0.28), b, mix(shade(b, 0.74), cool, 0.26), mix(shade(b, 0.5), deep, 0.42)]
}

fn hair_ramp(b: Color) -> [Color; 4] {
    let lum = 0.3 * b.r + 0.6 * b.g + 0.1 * b.b;
    if lum > 0.7 {
        // pale hair needs stronger, cooler shading to keep its shape
        [hex("#ffffff"), mix(b, hex("#a8b0d0"), 0.3), mix(shade(b, 0.66), hex("#5a5a9a"), 0.35), mix(shade(b, 0.44), hex("#2a2a5a"), 0.45)]
    } else {
        let mut r = ramp(b);
        r[0] = mix(lift(b, 1.25), Color::new(1.0, 0.95, 0.8, 1.0), 0.18);
        r
    }
}

fn skin_ramp(b: Color) -> [Color; 4] {
    let warm = Color::new(1.0, 0.93, 0.82, 1.0);
    [
        mix(lift(b, 1.1), warm, 0.35),
        b,
        mix(shade(b, 0.82), Color::new(0.62, 0.28, 0.36, 1.0), 0.28),
        mix(shade(b, 0.62), Color::new(0.34, 0.14, 0.26, 1.0), 0.4),
    ]
}

impl Pal {
    fn new(l: &Look) -> Self {
        let mut r = [[BLACK; 4]; NM];
        r[Mt::Skin as usize] = skin_ramp(l.skin);
        r[Mt::Hair as usize] = hair_ramp(l.hair);
        r[Mt::Top as usize] = ramp(l.top);
        r[Mt::Top2 as usize] = ramp(l.top2);
        r[Mt::Acc as usize] = ramp(l.accent);
        r[Mt::Pants as usize] = ramp(l.pants);
        r[Mt::Boots as usize] = ramp(l.boots);
        r[Mt::Belt as usize] = ramp(l.belt);
        r[Mt::Metal as usize] = {
            let b = l.metal;
            [mix(b, hex("#fffbe8"), 0.6), b, mix(shade(b, 0.66), hex("#3a2a50"), 0.25), mix(shade(b, 0.42), hex("#1a1430"), 0.4)]
        };
        r[Mt::Hat as usize] = ramp(l.hat_col);
        r[Mt::Wood as usize] = [hex("#d8b07a"), hex("#a87a4a"), hex("#6e4a36"), hex("#45293a")];
        r[Mt::Cloth as usize] = ramp(l.cloth);
        r[Mt::Bone as usize] = [hex("#f4eedc"), hex("#d4ccb0"), hex("#98987e"), hex("#5a5e52")];
        r[Mt::Gem as usize] = match l.gem {
            None => [hex("#c8f4ff"), hex("#3aa8e8"), hex("#2a5ab0"), hex("#1a2a6a")],
            Some(b) => [mix(b, hex("#fff8d0"), 0.7), b, mix(shade(b, 0.6), hex("#3a1020"), 0.3), mix(shade(b, 0.36), hex("#1a0818"), 0.45)],
        };
        r[Mt::Eye as usize] = ramp(l.eyes);
        r[Mt::Eye as usize][1] = mix(l.eyes, hex("#1a1c2c"), 0.25);
        r[Mt::White as usize] = [hex("#ffffff"), hex("#e8eef4"), hex("#b0b8cc"), hex("#7a8098")];
        r[Mt::Mouth as usize] = [hex("#f0a0a0"), mix(l.skin, hex("#8a2a3a"), 0.55), mix(l.skin, hex("#4a1a2a"), 0.7), hex("#2a1020")];
        r[Mt::Glow as usize] = match l.glow {
            None => [hex("#e0fff8"), hex("#40f0d0"), hex("#20a0a0"), hex("#106070")],
            Some(b) => [mix(b, WHITE, 0.75), b, mix(shade(b, 0.62), hex("#2a1050"), 0.3), mix(shade(b, 0.38), hex("#140828"), 0.45)],
        };
        r[Mt::Iron as usize] = [hex("#e8f0f8"), hex("#98a4b8"), hex("#5a6280"), hex("#363a58")];
        r[Mt::Ink as usize] = [hex("#1a1c2c"), hex("#2c2440"), hex("#3a3050"), hex("#4a4060")];
        if l.ghost {
            // drain every ramp to a pale, cool grey-cyan (luminance kept, slightly lifted)
            for (mi, ramp) in r.iter_mut().enumerate() {
                for (ti, c) in ramp.iter_mut().enumerate() {
                    let lum = 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
                    let v = if mi == Mt::Ink as usize { lum } else { 0.22 + lum * 0.78 };
                    let g = Color::new(v * 0.80, v * 0.94, v * 1.04 + 0.04, 1.0);
                    *c = mix(g, hex("#2a3c5c"), if ti >= 2 { 0.18 } else { 0.0 });
                    c.r = c.r.min(1.0);
                    c.g = c.g.min(1.0);
                    c.b = c.b.min(1.0);
                }
            }
            r[Mt::Eye as usize] = [hex("#ffffff"), hex("#d8fff8"), hex("#80d8e0"), hex("#3a8090")];
        }
        Pal { r }
    }
    fn col(&self, m: Mt, t: u8) -> Color {
        self.r[m as usize][t.min(3) as usize]
    }
}

const OUTLINE: &str = "#1a1c2c";

fn resolve(d: &Doll, pal: &Pal) -> Canvas {
    let mut c = Canvas::new(d.w as usize, d.h as usize);
    for y in 0..d.h {
        for x in 0..d.w {
            if let Some(p) = d.get(x, y) {
                c.set(x, y, pal.col(p.m, p.t));
            }
        }
    }
    outline_tinted(&mut c, d, pal);
    c
}

/// Outline: dark ink, faintly tinted by the material it wraps (selective outline).
fn outline_tinted(c: &mut Canvas, d: &Doll, pal: &Pal) {
    let ol = hex(OUTLINE);
    let mut marks = vec![];
    for y in 0..d.h {
        for x in 0..d.w {
            if d.has(x, y) {
                continue;
            }
            let mut best: Option<Px> = None;
            for (dx, dy) in [(0, -1), (1, 0), (-1, 0), (0, 1)] {
                if let Some(p) = d.get(x + dx, y + dy) {
                    best = Some(p);
                }
            }
            if let Some(p) = best {
                let deep = pal.col(p.m, 3);
                let t = if matches!(p.m, Mt::Glow) { 0.6 } else { 0.22 };
                marks.push((x, y, mix(ol, deep, t)));
            }
        }
    }
    for (x, y, col) in marks {
        c.set(x, y, col);
    }
}

// ------------------------------------------------------------------ body metrics & poses

#[derive(Clone, Copy)]
struct Bm {
    face_y: i32,
    sh_y: i32,
    waist: i32,
    hip: i32,
    half: i32,
    belly: i32,
    hunch: i32,
}

fn metrics(b: Body) -> Bm {
    match b {
        Body::Normal => Bm { face_y: 5, sh_y: 16, waist: 23, hip: 24, half: 4, belly: 0, hunch: 0 },
        Body::Stout => Bm { face_y: 5, sh_y: 16, waist: 23, hip: 24, half: 5, belly: 1, hunch: 0 },
        Body::Old => Bm { face_y: 6, sh_y: 17, waist: 23, hip: 24, half: 4, belly: 0, hunch: 1 },
        Body::Child => Bm { face_y: 11, sh_y: 22, waist: 27, hip: 27, half: 3, belly: 0, hunch: 0 },
        Body::Tall => Bm { face_y: 3, sh_y: 14, waist: 22, hip: 23, half: 4, belly: 0, hunch: 0 },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Expr {
    Normal,
    Shut,
    Happy,
    Focus,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hold {
    Rest,
    Attack,
    Cast,
    Victory,
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    bob: i32,
    /// foot (x offset, lift) for leg 0 (viewer-left / far) and leg 1 (viewer-right / near)
    feet: [(i32, i32); 2],
    /// hand positions (top-left of the 2x2 hand) relative to the standing hand position
    hands: [(i32, i32); 2],
    head: (i32, i32),
    lean: i32,
    expr: Expr,
    hold: Hold,
    sway: i32,
}

impl Pose {
    fn base() -> Self {
        Pose { bob: 0, feet: [(0, 0), (0, 0)], hands: [(0, 0), (0, 0)], head: (0, 0), lean: 0, expr: Expr::Normal, hold: Hold::Rest, sway: 0 }
    }
}

fn pose_for(dir: usize, frame: usize) -> Pose {
    let mut p = Pose::base();
    match (dir, frame) {
        // ---------------- front / back walk
        (0 | 1, 1) => {
            p.feet = [(0, 0), (0, 1)];
            p.hands = [(0, -1), (0, 1)];
            p.sway = 1;
        }
        (0 | 1, 2) => {
            p.bob = -1;
            p.feet = [(0, 0), (0, 2)];
            p.hands = [(0, 0), (0, 0)];
        }
        (0 | 1, 3) => {
            p.feet = [(0, 1), (0, 0)];
            p.hands = [(0, 1), (0, -1)];
            p.sway = -1;
        }
        (0 | 1, 4) => {
            p.bob = -1;
            p.feet = [(0, 2), (0, 0)];
        }
        // ---------------- side walk (facing left). leg 0 = far, leg 1 = near
        (2, 1) => {
            p.feet = [(3, 0), (-3, 0)];
            p.hands = [(-3, -1), (3, -1)];
            p.sway = 1;
        }
        (2, 2) => {
            p.bob = -1;
            p.feet = [(1, 2), (0, 0)];
            p.hands = [(-1, 0), (1, 0)];
        }
        (2, 3) => {
            p.feet = [(-3, 0), (3, 0)];
            p.hands = [(3, -1), (-3, -1)];
            p.sway = -1;
        }
        (2, 4) => {
            p.bob = -1;
            p.feet = [(0, 0), (1, 2)];
            p.hands = [(1, 0), (-1, 0)];
        }
        // ---------------- battle poses
        (2, 5) => {
            p.bob = 1;
            p.lean = -1;
            p.feet = [(4, 0), (-4, 0)];
            p.hands = [(-5, -4), (-4, -3)];
            p.expr = Expr::Focus;
            p.hold = Hold::Attack;
        }
        (_, 5) => {
            p.bob = 1;
            p.feet = [(-1, 0), (1, 0)];
            p.hands = [(4, -2), (-4, -2)];
            p.expr = Expr::Focus;
            p.hold = Hold::Attack;
        }
        (2, 6) => {
            p.feet = [(2, 0), (-1, 0)];
            p.hands = [(-6, -10), (-7, -9)];
            p.expr = Expr::Focus;
            p.hold = Hold::Cast;
            p.head = (0, -1);
        }
        (_, 6) => {
            p.feet = [(-1, 0), (1, 0)];
            p.hands = [(0, -12), (0, -12)];
            p.expr = Expr::Focus;
            p.hold = Hold::Cast;
        }
        (2, 7) => {
            p.bob = 1;
            p.lean = 1;
            p.head = (1, 0);
            p.feet = [(3, 0), (1, 1)];
            p.hands = [(-3, -3), (3, -4)];
            p.expr = Expr::Shut;
        }
        (_, 7) => {
            p.bob = 1;
            p.feet = [(-1, 0), (1, 1)];
            p.hands = [(-1, -3), (1, -3)];
            p.expr = Expr::Shut;
            p.head = (0, 1);
        }
        (2, 8) => {
            p.bob = -1;
            p.feet = [(1, 0), (-1, 0)];
            p.hands = [(0, 0), (-1, -12)];
            p.expr = Expr::Happy;
            p.hold = Hold::Victory;
        }
        (_, 8) => {
            p.bob = -1;
            p.feet = [(-1, 0), (1, 0)];
            p.hands = [(1, -2), (1, -13)];
            p.expr = Expr::Happy;
            p.hold = Hold::Victory;
        }
        _ => {}
    }
    p
}

// ------------------------------------------------------------------ head templates

const FACE_D: [&str; 11] = [
    "..ssssss..",
    ".ssssssss.",
    "s+sssssssS",
    "s+sssssssS",
    "skksssskkS",
    "swEsssswES",
    "sFEssssFES",
    "s+ssssSsSS",
    ".sss$RssS.",
    "..SsssSS..",
    "...SSSS...",
];
const FACE_U: [&str; 11] = [
    "..ssssss..",
    ".ssssssss.",
    "ssssssssss",
    "ssssssssss",
    "ssssssssss",
    "SsssssssSS",
    "SsssssssSS",
    "SsssssssSS",
    ".SsssssSS.",
    "..SSSSSS..",
    "...SSSS...",
];
const FACE_S: [&str; 11] = [
    "...ssssss.",
    "..sssssssS",
    ".ssssssssS",
    ".+sssssssS",
    ".skkssssSS",
    ".swEssSsSS",
    "ssFEssSSsS",
    ".+sssssssS",
    ".Rsssss$S.",
    "..ssSSS$..",
    "...SSS....",
];

// ------------------------------------------------------------------ hair templates (14 wide, origin x=5, y=face_y-3)
// rows overlapping the face: face row r == hair row r+3; face cols 2..11 (down) / 1..10 (side)

struct HairSet {
    down: &'static [&'static str],
    up: &'static [&'static str],
    side: &'static [&'static str],
    /// drawn behind the body (long hair) per dir
    back_down: &'static [&'static str],
    back_side: &'static [&'static str],
}

const NONE: &[&str] = &[];

fn hair_set(h: Hair) -> HairSet {
    match h {
        Hair::Tousled => HairSet {
            down: &[
                "......h..h....",
                "...hh^hhh^h...",
                "..h^^^hhhhhh..",
                ".hh^hhh^hhhhH.",
                ".h^hhhhhhhhhHH",
                "h^hhhh^hhhhHHH",
                ".hhH#hhH#hhH#H",
                ".hH..h.Hh..HH.",
                ".hH........HH#",
                ".H#........H#.",
                "..#.........#.",
            ],
            up: &[
                ".....^h..h^...",
                "...hh^^hhh^h..",
                "..h^^hhhhhhhH.",
                ".h^^hhhhhhhhHh",
                ".h^hhhhhhhhhHH",
                "hh^hhhh^hhhhHH",
                ".hhhh^hhhhhHHH",
                ".hhhhhhhhhhHH#",
                ".hHhhhHhhhHHH.",
                "..HhH#hHhH#H..",
                "...#..#H.#....",
            ],
            side: &[
                "......h^.h^...",
                "....hh^^hhh^h.",
                "...h^^hhhhhhhh",
                "..h^^hhhh^hhhH",
                ".h^hhh^hhhhhHH",
                "hh^hhHhhhhhhHH",
                ".hhH^hHhhhhHHH",
                ".hH..hHHhhhHH#",
                "......Hh..hHH#",
                "......#H..hH#.",
                "...........#..",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Short => HairSet {
            down: &[
                "..............",
                "....hhhhhh....",
                "...h^^hhhhH...",
                "..h^^hhhhhhH..",
                "..h^hhhhhhHH..",
                ".hh^hhHhhhHHH.",
                ".hhHhHhhHhHHH.",
                ".hH........HH.",
                ".hH........H#.",
            ],
            up: &[
                "..............",
                "....hhhhhh....",
                "...h^^hhhhH...",
                "..h^^hhhhhhH..",
                "..h^hhhhhhHH..",
                ".hh^hhhhhhHHH.",
                ".hhhhhhhhhHHH.",
                ".hhhhhhhhhHH#.",
                ".HhhhhhhhHHH#.",
                "..#HhhhhHH#...",
            ],
            side: &[
                "..............",
                ".....hhhhhh...",
                "....h^^hhhhH..",
                "...h^^hhhhhhH.",
                "..h^hhhhhhhHH.",
                ".hh^hhhhhhhHHH",
                ".hhHhHHhhhhHHH",
                ".H....HhhhHHH#",
                "......H#..hH#.",
                "...........H#.",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Spiky => HairSet {
            down: &[
                "...h..h^..h...",
                "...hh.h^h.hh..",
                "..hh^^hhhhhH..",
                ".hh^^hhhh^hhH.",
                "hh^hh^hhhhhhHH",
                ".h^hhhhhhhhHH.",
                "hhHh^HhhHhHHHH",
                ".hH.H.HH.H.HH.",
                ".H..........H.",
            ],
            up: &[
                "...h..h^..h...",
                "...hh.h^h.hh..",
                "..hh^^hhhhhH..",
                ".hh^^hhhh^hhH.",
                "hh^hh^hhhhhhHH",
                ".h^hhhhhhhhHH.",
                "hhhhhhhhhhhHHH",
                ".hhhhhhhhhhHH.",
                "hHhhHhhHhhHHH#",
                ".H#.H#.H#.H#..",
            ],
            side: &[
                ".......h..h...",
                "....h.hh^hh.h.",
                "....hh^^hhhhhh",
                "...h^^hhhhhhhH",
                "..h^hhh^hhhhHH",
                "hh^hhhhhhhhhHHh",
                ".hhH^HhhhhhHHHH",
                ".H.H..HhhhhHH#.",
                "......H#..hHH#.",
                "..........H#...",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Bald => HairSet {
            down: &[
                "..............",
                "..............",
                "..............",
                ".....++.......",
                "....+.........",
                "..............",
                "..............",
                "..............",
                ".hH........Hh.",
                ".hH........Hh.",
                "..H........H..",
            ],
            up: &[
                "..............",
                "..............",
                "..............",
                "..............",
                "..............",
                "..............",
                "..............",
                "..............",
                ".hH........HH.",
                ".hhHhhhhhhHHh.",
                "..HhhhhhhhHH..",
                "...HHHHHHH....",
            ],
            side: &[
                "..............",
                "..............",
                "..............",
                ".....++.......",
                "....+.........",
                "..............",
                "..............",
                "..............",
                ".........hhHH.",
                "........HhhHH.",
                ".........HHH..",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Bun => HairSet {
            down: &[
                ".....^hhH.....",
                "....h^hhhH....",
                "....hhhhHH....",
                "..h^^hhhhhH...",
                ".h^^hhhhhhhH..",
                ".h^hhhHhhhhHH.",
                ".hhhH....HHHH.",
                ".hH........HH.",
                ".hH........H#.",
            ],
            up: &[
                ".....^hhH.....",
                "....h^hhhH....",
                "....hHhhHH....",
                "..h^^#HH#hH...",
                ".h^^hhhhhhhH..",
                ".h^hhhhhhhhHH.",
                ".hhhhhhhhhhHH.",
                ".hhhhhhhhhhHH.",
                ".HhhhhhhhhHH#.",
                "..#HhhhhhHH#..",
            ],
            side: &[
                "..........^hH.",
                ".........^hhhH",
                "....hhhhhhhhHH",
                "...h^^hhhhhH#.",
                "..h^hhhhhhhhH.",
                ".hh^hhhhhhhHHH",
                ".hhH..HhhhhHHH",
                ".H....HhhhHHH#",
                "......H#..hH#.",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Bob => HairSet {
            down: &[
                "..............",
                "....hhhhhh....",
                "...h^^hhhhH...",
                "..h^^hhhhhhH..",
                ".h^hhhhhhhhHH.",
                ".h^hhhhhhhhHH.",
                ".hhhhhhhhhHHH.",
                ".hhH......HHH.",
                ".hH........HH.",
                ".hH........H#.",
                ".hH........H#.",
                "..H........#..",
            ],
            up: &[
                "..............",
                "....hhhhhh....",
                "...h^^hhhhH...",
                "..h^^hhhhhhH..",
                ".h^hhhhhhhhHH.",
                ".h^hhhhhhhhHH.",
                ".hhhhhhhhhhHH.",
                ".hhhhhhhhhhHH.",
                ".hhhhhhhhhHHH.",
                ".hhhhhhhhhHH#.",
                ".HhhhhhhhHHH#.",
                "..HHHHHHHH##..",
            ],
            side: &[
                "..............",
                ".....hhhhhh...",
                "....h^^hhhhH..",
                "...h^^hhhhhhH.",
                "..h^hhhhhhhhHH",
                ".hh^hhhhhhhhHH",
                ".hhhhHHhhhhhHH",
                ".hH...HhhhhHHH",
                "......HhhhhHH#",
                "......HhhhhHH#",
                "......HhhhHHH#",
                ".......HHHH##.",
            ],
            back_down: NONE,
            back_side: NONE,
        },
        Hair::Long | Hair::Wavy | Hair::Braid | Hair::Ponytail => {
            let wavy = h == Hair::Wavy;
            HairSet {
                down: &[
                    "..............",
                    "....hhhhhh....",
                    "...h^^hhhhH...",
                    "..h^^hhhhhhH..",
                    ".h^hhh^hhhhHH.",
                    ".h^hhhhhhhhHH.",
                    ".hhhhHhhHhhHHH",
                    ".hhH.H..H.HHH.",
                    ".hH........HH.",
                    ".hH........H#.",
                ],
                up: if h == Hair::Braid || h == Hair::Ponytail {
                    &[
                        "..............",
                        "....hhhhhh....",
                        "...h^^hhhhH...",
                        "..h^^hhhhhhH..",
                        ".h^hhh^hhhhHH.",
                        ".h^hhhhhhhhHH.",
                        ".hhhhhhhhhhHH.",
                        ".hhhhhhhhhhHH.",
                        ".hhhhhhhhhHHH.",
                        ".Hhhhh#hhhHH#.",
                        "..#HHh#hHH#...",
                    ]
                } else {
                    &[
                        "..............",
                        "....hhhhhh....",
                        "...h^^hhhhH...",
                        "..h^^hhhhhhH..",
                        ".h^hhh^hhhhHH.",
                        ".h^hhhhhhhhHH.",
                        ".hh^hhHhh^hHHH",
                        ".hhh^hHhh^hHHH",
                        ".hHhh^Hhhh^HHH",
                        ".hHhhh^Hhh^HH#",
                        ".hHh^hhHhhhHH#",
                        "..HhhhHhh^HH#.",
                        "..Hhh^Hhh^HH#.",
                        "...HhhHhhHH#..",
                        "...HhhHhhHH#..",
                        "....HhHhH##...",
                        "....#H#H#.....",
                    ]
                },
                side: if h == Hair::Braid || h == Hair::Ponytail {
                    &[
                        "..............",
                        ".....hhhhhh...",
                        "....h^^hhhhH..",
                        "...h^^hhhhhhH.",
                        "..h^hhh^hhhhHH",
                        ".hh^hhhhhhhhHH",
                        ".hhhhHHhhhhhHH",
                        ".hH...HhhhhHHH",
                        "......HhhhhHH#",
                        "......H#..HH#.",
                    ]
                } else if wavy {
                    &[
                        "..............",
                        ".....hhhhhh...",
                        "....h^^hhhhH..",
                        "...h^^hhhhhhH.",
                        "..h^hhh^hhhhHH",
                        ".hh^hhhhhhhhHH",
                        ".hhhhHHhhhhhHH",
                        ".hH...HhhhhhHH",
                        "......HhhhhhHH",
                        "......HHhhh^hH",
                        ".......Hhh^hhH",
                        "......HHhhhhHH",
                        ".......HhhhHH#",
                        ".......HhhHHH#",
                        "........HHH##.",
                    ]
                } else {
                    &[
                        "..............",
                        ".....hhhhhh...",
                        "....h^^hhhhH..",
                        "...h^^hhhhhhH.",
                        "..h^hhh^hhhhHH",
                        ".hh^hhhhhhhhHH",
                        ".hhhhHHhhhhhHH",
                        ".hH...H^hhhhHH",
                        "......Hh^hhhHH",
                        "......Hhh^hhH#",
                        ".......Hhh^hH#",
                        ".......Hhhh^H#",
                        "........Hhhh#.",
                        "........Hhh^#.",
                        "........HhhH#.",
                        ".........HhH#.",
                        ".........Hh#..",
                        "..........#...",
                    ]
                },
                back_down: if h == Hair::Braid || h == Hair::Ponytail {
                    NONE
                } else if wavy {
                    &[
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "hH..........Hh",
                        "Hh..........hH",
                        "hH..........HH",
                        "Hh..........H#",
                        "hH..........HH",
                        ".H..........#.",
                    ]
                } else {
                    &[
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        "..............",
                        ".h..........HH",
                        "hh..........HH",
                        "hH..........HH",
                        "hH..........H#",
                        "hH..........H#",
                        "HH..........##",
                        ".H...........#",
                    ]
                },
                back_side: NONE,
            }
        }
        Hair::Hood | Hair::Cap => hair_set(Hair::Short),
    }
}

// ------------------------------------------------------------------ hats

fn hat_maps(h: Hat, dir: usize) -> &'static [&'static str] {
    match (h, dir) {
        (Hat::Cap, 0) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{yyyyyyyY..",
            "..yyyyyyyyYY..",
            "..aaaaaaaaaa..",
            "..YYY}}}}YYY..",
        ],
        (Hat::Cap, 1) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{yyyyyyyY..",
            "..yyyyyyyyYY..",
            "..aaaaaaaaAA..",
        ],
        (Hat::Cap, _) => &[
            "..............",
            ".....yyyyyy...",
            "....y{{yyyyY..",
            "...y{yyyyyyYY.",
            "...yyyyyyyYYY.",
            "...aaaaaaaaAA.",
            "YYYYY.........",
        ],
        (Hat::Brimmed, 0) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "...y{yyyyyY...",
            "...AAAAAAAA...",
            "{yyyyyyyyyyyyY",
            ".YYY}}}}}}YYY.",
        ],
        (Hat::Brimmed, 1) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "...y{yyyyyY...",
            "...AAAAAAAA...",
            "{yyyyyyyyyyyyY",
            ".YYYYYYYYYYYY.",
        ],
        (Hat::Brimmed, _) => &[
            "..............",
            ".....yyyyyy...",
            "....y{{yyyyY..",
            "....y{yyyyyY..",
            "....AAAAAAAA..",
            "{yyyyyyyyyyyyY",
            ".YYY}}}}}YYYY.",
        ],
        (Hat::Helmet, 0) => &[
            "......mm......",
            "....m!!mmM....",
            "...m!!mmmmM...",
            "..m!mmmmmmMM..",
            "..m!mmmmmmMM..",
            ".MmmmmmmmmmM|.",
            ".|MMMMMMMMMM|.",
            "..|........|..",
            "..|........|..",
        ],
        (Hat::Helmet, 1) => &[
            "......mm......",
            "....m!!mmM....",
            "...m!!mmmmM...",
            "..m!mmmmmmMM..",
            "..m!mmmmmmMM..",
            ".MmmmmmmmmmM|.",
            ".|MMMMMMMMMM|.",
            "..|MMMMMMMM|..",
            "..||||||||||..",
        ],
        (Hat::Helmet, _) => &[
            ".......mm.....",
            ".....m!!mmM...",
            "....m!!mmmmM..",
            "...m!mmmmmmMM.",
            "...m!mmmmmmMM.",
            ".MmmmmmmmmmmM|",
            ".|MMMMMMMMMMM|",
            "........|MMM|.",
            "........||||..",
        ],
        (Hat::Kerchief, 0) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{y{yy{yyY..",
            "..y{yyyyyyYY..",
            "..yyyYyyyYYY..",
            "..Y........Y..",
        ],
        (Hat::Kerchief, 1) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{y{yy{yyY..",
            "..y{yyyyyyYY..",
            "..yyyyyyyYYY..",
            "..YyyyyyyyY}..",
            "....YyyY}.....",
            ".....yY.......",
            "....yY.y......",
        ],
        (Hat::Kerchief, _) => &[
            "..............",
            ".....yyyyyy...",
            "....y{{yyyyY..",
            "...y{y{yy{yYY.",
            "...y{yyyyyyYY.",
            "...yyYyyyyYYYy",
            "...Y.....YY}yY",
            "............YY",
        ],
        (Hat::Hood, 0) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{yyyyyyyY..",
            ".y{yyyyyyyyYY.",
            ".y{YYYYYYYYYY.",
            "yyY}}}}}}}}YYY",
            "yyY........YYY",
            "yyY........YY}",
            "yyY........YY}",
            "yyY........YY}",
            "yyyY......YYY}",
            "yyyY......YYY}",
            ".yyyY....YYY}.",
        ],
        (Hat::Hood, 1) => &[
            "..............",
            "....y{{yyy....",
            "...y{{{yyyY...",
            "..y{{yyyYyyY..",
            ".y{{yyyyYyyYY.",
            ".y{yyyyyYyyYY.",
            "y{{yyyyyYyyYYY",
            "y{yyyyyYyYyYYY",
            "y{yyYyyYyyYYY}",
            "y{yyYyyYyyYYY}",
            "y{yYyyyYyyyYY}",
            "yyyYy{yYyyyYY}",
            "yyYyy{yYyyYYY}",
            ".yYyy{YyyyYY}.",
            "..YYY}}}YYY}..",
        ],
        (Hat::Hood, _) => &[
            "..............",
            ".....yyyyyy...",
            "....y{{yyyyY..",
            "...y{yyyyyyYY.",
            "..y{yyyyyyyyYY",
            "..yYYyyyyyyyYY",
            ".y}..YyyyyyyYY",
            ".y}..YyyyyyyY}",
            ".y}..YyyyyyyY}",
            ".y}..YyyyyyyY}",
            "..Y..YyyyyyyY}",
            "..Y.YyyyyyyYY}",
            "....YyyyyyyY}.",
            "...YyyyyyyYY}.",
        ],
        (Hat::FurHood, d) => hat_maps(Hat::Hood, d),
        (Hat::FurCap, 0) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{yyyyyyYY..",
            "..uvvuvvvvVV..",
            ".uvvvvvvvvvVV.",
            ".vV@......@VV.",
            ".uV........VV.",
            ".vV........V@.",
            "..V........@..",
        ],
        (Hat::FurCap, 1) => &[
            "..............",
            "....yyyyyy....",
            "...y{{yyyyY...",
            "..y{yyyyyyYY..",
            "..yyyyyyyyYY..",
            ".uvvuvvvvvvVV.",
            ".vvvvvvvvvvVV.",
            ".uV........VV.",
            ".vV........V@.",
            "..V........@..",
        ],
        (Hat::FurCap, _) => &[
            "..............",
            ".....yyyyyy...",
            "....y{{yyyyY..",
            "...y{yyyyyyYY.",
            "..uvvuvvvvvVV.",
            ".uvvvvvvvvvvV.",
            "........uvVV..",
            "........vvVV..",
            "........vVV@..",
            ".........V@...",
        ],
        (Hat::Bobble, 0) => &[
            "......uv......",
            ".....uvvV.....",
            "...y{{yyyyY...",
            "..y{yyyyyyYY..",
            "..aaaaaaaaAA..",
            "..YyYyYyYyYY..",
            ".yY........YY.",
            ".yY........Y}.",
            "..u........V..",
            "..v........@..",
        ],
        (Hat::Bobble, 1) => &[
            "......uv......",
            ".....uvvV.....",
            "...y{{yyyyY...",
            "..y{yyyyyyYY..",
            "..aaaaaaaaAA..",
            "..YyYyYyYyYY..",
            ".yYyyyyyyyYY..",
            ".yY........Y}.",
            "..u........V..",
            "..v........@..",
        ],
        (Hat::Bobble, _) => &[
            ".......uv.....",
            "......uvvV....",
            "....y{{yyyyY..",
            "...y{yyyyyyYY.",
            "...aaaaaaaaAA.",
            "...YyYyYyYyYY.",
            "........yyYY..",
            "........yYY}..",
            ".........uV...",
            ".........v@...",
        ],
        _ => NONE,
    }
}

// ------------------------------------------------------------------ frame builder

struct Ctx<'a> {
    l: &'a Look,
    bm: Bm,
    p: Pose,
    dir: usize,
}

impl<'a> Ctx<'a> {
    fn face_y(&self) -> i32 {
        self.bm.face_y + self.p.bob + self.p.head.1
    }
    fn head_x(&self) -> i32 {
        self.p.head.0 + self.p.lean + if self.dir == 2 { -self.bm.hunch } else { 0 }
    }
    fn sh_y(&self) -> i32 {
        self.bm.sh_y + self.p.bob
    }
    fn waist(&self) -> i32 {
        self.bm.waist + self.p.bob
    }
    fn long_skirt(&self) -> bool {
        matches!(self.l.outfit, Outfit::Robe | Outfit::Dress)
    }
    /// rows below waist the garment hangs (0 = ends at waist)
    fn hem(&self) -> i32 {
        match self.l.outfit {
            Outfit::Coat => 4,
            Outfit::Frock => 5,
            Outfit::Woven => 3,
            Outfit::Armor => 2,
            Outfit::Tunic | Outfit::Striped | Outfit::Vest => 1,
            Outfit::Jacket => 1,
            Outfit::Robe | Outfit::Dress => 99,
            Outfit::Greatcoat => (H - 4 - self.bm.waist).clamp(1, 6),
        }
    }
    fn sleeve_mat(&self) -> Mt {
        match self.l.outfit {
            Outfit::Vest => Mt::Top2,
            Outfit::Armor => Mt::Pants,
            _ => Mt::Top,
        }
    }
    /// standing hand positions (top-left of 2x2) for hand 0/1
    fn hand_base(&self, i: usize) -> (i32, i32) {
        let w = self.waist();
        let half = self.bm.half;
        match self.dir {
            2 => {
                if i == 1 {
                    (11, w - 1)
                } else {
                    (12, w - 1)
                }
            }
            _ => {
                if i == 0 {
                    (12 - half - 2, w - 1)
                } else {
                    (12 + half, w - 1)
                }
            }
        }
    }
    fn hand(&self, i: usize) -> (i32, i32) {
        let (x, y) = self.hand_base(i);
        let o = self.p.hands[i];
        (x + o.0, y + o.1)
    }
    fn shoulder(&self, i: usize) -> (i32, i32) {
        let s = self.sh_y() + 1;
        let half = self.bm.half;
        match self.dir {
            2 => {
                if i == 1 {
                    (11 + self.p.lean, s)
                } else {
                    (12 + self.p.lean, s)
                }
            }
            _ => {
                if i == 0 {
                    (12 - half - 2, s)
                } else {
                    (12 + half, s)
                }
            }
        }
    }
}

fn build_frame(l: &Look, dir: usize, frame: usize) -> Canvas {
    let pal = Pal::new(l);
    let mut d = build_doll(l, dir, frame);
    if l.ghost {
        // echoes fade out towards the ground (dithered, SNES style)
        for y in 27..H {
            for x in 0..W {
                if y >= 30 || (y >= 28 && (x + y) % 2 == 0) || (y == 27 && (x + y) % 4 == 0) {
                    d.clear(x, y);
                }
            }
        }
    }
    resolve(&d, &pal)
}

fn build_doll(l: &Look, dir: usize, frame: usize) -> Doll {
    let bm = metrics(l.body);
    let mut p = pose_for(dir, frame);
    if l.body == Body::Child {
        // children: smaller arm motions
        for h in p.hands.iter_mut() {
            h.1 = h.1.max(-9);
        }
    }
    adjust_pose_for_prop(l, dir, frame, &mut p);
    let c = Ctx { l, bm, p, dir };
    let mut d = Doll::new();
    match dir {
        0 => {
            back_items(&mut d, &c);
            draw_hair_back(&mut d, &c);
            d.layer();
            draw_legs(&mut d, &c);
            d.layer();
            draw_torso(&mut d, &c);
            draw_extras_body(&mut d, &c);
            d.layer();
            draw_head(&mut d, &c);
            draw_neck_extras(&mut d, &c);
            for i in 0..2 {
                d.layer();
                draw_arm(&mut d, &c, i);
                d.separate(2);
            }
            draw_held(&mut d, &c);
        }
        1 => {
            d.layer();
            draw_held(&mut d, &c);
            draw_legs(&mut d, &c);
            d.layer();
            draw_torso(&mut d, &c);
            draw_extras_body(&mut d, &c);
            for i in 0..2 {
                d.layer();
                draw_arm(&mut d, &c, i);
                d.separate(2);
            }
            d.layer();
            draw_head(&mut d, &c);
            draw_neck_extras(&mut d, &c);
            d.layer();
            back_items(&mut d, &c);
        }
        _ => {
            // far arm behind everything
            draw_arm(&mut d, &c, 0);
            draw_held_far(&mut d, &c);
            d.layer();
            back_items(&mut d, &c);
            d.layer();
            if has_tail(l) {
                coat_tail(&mut d, &c);
                d.layer();
            }
            draw_legs(&mut d, &c);
            d.separate(3);
            d.layer();
            draw_torso(&mut d, &c);
            draw_extras_body(&mut d, &c);
            d.layer();
            draw_head(&mut d, &c);
            draw_neck_extras(&mut d, &c);
            d.layer();
            draw_arm(&mut d, &c, 1);
            d.separate(3);
            draw_held(&mut d, &c);
        }
    }
    d
}

/// Characters carrying a staff/spear/lantern/cane keep that hand steady.
fn adjust_pose_for_prop(l: &Look, dir: usize, frame: usize, p: &mut Pose) {
    if frame > 4 {
        return;
    }
    match (l.prop, dir) {
        (Prop::Staff | Prop::Spear | Prop::SteamLance, 2) => p.hands[1] = (-6, -3),
        (Prop::Staff | Prop::Spear | Prop::SteamLance, 0) => p.hands[1] = (1, -1),
        (Prop::Lantern | Prop::BellLantern, 2) => p.hands[1] = (-3, -2),
        (Prop::BellLantern, 0) => p.hands[1] = (0, -1),
        (Prop::Hammer, 2) => p.hands[1] = (-2, -5),
        (Prop::Hammer, _) => p.hands[1] = (-1, -5),
        (Prop::Cane, 2) => p.hands[1] = (-3, -1),
        _ => {}
    }
}

// ------------------------------------------------------------------ legs

fn draw_legs(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let hip = c.bm.hip + c.p.bob;
    let child = l.body == Body::Child;
    if c.long_skirt() {
        draw_feet_under_skirt(d, c);
        return;
    }
    let boot_h = if child { 2 } else { 3 };
    for i in 0..2 {
        let (fx, lift) = c.p.feet[i];
        let foot_bottom = H - 1 - lift;
        let top_boot = foot_bottom - boot_h + 1;
        match c.dir {
            0 | 1 => {
                let lx = if i == 0 { 8 } else { 13 } + fx;
                // trouser leg
                for y in hip..top_boot {
                    for k in 0..3 {
                        let x = lx + k;
                        let t = if i == 0 && k == 0 && y < hip + 3 { 0 } else if k == 2 { 2 } else { 1 };
                        d.set(x, y, Mt::Pants, t);
                    }
                }
                // knee crease
                if top_boot - hip > 4 {
                    d.tone(lx + 1, top_boot - 2, 2);
                }
                // boots
                let bx = if i == 0 { lx - 1 } else { lx };
                for y in top_boot..=foot_bottom {
                    for k in 0..4 {
                        let x = bx + k;
                        let edge = if i == 0 { k == 0 } else { k == 3 };
                        if y == top_boot && edge {
                            continue;
                        }
                        let t = if y == top_boot { 0 } else if y == foot_bottom { 2 } else if k == 3 { 2 } else { 1 };
                        d.set(x, y, Mt::Boots, t);
                    }
                }
                if c.dir == 0 {
                    // toe cap highlight
                    d.tone(bx + 1, foot_bottom - 1, 0);
                } else {
                    // heels
                    for k in 0..4 {
                        d.tone(bx + k, foot_bottom, 3);
                    }
                }
            }
            _ => {
                // side: leg from hip to foot, 3 wide. leg 0 far (drawn darker)
                let far = i == 0;
                let hx = 10 + c.p.lean;
                let fxp = 10 + fx;
                let pts = Doll::line_pts(hx, hip, fxp, top_boot - 1);
                for (x, y) in pts {
                    for k in 0..3 {
                        let t = if far { 2 + (k == 2) as u8 } else if k == 0 { 1 } else if k == 2 { 2 } else { 1 };
                        d.set(x + k, y, Mt::Pants, t);
                    }
                }
                // boot pointing left
                for y in top_boot..=foot_bottom {
                    let (x0, x1) = if y == top_boot { (fxp, fxp + 2) } else if y == foot_bottom { (fxp - 2, fxp + 2) } else { (fxp - 1, fxp + 2) };
                    for x in x0..=x1 {
                        let t = if far {
                            2
                        } else if y == top_boot {
                            0
                        } else if y == foot_bottom {
                            2
                        } else if x == x1 {
                            2
                        } else {
                            1
                        };
                        d.set(x, y, Mt::Boots, t);
                    }
                }
                if !far {
                    d.tone(fxp - 1, foot_bottom - 1, 0);
                }
            }
        }
    }
    // crotch / hip band
    match c.dir {
        0 | 1 => {
            let half = c.bm.half;
            d.rect(12 - half, hip, half * 2, 1, Mt::Pants, 1);
            d.tone(12 + half - 1, hip, 2);
            d.set(11, hip + 1, Mt::Pants, 2);
            d.set(12, hip + 1, Mt::Pants, 2);
        }
        _ => {}
    }
}

fn draw_feet_under_skirt(d: &mut Doll, c: &Ctx) {
    for i in 0..2 {
        let (fx, lift) = c.p.feet[i];
        let y = H - 1 - lift.min(1);
        match c.dir {
            0 | 1 => {
                let x = if i == 0 { 9 } else { 12 } + fx;
                d.rect(x, y - 1, 3, 2, Mt::Boots, 1);
                d.tone(x + 2, y, 2);
                d.tone(x, y - 1, 0);
            }
            _ => {
                let x = 9 + fx;
                let far = i == 0;
                d.rect(x, y - 1, 4, 2, Mt::Boots, if far { 2 } else { 1 });
                d.set(x - 1, y, Mt::Boots, if far { 2 } else { 1 });
                if !far {
                    d.tone(x, y - 1, 0);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ torso & garments

fn draw_torso(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let sh = c.sh_y();
    let w = c.waist();
    let half = c.bm.half;
    let lean = c.p.lean;
    let side = c.dir == 2;
    let back = c.dir == 1;
    let top = Mt::Top;
    // neck
    if side {
        d.rect(11 + lean, sh - 1, 3, 2, Mt::Skin, 2);
    } else {
        d.rect(11, sh - 1, 2, 2, Mt::Skin, 2);
    }
    // body block
    for y in sh..=w {
        let (x0, x1) = if side {
            let bulge = if c.bm.belly > 0 && y > sh + 2 { 1 } else { 0 };
            let x0 = 9 + lean - bulge - if y == sh { -1 } else { 0 };
            (x0, 14 + lean)
        } else {
            let b = if c.bm.belly > 0 && y >= sh + 3 && y <= w - 1 { 1 } else { 0 };
            if y == sh { (12 - half + 1, 12 + half - 2) } else { (12 - half - b, 12 + half - 1 + b) }
        };
        for x in x0..=x1 {
            let t = if side {
                if x == x1 || x == x1 - 1 && y > sh + 3 { 2 } else if x == x0 && y < w - 2 { 0 } else { 1 }
            } else {
                let rel = x - x0;
                let n = x1 - x0;
                if rel >= n - 1 || y == w { 2 } else if rel == 0 && y < w - 1 && !back { 0 } else { 1 }
            };
            d.set(x, y, top, t);
        }
    }
    // shoulder highlight
    if !side {
        d.tone(12 - half + 1, sh, 0);
        d.tone(12 - half + 2, sh, 0);
    }

    // outfit specifics
    match l.outfit {
        Outfit::Coat => {
            if c.dir == 0 {
                // V neck showing the shirt, lapels, closed coat with buttons
                d.set(11, sh, Mt::Top2, 0);
                d.set(12, sh, Mt::Top2, 1);
                d.set(11, sh + 1, Mt::Top2, 1);
                d.set(12, sh + 1, Mt::Top2, 2);
                d.set(12, sh + 2, Mt::Top2, 2);
                d.set(10, sh, top, 0);
                d.set(10, sh + 1, top, 0);
                d.set(11, sh + 2, top, 0);
                d.set(13, sh + 1, top, 2);
                d.set(13, sh, top, 2);
                for y in sh + 3..w - 1 {
                    d.set(12, y, top, 3);
                }
                d.set(11, sh + 4, Mt::Metal, 0);
                d.set(11, sh + 6, Mt::Metal, 0);
            } else if back {
                // center back seam
                for y in sh + 3..=w {
                    d.tone(12, y, 2);
                }
            } else {
                d.set(9 + lean, sh + 1, Mt::Top2, 1);
                d.set(9 + lean, sh + 2, Mt::Top2, 2);
            }
            // belt
            for x in 0..W {
                if d.is(x, w - 1, top) || d.is(x, w - 1, Mt::Top2) {
                    d.set(x, w - 1, Mt::Belt, if x % 3 == 0 { 2 } else { 1 });
                }
            }
            if c.dir == 0 {
                d.set(11, w - 1, Mt::Metal, 0);
                d.set(12, w - 1, Mt::Metal, 1);
            }
            draw_coat_tail(d, c);
        }
        Outfit::Greatcoat => {
            if c.dir == 0 {
                // high collar showing a sliver of shirt, double-breasted front
                d.set(11, sh, Mt::Top2, 1);
                d.set(12, sh, Mt::Top2, 2);
                d.set(10, sh, top, 0);
                d.set(13, sh, top, 2);
                for y in sh + 1..=w {
                    d.set(13, y, top, 3);
                }
                for y in (sh + 2..w - 1).step_by(2) {
                    d.set(11, y, Mt::Metal, 0);
                    d.set(14, y, Mt::Metal, 2);
                }
            } else if back {
                for y in sh + 3..=w {
                    d.tone(12, y, 2);
                }
            } else {
                d.set(9 + lean, sh, Mt::Top2, 1);
                d.set(10 + lean, sh + 2, Mt::Metal, 1);
                d.set(10 + lean, sh + 4, Mt::Metal, 1);
            }
            if !l.has(Extra::Tatters) {
                for x in 0..W {
                    if d.is(x, w - 1, top) || d.is(x, w - 1, Mt::Top2) || d.is(x, w - 1, Mt::Metal) {
                        d.set(x, w - 1, Mt::Belt, if x % 3 == 0 { 2 } else { 1 });
                    }
                }
                if c.dir == 0 {
                    d.set(12, w - 1, Mt::Metal, 0);
                }
            }
            draw_coat_tail(d, c);
        }
        Outfit::Frock => {
            if c.dir == 0 {
                for y in sh + 1..=w - 2 {
                    d.set(11, y, Mt::Top2, 1);
                    d.set(12, y, Mt::Top2, 2);
                }
                d.set(11, sh, Mt::Top2, 0);
                d.set(12, sh, Mt::Top2, 1);
                for y in (sh + 2..w - 1).step_by(2) {
                    d.set(10, y, Mt::Metal, 1);
                    d.set(13, y, Mt::Metal, 2);
                }
            }
            draw_coat_tail(d, c);
        }
        Outfit::Jacket => {
            if c.dir == 0 {
                // open collar, undershirt
                d.set(11, sh, Mt::Top2, 0);
                d.set(12, sh, Mt::Top2, 1);
                d.set(11, sh + 1, Mt::Top2, 1);
                d.set(12, sh + 1, Mt::Top2, 2);
                d.set(10, sh, top, 0);
                d.set(13, sh, top, 2);
                // zipper / placket
                for y in sh + 2..=w {
                    d.set(12, y, top, 3);
                }
                // chest pockets
                d.set(9, sh + 3, top, 2);
                d.set(10, sh + 3, top, 2);
                d.set(14, sh + 3, top, 3);
                d.set(13, sh + 3, top, 3);
            } else if back {
                for y in sh + 2..w {
                    d.tone(12 - half + 1, y, 2);
                }
            } else {
                d.set(9 + lean, sh, Mt::Top2, 0);
                d.set(10 + lean, sh + 3, top, 2);
            }
        }
        Outfit::Tunic | Outfit::Woven => {
            if c.dir == 0 {
                // neckline
                d.set(11, sh, Mt::Skin, 2);
                d.set(12, sh, Mt::Skin, 2);
                d.set(11, sh + 1, Mt::Skin, 3);
                d.set(12, sh + 1, top, 3);
            }
            // belt / sash
            let by = if l.outfit == Outfit::Woven { w - 1 } else { w };
            for x in 0..W {
                if d.is(x, by, top) {
                    d.set(x, by, Mt::Belt, 1);
                }
            }
            if l.outfit == Outfit::Woven {
                // woven band across chest
                for x in 0..W {
                    if d.is(x, sh + 2, top) {
                        d.set(x, sh + 2, Mt::Acc, if (x + sh) % 2 == 0 { 1 } else { 2 });
                    }
                }
                draw_coat_tail(d, c);
            } else {
                // tunic hem drops one row below the belt
                for x in 0..W {
                    if d.is(x, w, Mt::Belt) {
                        d.set(x, w + 1, top, 2);
                    }
                }
            }
            if c.dir == 0 {
                d.set(11, by, Mt::Metal, 1);
            }
        }
        Outfit::Striped => {
            for y in (sh + 1..=w).step_by(2) {
                for x in 0..W {
                    if let Some(p) = d.get(x, y) {
                        if p.m == top {
                            d.set(x, y, Mt::Top2, p.t);
                        }
                    }
                }
            }
            if c.dir == 0 {
                // sailor collar
                d.set(10, sh, Mt::Top2, 1);
                d.set(13, sh, Mt::Top2, 1);
                d.set(11, sh + 1, Mt::Top2, 1);
                d.set(12, sh + 1, Mt::Top2, 2);
            }
        }
        Outfit::Vest => {
            // shirt base then vest panels
            for y in sh..=w {
                for x in 0..W {
                    if let Some(p) = d.get(x, y) {
                        if p.m == top {
                            d.set(x, y, Mt::Top2, p.t);
                        }
                    }
                }
            }
            if c.dir == 0 {
                for y in sh + 1..=w {
                    for x in 12 - half..=10 {
                        let t = if x == 12 - half { 0 } else { 1 };
                        d.set(x, y, top, t);
                    }
                    for x in 13..12 + half {
                        let t = if x >= 12 + half - 2 { 2 } else { 1 };
                        d.set(x, y, top, t);
                    }
                }
                d.set(10, w - 2, Mt::Metal, 1);
                d.set(10, w - 4, Mt::Metal, 1);
            } else if back {
                for y in sh + 1..=w {
                    for x in 12 - half..12 + half {
                        if d.has(x, y) {
                            d.set(x, y, top, if x >= 12 + half - 2 { 2 } else { 1 });
                        }
                    }
                }
            } else {
                for y in sh + 1..=w {
                    for x in 10 + lean..=14 + lean {
                        if d.has(x, y) {
                            d.set(x, y, top, if x >= 13 + lean { 2 } else { 1 });
                        }
                    }
                }
            }
            for x in 0..W {
                if d.is(x, w, top) || d.is(x, w, Mt::Top2) {
                    d.set(x, w, Mt::Belt, 1);
                }
            }
        }
        Outfit::Armor => {
            // mail shirt in metal, tabard in top colour
            for y in sh..=w + 1 {
                for x in 0..W {
                    if let Some(p) = d.get(x, y) {
                        if p.m == top {
                            let t = if (x + y) % 2 == 0 { p.t } else { (p.t + 1).min(3) };
                            d.set(x, y, Mt::Metal, t.max(1));
                        }
                    }
                }
            }
            if c.dir != 2 {
                for y in sh + 1..=w + 1 {
                    for x in 10..=13 {
                        d.set(x, y, top, if x == 13 { 2 } else if x == 10 { 0 } else { 1 });
                    }
                }
                if c.dir == 0 {
                    d.set(11, sh + 3, Mt::Acc, 0);
                    d.set(12, sh + 3, Mt::Acc, 1);
                    d.set(11, sh + 4, Mt::Acc, 1);
                    d.set(12, sh + 4, Mt::Acc, 2);
                }
            } else {
                for y in sh + 1..=w + 1 {
                    d.set(9 + lean, y, top, 1);
                    d.set(10 + lean, y, top, 1);
                }
            }
            for x in 0..W {
                if d.has(x, w) && !d.is(x, w, Mt::Skin) {
                    d.set(x, w, Mt::Belt, 1);
                }
            }
            // pauldrons
            let s = sh;
            if c.dir != 2 {
                for (x0, flip) in [(12 - half - 2, false), (12 + half - 1, true)] {
                    d.set(x0, s, Mt::Metal, if flip { 2 } else { 0 });
                    d.set(x0 + 1, s, Mt::Metal, 1);
                    d.set(x0 + 2, s, Mt::Metal, if flip { 2 } else { 1 });
                    d.set(x0, s + 1, Mt::Metal, 2);
                    d.set(x0 + 1, s + 1, Mt::Metal, 2);
                    d.set(x0 + 2, s + 1, Mt::Metal, 3);
                }
            } else {
                d.rect(10 + lean, s, 4, 1, Mt::Metal, 0);
                d.rect(10 + lean, s + 1, 4, 1, Mt::Metal, 2);
                d.set(13 + lean, s + 1, Mt::Metal, 3);
            }
        }
        Outfit::Robe | Outfit::Dress => {
            draw_skirt(d, c);
            if l.outfit == Outfit::Robe {
                // white inner collar / front panel
                if c.dir == 0 {
                    d.set(11, sh, Mt::Top2, 0);
                    d.set(12, sh, Mt::Top2, 1);
                    d.set(10, sh, top, 0);
                    d.set(13, sh, top, 2);
                    for y in sh + 1..sh + 3 {
                        d.set(11, y, Mt::Top2, 1);
                        d.set(12, y, Mt::Top2, 2);
                    }
                }
            } else {
                // bodice laces
                if c.dir == 0 {
                    d.set(11, sh, Mt::Skin, 1);
                    d.set(12, sh, Mt::Skin, 2);
                    for y in sh + 2..w {
                        if (y - sh) % 2 == 0 {
                            d.set(11, y, Mt::Top2, 1);
                            d.set(12, y, Mt::Top2, 2);
                        }
                    }
                }
                // waistband
                for x in 0..W {
                    if d.is(x, w - 1, top) {
                        d.set(x, w - 1, Mt::Top, 3);
                    }
                }
            }
        }
    }
}

/// Knee-length coat tails (coat, frock, woven tunic). Sways with the walk.
fn draw_coat_tail(d: &mut Doll, c: &Ctx) {
    if c.dir == 2 {
        return;
    }
    coat_tail(d, c);
}

fn has_tail(l: &Look) -> bool {
    matches!(l.outfit, Outfit::Coat | Outfit::Frock | Outfit::Woven | Outfit::Greatcoat)
}

/// Material for hand `i` (1 = near/left hand): skin, glove or brass.
fn hand_mt(l: &Look, i: usize) -> Mt {
    if i == 1 && l.has(Extra::BrassHand) {
        Mt::Metal
    } else if l.has(Extra::Gloves) {
        Mt::Boots
    } else {
        Mt::Skin
    }
}

fn hides_hair(h: Hat) -> bool {
    matches!(h, Hat::Hood | Hat::FurHood)
}

/// Ragged hem: which coat-tail pixels are torn away.
fn torn(x: i32, r: i32, rows: i32) -> bool {
    (r == rows && (x * 3 + 1) % 4 < 2) || (r == rows - 1 && x % 5 == 0) || (r == rows - 2 && x % 7 == 3)
}

fn coat_tail(d: &mut Doll, c: &Ctx) {
    let w = c.waist();
    let half = c.bm.half;
    let rows = c.hem();
    let sway = c.p.sway;
    let open = c.l.outfit == Outfit::Coat;
    let great = c.l.outfit == Outfit::Greatcoat;
    let tatters = c.l.has(Extra::Tatters);
    let fur = c.l.has(Extra::FurTrim);
    let top = Mt::Top;
    match c.dir {
        0 | 1 => {
            for r in 1..=rows {
                let y = w + r;
                let flare = (r + 1) / 3;
                let x0 = 12 - half - flare;
                let x1 = 12 + half - 1 + flare;
                for x in x0..=x1 {
                    if open && c.dir == 0 && (x == 11 || x == 12) {
                        continue;
                    }
                    if open && c.dir == 0 && r > 2 && (x == 10 || x == 13) {
                        continue;
                    }
                    if tatters && torn(x, r, rows) {
                        continue;
                    }
                    let t = if x >= x1 - 1 { 2 } else if x == x0 { 0 } else { 1 };
                    let t = if r == rows { (t + 1).min(3) } else { t };
                    let t = if great && c.dir == 0 && x == 13 { 3 } else { t };
                    let xx = x + if r > 2 { sway.signum() * (r - 2).min(1) } else { 0 };
                    if fur && r == rows {
                        d.set(xx, y, Mt::Cloth, if x >= x1 - 1 { 2 } else if (x + y) % 3 == 0 { 0 } else { 1 });
                    } else {
                        d.set(xx, y, top, t);
                    }
                }
            }
            if c.dir == 1 {
                // vent
                for r in 2..=rows {
                    d.tone(12, w + r, 3);
                }
            }
        }
        _ => {
            let lean = c.p.lean;
            for r in 1..=rows {
                let y = w + r;
                let back_flare = (r + 1) / 2 + if r > 2 { sway.max(0) } else { 0 };
                let x0 = 9 + lean - if r > 3 { sway.min(0).abs() } else { 0 };
                let x1 = 14 + lean + back_flare;
                for x in x0..=x1 {
                    if tatters && torn(x, r, rows) {
                        continue;
                    }
                    let t = if x >= x1 - 1 { 2 } else if x == x0 { 0 } else { 1 };
                    let t = if r == rows { (t + 1).min(3) } else { t };
                    if fur && r == rows {
                        d.set(x, y, Mt::Cloth, if x >= x1 - 1 { 2 } else if (x + y) % 3 == 0 { 0 } else { 1 });
                    } else {
                        d.set(x, y, top, t);
                    }
                }
                let _ = open;
            }
        }
    }
}

/// Long skirt / robe from waist to ankle.
fn draw_skirt(d: &mut Doll, c: &Ctx) {
    let w = c.waist();
    let half = c.bm.half;
    let hem_y = H - 2;
    let sway = c.p.sway;
    let robe = c.l.outfit == Outfit::Robe;
    let top = Mt::Top;
    let n = hem_y - w;
    for y in w + 1..=hem_y {
        let r = y - w;
        let flare = (r * 3) / n.max(1);
        let sw = if r > n / 2 { sway } else { 0 };
        let (x0, x1) = match c.dir {
            0 | 1 => (12 - half - flare + sw.min(0), 12 + half - 1 + flare + sw.max(0)),
            _ => (9 + c.p.lean - flare / 2 - if r > n / 2 { (c.p.feet[1].0.min(0)).abs().min(2) } else { 0 }, 14 + c.p.lean + flare + sw.max(0)),
        };
        for x in x0..=x1 {
            let rel = x - x0;
            let span = x1 - x0;
            let mut t = if rel >= span - 1 { 2 } else if rel == 0 { 0 } else { 1 };
            // vertical folds
            if c.dir != 2 && r > 2 && (x == 10 || x == 14) && rel != 0 {
                t = 2;
            }
            if c.dir == 2 && r > 2 && x == x0 + 2 + (r > n / 2) as i32 {
                t = 2;
            }
            d.set(x, y, top, t);
        }
        // hem trim
        if y >= hem_y - if robe { 1 } else { 0 } {
            for x in x0..=x1 {
                let wave = (x + y) % 3 == 0;
                let m = if robe { Mt::Acc } else { Mt::Top };
                let t = if robe { if wave { 0 } else { 1 } } else { 3 };
                d.set(x, y, m, if x == x1 { 2 } else { t });
            }
        }
    }
    if robe && c.dir == 0 {
        // white underpanel at the front split
        for y in w + 1..=hem_y - 2 {
            d.set(11, y, Mt::Top2, if y < w + 3 { 1 } else { 1 });
            d.set(12, y, Mt::Top2, 2);
        }
    }
}

// ------------------------------------------------------------------ arms

fn draw_arm(d: &mut Doll, c: &Ctx, i: usize) {
    let (sx, sy) = c.shoulder(i);
    let (hx, hy) = c.hand(i);
    let far = c.dir == 2 && i == 0;
    let sleeve = c.sleeve_mat();
    let robe_sleeve = c.l.outfit == Outfit::Robe;
    let rolled = c.l.rolled;
    // sleeve: 2 px brush from shoulder towards the hand
    let pts = Doll::line_pts(sx, sy, hx, hy);
    let n = pts.len();
    let vertical = (hy - sy).abs() >= (hx - sx).abs();
    for (k, &(x, y)) in pts.iter().enumerate() {
        if k + 1 >= n {
            break;
        }
        let frac = k as f32 / n.max(1) as f32;
        let (m, base) = if rolled && frac > 0.5 {
            (Mt::Skin, 1)
        } else if rolled && frac > 0.38 {
            (sleeve, 0)
        } else {
            (sleeve, 1)
        };
        let t0 = if far { 2 } else { base };
        let t1 = if far { 3 } else { 2 };
        if vertical {
            d.set(x, y, m, t0);
            d.set(x + 1, y, m, t1);
        } else {
            d.set(x, y, m, t0);
            d.set(x, y + 1, m, t1);
        }
    }
    // bell sleeve cuff
    if robe_sleeve && n > 2 {
        let (x, y) = pts[n - 2];
        if vertical {
            d.set(x - 1, y, sleeve, if far { 2 } else { 1 });
            d.set(x + 2, y, sleeve, 2);
            d.set(x - 1, y - 1, sleeve, 1);
            d.set(x + 2, y - 1, sleeve, 2);
            d.set(x, y, Mt::Acc, 1);
            d.set(x + 1, y, Mt::Acc, 2);
            d.set(x - 1, y, Mt::Acc, 1);
            d.set(x + 2, y, Mt::Acc, 2);
        } else {
            d.set(x, y - 1, sleeve, 1);
            d.set(x, y + 2, sleeve, 2);
            d.set(x, y, Mt::Acc, 1);
            d.set(x, y + 1, Mt::Acc, 2);
        }
    }
    // fur cuff
    if c.l.has(Extra::FurTrim) && !rolled && !robe_sleeve && n > 2 {
        let (x, y) = pts[n - 2];
        let t = if far { 2 } else { 1 };
        d.set(x, y, Mt::Cloth, t);
        if vertical {
            d.set(x + 1, y, Mt::Cloth, t + 1);
            d.set(x - 1, y, Mt::Cloth, t);
        } else {
            d.set(x, y + 1, Mt::Cloth, t + 1);
        }
    }
    // hand
    let hm = hand_mt(c.l, i);
    let ts = if far { [2, 3] } else { [1, 2] };
    d.set(hx, hy, hm, ts[0]);
    d.set(hx + 1, hy, hm, ts[1]);
    d.set(hx, hy + 1, hm, ts[1]);
    d.set(hx + 1, hy + 1, hm, ts[1]);
    if !far {
        d.tone(hx, hy, 0);
    }
}

// ------------------------------------------------------------------ head & hair

fn draw_head(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let fy = c.face_y();
    let hx = c.head_x();
    let masked = l.has(Extra::Mask);
    // face
    match c.dir {
        0 => d.paint(7 + hx, fy, &FACE_D, false),
        1 => d.paint(7 + hx, fy, &FACE_U, false),
        _ => d.paint(6 + hx, fy, &FACE_S, false),
    }
    if c.dir != 1 && !masked {
        draw_expr(d, c, fy, hx);
    }
    if c.dir == 0 && l.female {
        // lashes flick + softer mouth
        d.set(7 + hx, fy + 4, Mt::Ink, 1);
        d.set(16 + hx, fy + 4, Mt::Ink, 1);
    }
    if c.dir == 0 && l.body == Body::Old {
        // wrinkles / crow's feet
        d.set(7 + hx, fy + 6, Mt::Skin, 2);
        d.set(16 + hx, fy + 6, Mt::Skin, 3);
    }
    // cheek blush for women & kids
    if c.dir == 0 && (l.female || l.body == Body::Child) && !masked && !l.has(Extra::Sorrow) {
        d.set(8 + hx, fy + 7, Mt::Mouth, 0);
        d.set(15 + hx, fy + 7, Mt::Mouth, 0);
    }
    if masked {
        draw_mask(d, c, fy, hx);
    }
    // facial hair under the hair layer
    if l.has(Extra::Beard) {
        draw_beard(d, c, fy, hx);
    }
    if l.has(Extra::Moustache) && c.dir != 1 {
        if c.dir == 0 {
            d.paint(9 + hx, fy + 7, &["hhHhhH"], false);
        } else {
            d.paint(6 + hx, fy + 7, &["hhH"], false);
        }
    }
    // hair
    let hs = hair_set(l.style);
    let ox = 5 + hx;
    let oy = fy - 3;
    if !hides_hair(l.hat) {
        match c.dir {
            0 => d.paint(ox, oy, hs.down, false),
            1 => d.paint(ox, oy, hs.up, false),
            _ => d.paint(ox, oy, hs.side, false),
        }
        if c.dir == 2 && !hs.back_side.is_empty() {
            d.paint(ox, oy, hs.back_side, false);
        }
    }
    // hero specific hair pieces
    draw_hair_extras(d, c, ox, oy);
    // hat
    if l.hat != Hat::None {
        d.paint(ox, oy, hat_maps(l.hat, c.dir), false);
        if l.hat == Hat::Hood && c.dir == 1 && l.has(Extra::Sash) {
            // gold hem along the hood's lower edge and a tide-sigil between the shoulders
            let mut hem = vec![];
            for x in ox - 1..ox + 15 {
                let mut last = None;
                for y in oy..oy + 18 {
                    if d.is(x, y, Mt::Hat) {
                        last = Some(y);
                    }
                }
                if let Some(y) = last {
                    hem.push((x, y));
                }
            }
            for (x, y) in hem {
                d.set(x, y, Mt::Metal, if x < ox + 7 { 0 } else { 1 });
            }
            d.paint(ox + 5, oy + 7, &[".m.", "mMm", ".m."], false);
        }
        if l.hat == Hat::Hood && c.dir != 1 {
            // shadowed face inside the hood
            for y in fy..fy + 12 {
                for x in 5 + hx..19 + hx {
                    if d.is(x, y, Mt::Skin) {
                        d.darken(x, y, 3);
                    }
                }
            }
            if l.has(Extra::Sash) {
                // gold trim round the hood opening
                let mut marks = vec![];
                for y in oy..oy + 16 {
                    for x in ox - 1..ox + 15 {
                        if d.is(x, y, Mt::Hat) {
                            let touch = [(1, 0), (-1, 0), (0, 1)].iter().any(|&(dx, dy)| {
                                d.get(x + dx, y + dy).map(|p| matches!(p.m, Mt::Skin | Mt::Bone | Mt::Ink | Mt::Glow)).unwrap_or(false)
                            });
                            if touch {
                                marks.push((x, y));
                            }
                        }
                    }
                }
                for (x, y) in marks {
                    d.set(x, y, Mt::Metal, if x < 12 { 0 } else { 1 });
                }
            }
        }
    }
    if l.hat == Hat::FurHood {
        // thick fur ruff round the face opening (two pixels, bumpy outer edge)
        let skin_touch = |d: &Doll, x: i32, y: i32| [(1, 0), (-1, 0), (0, 1), (1, 1), (-1, 1)].iter().any(|&(dx, dy)| d.is(x + dx, y + dy, Mt::Skin));
        let mut inner = vec![];
        for y in oy..oy + 16 {
            for x in ox - 1..ox + 15 {
                if d.is(x, y, Mt::Hat) && skin_touch(d, x, y) {
                    inner.push((x, y));
                }
            }
        }
        let mut outer = vec![];
        for &(x, y) in &inner {
            for (dx, dy) in [(1, 0), (-1, 0), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if d.is(nx, ny, Mt::Hat) && !inner.contains(&(nx, ny)) && (nx + ny) % 3 != 0 {
                    outer.push((nx, ny));
                }
            }
        }
        for (x, y) in outer {
            d.set(x, y, Mt::Cloth, if x > 14 + hx { 2 } else { 1 });
        }
        for (x, y) in inner {
            d.set(x, y, Mt::Cloth, if x > 14 + hx { 1 } else if (x + y) % 2 == 0 { 0 } else { 1 });
        }
    }
    if l.has(Extra::Soot) && c.dir != 1 {
        if c.dir == 0 {
            d.set(14 + hx, fy + 8, Mt::Skin, 3);
            d.set(15 + hx, fy + 8, Mt::Skin, 2);
        } else {
            d.set(9 + hx, fy + 8, Mt::Skin, 3);
        }
    }
    if l.has(Extra::Sorrow) && c.dir == 0 && c.p.expr == Expr::Normal {
        // brows lifted at the inner ends, heavy lids
        d.set(10 + hx, fy + 3, Mt::Hair, 3);
        d.set(13 + hx, fy + 3, Mt::Hair, 3);
        d.set(8 + hx, fy + 4, Mt::Skin, 2);
        d.set(15 + hx, fy + 4, Mt::Skin, 2);
        d.set(11 + hx, fy + 9, Mt::Mouth, 2);
        d.set(12 + hx, fy + 9, Mt::Skin, 2);
    }
    // accessories on the head
    if l.has(Extra::Goggles) {
        match c.dir {
            0 => d.paint(ox, oy + 3, &[".LL!mmLL!mmL..", ".LlqgGllqgGLL.", "..LMMM.LMMML.."], false),
            1 => d.paint(ox, oy + 4, &[".llllllllllll.", "..LLLLLLLLLL.."], false),
            _ => d.paint(ox, oy + 3, &["..!mmLLLLLLLl.", ".lqgGLL.......", "..MMM........."], false),
        }
    }
    if l.has(Extra::Circlet) {
        match c.dir {
            0 => d.paint(ox, oy + 4, &["..mmm!!!mmMM..", "......qg......", "......GG......"], false),
            1 => d.paint(ox, oy + 4, &["..mmmmmmmmMM.."], false),
            _ => d.paint(ox, oy + 4, &["..qmm!!mmmmMM.", "..G..........."], false),
        }
    }
    if l.has(Extra::Beads) {
        match c.dir {
            0 => {
                d.set(ox + 1, oy + 11, Mt::Gem, 1);
                d.set(ox + 1, oy + 13, Mt::Metal, 1);
                d.set(ox + 12, oy + 11, Mt::Gem, 2);
                d.set(ox + 12, oy + 13, Mt::Metal, 2);
            }
            1 => {
                for k in 0..4 {
                    d.set(ox + 3 + k * 2, oy + 12, if k % 2 == 0 { Mt::Gem } else { Mt::Metal }, 1);
                }
            }
            _ => {
                d.set(ox + 9, oy + 12, Mt::Gem, 1);
                d.set(ox + 9, oy + 14, Mt::Metal, 1);
                d.set(ox + 11, oy + 15, Mt::Gem, 2);
            }
        }
    }
}

fn draw_expr(d: &mut Doll, c: &Ctx, fy: i32, hx: i32) {
    let (lx, rx) = if c.dir == 0 { (8 + hx, Some(14 + hx)) } else { (8 + hx, None) };
    let eyes: Vec<i32> = std::iter::once(lx).chain(rx).collect();
    match c.p.expr {
        Expr::Normal => {}
        Expr::Focus => {
            // brows down
            for &x in &eyes {
                d.set(x, fy + 3, Mt::Hair, 3);
                d.set(x + 1, fy + 3, Mt::Hair, 3);
            }
            if c.dir == 0 {
                d.set(11 + hx, fy + 8, Mt::Mouth, 2);
                d.set(12 + hx, fy + 8, Mt::Mouth, 2);
            }
        }
        Expr::Shut => {
            for &x in &eyes {
                for y in fy + 4..fy + 7 {
                    d.set(x, y, Mt::Skin, 1);
                    d.set(x + 1, y, Mt::Skin, 1);
                }
            }
            if c.dir == 0 {
                d.set(8 + hx, fy + 5, Mt::Ink, 0);
                d.set(9 + hx, fy + 6, Mt::Ink, 0);
                d.set(8 + hx, fy + 6, Mt::Ink, 1);
                d.set(15 + hx, fy + 5, Mt::Ink, 0);
                d.set(14 + hx, fy + 6, Mt::Ink, 0);
                d.set(15 + hx, fy + 6, Mt::Ink, 1);
                d.set(11 + hx, fy + 8, Mt::Mouth, 3);
                d.set(12 + hx, fy + 8, Mt::Mouth, 3);
                d.set(11 + hx, fy + 9, Mt::Mouth, 2);
            } else {
                d.set(9 + hx, fy + 5, Mt::Ink, 0);
                d.set(8 + hx, fy + 6, Mt::Ink, 0);
                d.set(9 + hx, fy + 6, Mt::Ink, 1);
                d.set(7 + hx, fy + 8, Mt::Mouth, 3);
            }
        }
        Expr::Happy => {
            for &x in &eyes {
                for y in fy + 4..fy + 7 {
                    d.set(x, y, Mt::Skin, 1);
                    d.set(x + 1, y, Mt::Skin, 1);
                }
                d.set(x, fy + 6, Mt::Ink, 0);
                d.set(x + 1, fy + 5, Mt::Ink, 0);
                if c.dir == 0 {
                    d.set(x + 1, fy + 5, Mt::Ink, 0);
                    d.set(x, fy + 5, Mt::Ink, 0);
                    d.set(x, fy + 6, Mt::Skin, 1);
                    d.set(x - 1, fy + 6, Mt::Ink, 1);
                    d.set(x + 2, fy + 6, Mt::Ink, 1);
                }
            }
            if c.dir == 0 {
                d.paint(10 + hx, fy + 8, &["$RR$", ".rr."], false);
            } else {
                d.paint(7 + hx, fy + 8, &["RR", "r."], false);
            }
        }
    }
}

fn draw_mask(d: &mut Doll, c: &Ctx, fy: i32, hx: i32) {
    let glow = c.l.hat == Hat::Hood && c.l.metal.r > 0.7; // hask: gold trim → glowing teal eyes
    let _ = glow;
    match c.dir {
        0 => d.paint(
            7 + hx,
            fy + 2,
            &[
                ".jnnnnnnN.",
                "jnnnjnnnnN",
                "nkTknnkTkN",
                "nktknjktkN",
                "nnnnNNnnnN",
                ".nNnnnnNN.",
                ".NnNnNnNN.",
                "..NkNkNN..",
            ],
            false,
        ),
        2 => d.paint(
            6 + hx,
            fy + 2,
            &[".jnnnnn...", "jnnnnnN...", "nkTknNN...", "nktknNN...", "nnnnnNN...", ".nNnNN....", ".NnNnN....", "..NkN....."],
            false,
        ),
        _ => {}
    }
}

fn draw_beard(d: &mut Doll, c: &Ctx, fy: i32, hx: i32) {
    match c.dir {
        0 => d.paint(
            6 + hx,
            fy + 6,
            &["^h........hH", "^hh^hhhhhhHH", ".hh^hRRhhHH.", ".hhhhhhhhHH.", "..hhhhhhHH..", "...hHhhHH...", "....hhH#...."],
            false,
        ),
        1 => d.paint(6 + hx, fy + 7, &["h..........H", "h..........H"], false),
        _ => d.paint(5 + hx, fy + 6, &["..^h.hHh....", ".hhhhhHH....", ".hRhhhHH....", ".hhhhHH.....", "..hhHH#.....", "...hH#......"], false),
    }
}

fn draw_hair_back(d: &mut Doll, c: &Ctx) {
    if hides_hair(c.l.hat) {
        return;
    }
    let hs = hair_set(c.l.style);
    let ox = 5 + c.head_x();
    let oy = c.face_y() - 3;
    if c.dir == 0 && !hs.back_down.is_empty() {
        d.paint(ox, oy, hs.back_down, false);
    }
}

fn draw_hair_extras(d: &mut Doll, c: &Ctx, ox: i32, oy: i32) {
    let l = c.l;
    match l.style {
        Hair::Braid => match c.dir {
            0 => {
                // braid over the right shoulder
                d.paint(ox + 9, oy + 12, &["hH", "^H", "hH", "^#", "hH", "^H", "aA", ".h"], false);
            }
            1 => {
                d.paint(ox + 5, oy + 11, &[".hH.", ".^H.", ".hH.", ".^H.", ".hH.", ".^H.", "..aA", "..hH"], false);
            }
            _ => {
                d.paint(ox + 10, oy + 10, &["hhH.", ".^hH", ".hhH", "..^H", "..hH", "..^H", "..aA", "..hH"], false);
            }
        },
        Hair::Ponytail => match c.dir {
            1 => d.paint(ox + 5, oy + 7, &["aAa.", ".hhH", ".^hH", ".hhH", ".hH.", "..H."], false),
            2 => d.paint(ox + 11, oy + 7, &["aA..", "hhH.", "^hhH", ".hhH", ".hhH", "..hH", "..H."], false),
            _ => d.paint(ox + 12, oy + 8, &["hH", "hH", ".H"], false),
        },
        _ => {}
    }
}

// ------------------------------------------------------------------ accessories on body

fn draw_neck_extras(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let sh = c.sh_y();
    let lean = c.p.lean;
    if l.has(Extra::FurTrim) {
        let x0 = 12 - c.bm.half - 1;
        match c.dir {
            0 => d.paint(x0, sh - 1, &[".uvvuvvvV.", "uvuvvvvVVV", ".vV....V@."], false),
            1 => d.paint(x0, sh - 1, &[".uvvvvvvV.", "uvvuvvvVVV", ".vVvVvVV@."], false),
            _ => d.paint(8 + lean, sh - 1, &[".uvvvV", "uvuvVV@", ".v..V@."], false),
        }
    }
    if l.has(Extra::Scarf) {
        let flutter = c.p.sway;
        match c.dir {
            0 => {
                d.paint(8, sh - 1, &["..a'''aaAA..", ".a''aaaaAAA.", "..AaaaaAA&.."], false);
                if l.hero == Hero::Wren {
                    // trailing end down the chest
                    d.paint(13, sh + 2, &["aA", "'A", "aA", "a&", ".A"], false);
                }
            }
            1 => {
                d.paint(8, sh - 1, &["..aaaaaaAA..", ".aaaaaaaAAA.", "..AAAAAA&&.."], false);
                if l.hero == Hero::Wren {
                    let f = if flutter > 0 { 1 } else { 0 };
                    d.paint(9 + f, sh + 2, &["aaA", ".aA", ".'A", "..A&"], false);
                }
            }
            _ => {
                d.paint(8 + lean, sh - 1, &["'aaaaAA", "aaaaaAA", ".AaaA&."], false);
                if l.hero == Hero::Wren {
                    // tail streams behind
                    let rows: &[&str] = match flutter {
                        1 => &["aaA...", ".aaAA.", "...aA&", "....&."],
                        -1 => &["aaAA..", "..aaA.", "..aA&.", "...A&."],
                        _ => &["aaA...", ".aaA..", "..aA..", "..A&..."],
                    };
                    d.paint(14 + lean, sh, rows, false);
                }
            }
        }
    }
    if l.has(Extra::Shawl) {
        match c.dir {
            0 => d.paint(12 - c.bm.half - 2, sh, &["..aaaaaaaa..", "'a'aaaaaaaAA", "'aaAaaaaAaAA", ".aaaAaaAaAA.", "...aaAAaA...", ".....aA....."], false),
            1 => d.paint(12 - c.bm.half - 2, sh, &["..aaaaaaaa..", "'aaaaaaaaaAA", "'aaaaaaaaaAA", ".aaaaaaaaAA.", "..aaaaaaAA..", "....aaAA....", ".....aA....."], false),
            _ => d.paint(8 + lean, sh, &[".aaaaaA", "'aaaaaAA", "'aaaaaAA", ".aaaaAA.", "..aaAA..", "...aA..."], false),
        }
    }
    if l.has(Extra::Shard) {
        match c.dir {
            0 => d.paint(10, sh, &["o..o", ".oo.", ".qg.", ".gG."], false),
            2 => d.paint(8 + lean, sh + 1, &["o.", "q.", "G."], false),
            _ => {}
        }
    }
    if l.has(Extra::Chain) && c.dir == 0 {
        d.paint(9, sh + 1, &["m......m", ".m....M.", "..!mmM..", "....q..."], false);
    }
    if l.has(Extra::Beads) && c.dir == 0 {
        d.paint(10, sh + 1, &["g.m.g", ".m.g."], false);
    }
}

fn draw_extras_body(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let sh = c.sh_y();
    let w = c.waist();
    let lean = c.p.lean;
    if l.has(Extra::Apron) {
        let len = if c.long_skirt() { 6 } else { 5 };
        match c.dir {
            0 => {
                let mut y0 = sh + 3;
                if !l.female {
                    y0 = sh + 2;
                }
                for y in y0..=w + len {
                    let (x0, x1) = if y < w { (10, 13) } else { (9, 14) };
                    for x in x0..=x1 {
                        let t = if x == x1 { 2 } else if x == x0 { 0 } else { 1 };
                        d.set(x, y, Mt::Cloth, t);
                    }
                }
                d.set(11, w + 2, Mt::Cloth, 2);
                d.set(12, w + 2, Mt::Cloth, 2);
                for x in 0..W {
                    if d.has(x, w - 1) && !d.is(x, w - 1, Mt::Cloth) && !d.is(x, w - 1, Mt::Skin) {
                        d.set(x, w - 1, Mt::Cloth, 2);
                    }
                }
            }
            1 => {
                // apron strings bow
                d.paint(10, w - 2, &["vVVv", ".vV.", "v..V"], false);
            }
            _ => {
                for y in sh + 3..=w + len {
                    d.set(9 + lean, y, Mt::Cloth, 1);
                    if y >= w {
                        d.set(8 + lean, y, Mt::Cloth, 0);
                    }
                }
            }
        }
    }
    if l.has(Extra::LeatherApron) {
        let bottom = (w + if l.has(Extra::Shard) { 6 } else { 5 }).min(H - 3);
        match c.dir {
            0 => {
                // neck strap
                d.set(9, sh, Mt::Cloth, 2);
                d.set(14, sh, Mt::Cloth, 2);
                for y in sh + 1..=bottom {
                    let (x0, x1) = if y < w { (9, 14) } else { (12 - c.bm.half, 11 + c.bm.half) };
                    for x in x0..=x1 {
                        let t = if x == x1 || y == bottom { 2 } else if x == x0 { 0 } else { 1 };
                        d.set(x, y, Mt::Cloth, t);
                    }
                }
                // rivets, pocket, scorch
                d.set(9, sh + 1, Mt::Metal, 0);
                d.set(14, sh + 1, Mt::Metal, 1);
                d.paint(10, w + 1, &["VVVV", "v..V"], false);
                d.set(13, sh + 4, Mt::Cloth, 3);
                // waist tie
                for x in 0..W {
                    if d.is(x, w - 1, Mt::Cloth) || d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Belt, if x % 3 == 0 { 2 } else { 1 });
                    }
                }
            }
            1 => {
                d.line(9, sh, 14, w - 2, Mt::Cloth, 2);
                d.line(14, sh, 9, w - 2, Mt::Cloth, 2);
                for x in 0..W {
                    if d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Belt, 1);
                    }
                }
                d.paint(11, w - 1, &["ll", "lL", "l.L"], false);
            }
            _ => {
                d.set(11 + lean, sh, Mt::Cloth, 2);
                d.set(10 + lean, sh, Mt::Cloth, 2);
                for y in sh + 1..=bottom {
                    if y >= w {
                        d.set(8 + lean, y, Mt::Cloth, if y == bottom { 2 } else { 0 });
                    }
                    d.set(9 + lean, y, Mt::Cloth, if y == bottom { 2 } else { 1 });
                    d.set(10 + lean, y, Mt::Cloth, 2);
                }
                for x in 11 + lean..15 + lean {
                    if d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Belt, 1);
                    }
                }
            }
        }
    }
    if l.has(Extra::Soot) {
        for (x, y) in [(10, sh + 3), (14, w + 2), (9, w + 4), (13, sh + 1)] {
            if c.dir != 2 || x < 13 {
                d.darken(x + if c.dir == 2 { lean } else { 0 }, y, 3);
            }
        }
    }
    if l.has(Extra::Satchel) {
        match c.dir {
            0 => {
                // strap from right shoulder to left hip
                for k in 0..=(w - sh - 2) {
                    let x = 14 - (k * 6) / (w - sh - 2).max(1);
                    let y = sh + k;
                    if d.has(x, y) {
                        d.set(x, y, Mt::Belt, if k < 2 { 0 } else { 1 });
                    }
                }
                d.paint(7, w - 1, &["lll", "LlL", "_L_"], false);
            }
            1 => {
                for k in 0..=(w - sh - 1) {
                    let x = 9 + (k * 5) / (w - sh).max(1);
                    let y = sh + k;
                    if d.has(x, y) {
                        d.set(x, y, Mt::Belt, 1);
                    }
                }
                d.paint(14, w - 1, &["lll", "lLL", "L__"], false);
            }
            _ => {
                d.paint(13 + lean, w - 2, &["\"ll", "llL", "lLL", "L__"], false);
            }
        }
    }
    if l.has(Extra::ToolBelt) {
        for x in 0..W {
            if d.has(x, w) && !d.is(x, w, Mt::Skin) {
                d.set(x, w, Mt::Belt, if x % 4 == 0 { 0 } else { 1 });
            }
        }
        match c.dir {
            0 => {
                d.paint(8, w, &["ll", "LL", "L_"], false);
                d.paint(14, w - 1, &[".m", "mM", ".M", ".|"], false);
                d.set(11, w, Mt::Metal, 0);
            }
            1 => {
                d.paint(14, w, &["ll", "LL"], false);
                d.paint(8, w, &["ll", "LL"], false);
            }
            _ => {
                d.paint(11 + lean, w, &["lll", "LLL"], false);
                d.paint(13 + lean, w - 1, &["m.", "mM", ".M"], false);
            }
        }
    }
    if l.has(Extra::Sash) {
        match c.dir {
            0 => {
                for x in 0..W {
                    if d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Metal, if x < 11 { 0 } else { 1 });
                    }
                }
                d.paint(13, w, &["mM", "mM", ".M"], false);
            }
            1 => {
                for x in 0..W {
                    if d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Metal, 1);
                    }
                }
            }
            _ => {
                for x in 0..W {
                    if d.is(x, w - 1, Mt::Top) {
                        d.set(x, w - 1, Mt::Metal, 1);
                    }
                }
                d.paint(14 + lean, w, &["mM", ".M", ".M"], false);
            }
        }
    }
}

// ------------------------------------------------------------------ props & weapons

/// Things worn on the back (slung weapons). For dir 1 they are drawn on top.
fn back_items(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let sh = c.sh_y();
    let w = c.waist();
    if c.p.hold != Hold::Rest && l.prop != Prop::Crossbow {
        // weapon is in hand
    } else {
        match l.prop {
            Prop::Boathook if c.p.hold == Hold::Rest => match c.dir {
                0 => polearm(d, (5, w + 6), (18, sh - 8), Head::Hook(1), false),
                1 => polearm(d, (18, w + 6), (5, sh - 8), Head::Hook(-1), false),
                _ => polearm(d, (9, w + 6), (17, sh - 9), Head::Hook(-1), false),
            },
            Prop::Crossbow if c.p.hold != Hold::Attack => match c.dir {
                // from the front the slung crossbow is hidden behind her body
                1 => {
                    d.paint(6, sh - 1, &["7..........8", "98........89", ".998dddd899.", "...0dDDd0...", ".....dD.....", ".....dD.....", ".....D/.....", "....._/....."], false);
                }
                _ => {}
            },
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
enum Head {
    Hook(i32),
    Spear,
    Lance,
    Staff,
    Cane,
    Plain,
}

/// Shaft from `a` (butt) to `b` (head) with a head ornament at `b`.
fn polearm(d: &mut Doll, a: (i32, i32), b: (i32, i32), head: Head, dark: bool) {
    let pts = Doll::line_pts(a.0, a.1, b.0, b.1);
    let n = pts.len();
    for (k, &(x, y)) in pts.iter().enumerate() {
        let t = if dark { 2 } else if k % 5 == 2 { 0 } else { 1 };
        d.set(x, y, Mt::Wood, t);
    }
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    let at = |s: f32| ((b.0 as f32 + ux * s).round() as i32, (b.1 as f32 + uy * s).round() as i32);
    match head {
        Head::Hook(side) => {
            // iron ferrule, spike and a hook curling back towards the shaft
            let (px, py) = (-uy * side as f32, ux * side as f32);
            let pt = |u: f32, v: f32| ((b.0 as f32 + ux * u + px * v).round() as i32, (b.1 as f32 + uy * u + py * v).round() as i32);
            for u in [-2.0, -1.0, 0.0] {
                let (x, y) = pt(u, 0.0);
                d.set(x, y, Mt::Iron, 2);
            }
            let (x, y) = pt(-1.0, 0.0);
            d.set(x, y, Mt::Iron, 1);
            let spike = [pt(1.0, 0.0), pt(2.0, 0.0), pt(3.0, 0.0)];
            for (k, &(x, y)) in spike.iter().enumerate() {
                d.set(x, y, Mt::Iron, if k == 2 { 0 } else { 1 });
            }
            let hook = [pt(0.6, 1.0), pt(1.0, 2.0), pt(0.4, 3.0), pt(-0.6, 3.0), pt(-1.4, 2.6)];
            for w2 in hook.windows(2) {
                d.line(w2[0].0, w2[0].1, w2[1].0, w2[1].1, Mt::Iron, 1);
            }
            d.set(hook[1].0, hook[1].1, Mt::Iron, 0);
            d.set(hook[4].0, hook[4].1, Mt::Iron, 2);
        }
        Head::Spear => {
            let (tx, ty) = at(3.0);
            d.line(b.0, b.1, tx, ty, Mt::Metal, 1);
            d.set(tx, ty, Mt::Metal, 0);
            let (mx, my) = at(1.0);
            let (px, py) = (-uy, ux);
            d.set((mx as f32 + px).round() as i32, (my as f32 + py).round() as i32, Mt::Metal, 0);
            d.set((mx as f32 - px).round() as i32, (my as f32 - py).round() as i32, Mt::Metal, 2);
            let (cx, cy) = at(-1.0);
            d.set(cx, cy, Mt::Acc, 1);
        }
        Head::Lance => {
            // steel blade over a brass steam canister
            let (tx, ty) = at(4.0);
            d.line(b.0, b.1, tx, ty, Mt::Iron, 1);
            d.set(tx, ty, Mt::Iron, 0);
            let (mx, my) = at(1.0);
            let (px, py) = (-uy, ux);
            d.set((mx as f32 + px).round() as i32, (my as f32 + py).round() as i32, Mt::Iron, 0);
            d.set((mx as f32 - px).round() as i32, (my as f32 - py).round() as i32, Mt::Iron, 2);
            for k in 1..4 {
                let (cx, cy) = at(-(k as f32));
                d.set(cx, cy, Mt::Metal, if k == 1 { 0 } else { 1 });
                d.set((cx as f32 + px.abs()).round() as i32, (cy as f32 + py.abs()).round() as i32, Mt::Metal, 2);
            }
            let (cx, cy) = at(-4.0);
            d.set(cx, cy, Mt::Metal, 3);
        }
        Head::Staff => {
            // curled driftwood crook cradling a sea-glass orb
            let (ox, oy) = at(2.0);
            d.paint(ox - 2, oy - 2, &[".dd\\.", "d.qgd", "D.gGD", ".D.D.", "..D.."], false);
            let _ = n;
        }
        Head::Cane => {
            let (ox, oy) = (b.0, b.1);
            d.paint(ox - 2, oy - 1, &[".dd.", "d..d"], false);
        }
        Head::Plain => {}
    }
}

/// Item held in the near/front hand(s).
fn draw_held(d: &mut Doll, c: &Ctx) {
    let l = c.l;
    let hold = c.p.hold;
    let (hx, hy) = c.hand(1);
    let (gx, gy) = c.hand(0);
    let (hm0, hm1) = (hand_mt(l, 0), hand_mt(l, 1));
    match l.prop {
        Prop::Boathook => match (hold, c.dir) {
            (Hold::Attack, 2) => {
                // sweeping strike: shaft horizontal-ish, hook out in front
                polearm(d, (hx + 8, hy + 3), (hx - 7, hy - 1), Head::Hook(1), false);
                regrip(d, hm1, hx, hy);
                regrip(d, hm0, gx, gy);
            }
            (Hold::Attack, 0) => {
                polearm(d, (hx + 2, hy - 7), (gx - 1, gy + 7), Head::Hook(1), false);
                regrip(d, hm1, hx, hy);
                regrip(d, hm0, gx, gy);
            }
            (Hold::Attack, 1) => {
                polearm(d, (gx - 1, gy + 5), (hx + 3, hy - 9), Head::Hook(1), false);
            }
            (Hold::Cast | Hold::Victory, 2) => {
                polearm(d, (hx + 1, hy + 9), (hx + 1, hy - 7), Head::Hook(1), false);
                regrip(d, hm1, hx, hy);
            }
            (Hold::Cast | Hold::Victory, _) => {
                polearm(d, (hx + 1, hy + 10), (hx + 1, hy - 6), Head::Hook(-1), false);
                regrip(d, hm1, hx, hy);
            }
            _ => {}
        },
        Prop::Crossbow => {
            if hold == Hold::Attack {
                match c.dir {
                    2 => {
                        // aimed forward at shoulder height
                        d.paint(hx - 8, hy - 4, &["7.........", "89........", ".9.o......", ".8ddd\\dddd", ".9DDDDDDD/", ".9.o......", "89........", "9........."], false);
                        regrip(d, hm1, hx, hy);
                    }
                    0 => {
                        d.paint(8, hy - 1, &["7.......7", "89.....98", ".99ddd99.", "...d8d...", "...DDD..."], false);
                        regrip(d, hm0, c.hand(0).0, c.hand(0).1);
                        regrip(d, hm1, hx, hy);
                    }
                    _ => {
                        d.paint(8, hy - 3, &["7.......7", "898ddd898", "...DDD..."], false);
                    }
                }
            }
        }
        Prop::Staff => {
            let raised = matches!(hold, Hold::Cast | Hold::Victory);
            let hurt = c.p.expr == Expr::Shut;
            match c.dir {
                2 => {
                    if raised {
                        polearm(d, (hx, hy + 8), (hx - 1, hy - 8), Head::Staff, false);
                        glow(d, hx - 1, hy - 10);
                    } else if hold == Hold::Attack {
                        polearm(d, (hx + 6, hy + 4), (hx - 6, hy - 3), Head::Staff, false);
                    } else if hurt {
                        polearm(d, (hx + 5, hy + 8), (hx - 4, hy - 8), Head::Staff, false);
                    } else {
                        polearm(d, (hx, 30), (hx, hy - 14), Head::Staff, false);
                    }
                    regrip(d, hm1, hx, hy);
                }
                0 => {
                    let x = hx;
                    if raised {
                        polearm(d, (x + 1, hy + 9), (x + 1, hy - 7), Head::Staff, false);
                        glow(d, x + 1, hy - 9);
                    } else if hurt {
                        polearm(d, (x - 2, hy + 8), (x + 5, hy - 8), Head::Staff, false);
                    } else {
                        polearm(d, (x + 1, 30), (x + 1, hy - 13), Head::Staff, false);
                    }
                    regrip(d, hm1, hx, hy);
                }
                _ => {
                    if raised {
                        polearm(d, (hx + 1, hy + 9), (hx + 1, hy - 7), Head::Staff, false);
                    } else {
                        polearm(d, (hx + 1, 30), (hx + 1, hy - 13), Head::Staff, false);
                    }
                }
            }
        }
        Prop::Spear => match c.dir {
            2 => {
                if hold == Hold::Attack {
                    polearm(d, (hx + 8, hy + 2), (hx - 8, hy - 1), Head::Spear, false);
                } else {
                    polearm(d, (hx, 30), (hx, 1), Head::Spear, false);
                }
                regrip(d, hm1, hx, hy);
            }
            0 => {
                polearm(d, (hx + 1, 30), (hx + 1, 1), Head::Spear, false);
                regrip(d, hm1, hx, hy);
            }
            _ => {}
        },
        Prop::Lantern => {
            if c.dir != 1 {
                let (x, y) = (hx, hy + 2);
                d.paint(x - 1, y, &[".m..", ".M..", "mMMm", "MTtM", "MttM", "mMM|"], false);
                regrip(d, hm1, hx, hy);
            }
        }
        Prop::Cane => {
            if c.dir == 2 {
                polearm(d, (hx - 2, 30), (hx - 1, hy), Head::Cane, false);
                regrip(d, hm1, hx, hy);
            } else if c.dir == 0 {
                polearm(d, (hx + 2, 30), (hx + 1, hy + 1), Head::Plain, false);
                regrip(d, hm1, hx, hy);
            }
        }
        Prop::SteamLance => match c.dir {
            2 => {
                if hold == Hold::Attack {
                    polearm(d, (hx + 8, hy + 2), (hx - 8, hy - 1), Head::Lance, false);
                } else {
                    polearm(d, (hx, 30), (hx, 2), Head::Lance, false);
                }
                regrip(d, hm1, hx, hy);
            }
            0 => {
                polearm(d, (hx + 1, 30), (hx + 1, 2), Head::Lance, false);
                regrip(d, hm1, hx, hy);
            }
            _ => {}
        },
        Prop::Hammer => {
            match (hold, c.dir) {
                (Hold::Attack, 2) => hammer(d, (hx + 3, hy + 2), (hx - 5, hy - 2)),
                (Hold::Attack, _) => hammer(d, (hx, hy + 3), (hx + 3, hy - 5)),
                (Hold::Cast | Hold::Victory, _) => hammer(d, (hx + 1, hy + 3), (hx + 1, hy - 6)),
                // resting on the shoulder
                (_, 2) => {} // slung behind the shoulder, see draw_held_far
                _ => hammer(d, (hx + 1, hy + 3), (hx + 3, hy - 8)),
            }
            if c.dir != 1 {
                regrip(d, hm1, hx, hy);
            }
        }
        Prop::BellLantern => {
            if c.dir != 1 {
                d.paint(hx - 2, hy + 1, &BELL_LANTERN, false);
                regrip(d, hm1, hx, hy);
            }
        }
        Prop::None => {}
    }
}

/// Things held in the far hand in side view (drawn behind the body).
fn draw_held_far(d: &mut Doll, c: &Ctx) {
    if c.l.prop == Prop::Hammer && c.dir == 2 && c.p.hold == Hold::Rest {
        let (hx, hy) = c.hand(1);
        hammer(d, (hx, hy + 3), (hx + 8, hy - 9));
    }
    if c.l.prop == Prop::Staff && c.dir == 1 && c.p.hold == Hold::Rest {
        let (hx, hy) = c.hand(1);
        polearm(d, (hx + 1, 30), (hx + 1, hy - 11), Head::Staff, true);
    }
}

fn regrip(d: &mut Doll, m: Mt, x: i32, y: i32) {
    d.set(x, y, m, 0);
    d.set(x + 1, y, m, 1);
    d.set(x, y + 1, m, 1);
    d.set(x + 1, y + 1, m, 2);
}

/// Forge hammer: wooden haft from `a` (butt) to `b`, iron head across `b`.
fn hammer(d: &mut Doll, a: (i32, i32), b: (i32, i32)) {
    for (k, (x, y)) in Doll::line_pts(a.0, a.1, b.0, b.1).into_iter().enumerate() {
        d.set(x, y, Mt::Wood, if k % 4 == 1 { 0 } else { 1 });
    }
    let vertical = (b.1 - a.1).abs() >= (b.0 - a.0).abs();
    let up = b.1 < a.1;
    if vertical {
        for dy in -1..=1 {
            for dx in -2..=2 {
                let t = if dy == -1 { 1 } else if dx == 2 || dy == 1 { 3 } else { 2 };
                d.set(b.0 + dx, b.1 + dy, Mt::Iron, t);
            }
        }
        // striking face glint + hot-worn band
        d.set(b.0 - 2, b.1 - 1, Mt::Iron, 0);
        d.set(b.0, b.1, Mt::Iron, 1);
        let _ = up;
    } else {
        for dy in -2..=2 {
            for dx in -1..=1 {
                let t = if dy == -2 && dx == -1 { 0 } else if dy == -2 || dx == -1 { 1 } else if dy == 2 || dx == 1 { 3 } else { 2 };
                d.set(b.0 + dx, b.1 + dy, Mt::Iron, t);
            }
        }
        d.set(b.0 + 1, b.1 + 2, Mt::Iron, 3);
    }
}

const BELL_LANTERN: [&str; 8] = ["..m...", "..M...", ".!mmM.", ".mTtM.", "!tTtt|", "MMMMM|", "..t...", "..T..."];

fn glow(d: &mut Doll, x: i32, y: i32) {
    d.set(x, y - 1, Mt::Glow, 1);
    d.set(x - 1, y, Mt::Glow, 1);
    d.set(x, y, Mt::Glow, 0);
    d.set(x + 1, y, Mt::Glow, 1);
    d.set(x, y + 1, Mt::Glow, 1);
}

// ------------------------------------------------------------------ sheet

/// Full sprite sheet as a canvas: 9 columns x 3 direction rows of FWxFH frames,
/// followed by a KO_W x KO_H lying-down cell.
pub fn sheet_canvas(look: &Look) -> Canvas {
    let fw = W as usize;
    let fh = H as usize;
    let mut sheet = Canvas::new(fw * NFRAMES, fh * 3 + KO_H as usize);
    for dir in 0..3 {
        for f in 0..NFRAMES {
            let fr = build_frame(look, dir, f);
            sheet.blit(&fr, (f * fw) as i32, (dir * fh) as i32);
        }
    }
    let ko = build_ko(look);
    sheet.blit(&ko, 0, (fh * 3) as i32);
    sheet
}

/// Lying-down KO pose: the side hurt frame rotated onto its back, head to the left.
fn build_ko(look: &Look) -> Canvas {
    let pal = Pal::new(look);
    let mut p = Pose::base();
    p.expr = Expr::Shut;
    let bm = metrics(look.body);
    let c = Ctx { l: look, bm, p, dir: 2 };
    let mut d = Doll::new();
    if has_tail(look) {
        coat_tail(&mut d, &c);
        d.layer();
    }
    draw_legs(&mut d, &c);
    d.layer();
    draw_torso(&mut d, &c);
    draw_extras_body(&mut d, &c);
    d.layer();
    draw_head(&mut d, &c);
    draw_neck_extras(&mut d, &c);
    d.layer();
    draw_arm(&mut d, &c, 1);
    d.separate(2);
    let up = resolve(&d, &pal);
    // rotate 90° counter-clockwise then mirror: head left, face up.
    let mut out = Canvas::new(KO_W as usize, KO_H as usize);
    // find bbox
    let (mut minx, mut maxx, mut miny, mut maxy) = (W, 0, H, 0);
    for y in 0..H {
        for x in 0..W {
            if up.get(x, y)[3] > 0 {
                minx = minx.min(x);
                maxx = maxx.max(x);
                miny = miny.min(y);
                maxy = maxy.max(y);
            }
        }
    }
    let bw = maxy - miny + 1; // new width
    let bh = maxx - minx + 1; // new height
    let offx = (KO_W - bw) / 2;
    let offy = (KO_H - bh).max(0);
    for y in miny..=maxy {
        for x in minx..=maxx {
            let p = up.get(x, y);
            if p[3] == 0 {
                continue;
            }
            // clockwise rotation: front (small x) goes up, head (small y) goes ... right; mirror to put head left
            let nx = y - miny;
            let ny = x - minx;
            out.set(offx + nx, offy + ny, Color::from_rgba(p[0], p[1], p[2], p[3]));
        }
    }
    out
}

pub struct CharSheet {
    pub tex: Texture2D,
}

impl CharSheet {
    pub fn new(look: &Look) -> Self {
        CharSheet { tex: sheet_canvas(look).to_texture() }
    }

    /// (x, y) = feet position: x = horizontal centre, y = ground line.
    /// facing: 0 down, 1 up, 2 left, 3 right (mirrored left).
    pub fn draw(&self, x: f32, y: f32, facing: usize, frame: usize, tint: Color) {
        let (row, flip) = match facing {
            0 => (0, false),
            1 => (1, false),
            2 => (2, false),
            _ => (2, true),
        };
        let f = frame.min(NFRAMES - 1);
        draw_sub(&self.tex, x - FW / 2.0, y - FH, Rect::new(f as f32 * FW, row as f32 * FH, FW, FH), flip, tint);
    }

    /// KO'd lying-down pose; (x, y) = centre on the ground.
    pub fn draw_ko(&self, x: f32, y: f32, tint: Color) {
        draw_sub(&self.tex, x - KO_W as f32 / 2.0, y - KO_H as f32, Rect::new(0.0, FH * 3.0, KO_W as f32, KO_H as f32), false, tint);
    }
}

// ------------------------------------------------------------------ portraits

const PS: i32 = 40;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PHair {
    Tousled,
    Braid,
    Long,
    Bun,
    Bald,
    Short,
    Hood,
    /// pulled back off the forehead, braid over the shoulder
    Swept,
    /// side hair only; a bandana / hat is drawn over the crown
    Under,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PMouth {
    Smile,
    Grin,
    Flat,
    Frown,
}

struct PSpec {
    l: Look,
    hair: PHair,
    mouth: PMouth,
    /// +1 stern (inner ends low), -1 soft/worried, 0 neutral
    brow: i32,
    who: &'static str,
}

/// 40x40 dialogue bust (transparent background). None for speakers without one.
pub fn portrait(speaker: &str) -> Option<Canvas> {
    use PHair::*;
    use PMouth::*;
    let (id, hair, mouth, brow, who) = match speaker {
        "Wren" => ("wren", Tousled, Smile, 1, "wren"),
        "Izzy" => ("izzy", Braid, Grin, 0, "izzy"),
        "Sela" => ("sela", Long, Smile, -1, "sela"),
        "Odile" | "Gran" => ("odile", Bun, Smile, -1, "odile"),
        "Mayor Pell" | "Mayor" | "Pell" => ("mayor", Bald, Flat, 0, "mayor"),
        "Thessaly" | "Elder" | "Elder Thessaly" => ("thessaly", Long, Flat, 1, "thessaly"),
        "Master Orin" | "Orin" => ("orin", Bald, Flat, -1, "orin"),
        "Hask" | "Brother Hask" => ("hask_npc", Hood, Flat, 1, "hask"),
        "Innkeeper" => ("innkeep", Bun, Smile, 0, "innkeep"),
        "Merchant" => ("merchant", Short, Smile, 0, "merchant"),
        "Kael" | "Forgemother Kael" | "Forgemother" => ("kael", Swept, Grin, 1, "kael"),
        "Vesper" | "Hollow Herald" | "The Hollow Herald" => ("vesper", Long, Flat, -1, "vesper"),
"Hilde" => ("forger2", Under, Flat, -1, "hilde"),
        "Sigrun" => ("sigrun", Tousled, Grin, 1, "sigrun"),
        "Old Gerta" | "Gerta" => ("rime_citizen", Hood, Smile, -1, "gerta"),
        "Echo" | "Echo Villager" | "Echo villager" => ("echo_villager", Short, Flat, -1, "echo"),
        "The Last Keeper" | "Last Keeper" => ("oldman", Bald, Frown, -1, "keeper"),
        "Fisher" | "Fisherman" | "Old Fisher" => ("fisher", Under, Smile, 0, "fisher"),
        "Ilse" | "Professor Ilse" | "Professor Ilse Marrow" | "Professor Marrow" | "Ilse Marrow" => ("ilse", Bun, Smile, 0, "ilse"),
        _ => return None,
    };
    let mut l = look_for(id);
    if who == "thessaly" {
        l.skin = hex(SKIN_MED);
    }
    if who == "kael" {
        // forge-light rim
        l.glow = Some(hex("#ffa040"));
    }
    if who == "gerta" {
        l.female = true;
        l.body = Body::Old;
        l.hair = hex("#d8d4d0");
        l.eyes = hex("#5a6a8a");
        l.skin = hex("#eec4a4");
    }
    if who == "keeper" {
        // frozen ghost: pale blue skin, frosted beard, oilskin and sou'wester
        l.skin = hex("#9cc4e4");
        l.hair = hex("#d8ecf8");
        l.eyes = hex("#bfeaff");
        l.top = hex("#7a7862");
        l.top2 = hex("#46485a");
        l.hat_col = hex("#8a8668");
        l.metal = hex("#a8b8c8");
        l.glow = Some(hex("#7ac8ff"));
        l.extras = [Extra::Beard, Extra::None, Extra::None, Extra::None];
    }
    if who == "fisher" {
        l.hat_col = hex("#d8c080");
    }
    let mut c = build_portrait(&PSpec { l, hair, mouth, brow, who });
    if who == "keeper" || who == "echo" {
        ghost_portrait(&mut c, who == "keeper");
    }
    Some(c)
}

/// Ghostly finish: cold under-light, translucent silhouette edges, fade at the bottom.
fn ghost_portrait(c: &mut Canvas, underlight: bool) {
    let (w, h) = (c.w as i32, c.h as i32);
    let src = c.px.clone();
    let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && src[(y * w + x) as usize][3] > 0;
    let cold = hex("#8ad4ff");
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let p = src[i];
            if p[3] == 0 {
                continue;
            }
            let mut col = Color::from_rgba(p[0], p[1], p[2], 255);
            if underlight {
                let k = ((y as f32 - 20.0) / 20.0).clamp(0.0, 1.0) * 0.32;
                col = mix(col, cold, k);
            }
            let mut a = 1.0f32;
            let edge = !at(x - 1, y) || !at(x + 1, y) || !at(x, y - 1) || !at(x, y + 1);
            if edge {
                a = 0.55;
            } else if !at(x - 2, y) || !at(x + 2, y) || !at(x, y - 2) {
                a = 0.85;
            }
            if y >= 33 {
                let f = 1.0 - (y - 32) as f32 / 9.0;
                a *= if (x + y) % 2 == 0 { f } else { f * 0.6 };
            }
            c.px[i] = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, (a.clamp(0.0, 1.0) * 255.0) as u8];
        }
    }
}

/// Head silhouette half-width at row y (skull + jaw), centred on x = 20.
fn p_head_hw(y: i32) -> f32 {
    let yf = y as f32 + 0.5;
    if y < 3 {
        0.0
    } else if yf <= 16.0 {
        let t = (yf - 16.0) / 13.0;
        10.2 * (1.0 - t * t).max(0.0).sqrt()
    } else if y <= 21 {
        10.2
    } else {
        (10.2 - (yf - 21.5) * 0.95).max(0.0)
    }
}

fn in_head(x: i32, y: i32) -> bool {
    let hw = p_head_hw(y);
    ((x as f32 + 0.5) - 20.0).abs() <= hw && y <= 30
}

fn build_portrait(sp: &PSpec) -> Canvas {
    let l = &sp.l;
    let pal = Pal::new(l);
    let mut d = Doll::sized(PS, PS);
    let old = l.body == Body::Old || sp.who == "mayor";
    // back hair
    if sp.hair == PHair::Long {
        for y in 8..PS {
            for x in 5..35 {
                let dx = (x as f32 + 0.5 - 20.0).abs();
                let lim = 12.5 + ((y - 8) as f32 * 0.12);
                if dx <= lim && !(y > 30 && dx < 8.0) {
                    let t = if x > 28 { 2 } else if dx > lim - 1.0 { 2 } else { 1 };
                    let t = if (x + y / 3) % 4 == 0 && y > 20 { 3 } else { t };
                    d.set(x, y, Mt::Hair, t);
                }
            }
        }
    }
    if sp.hair == PHair::Hood {
        for y in 1..PS {
            for x in 0..PS {
                let dx = (x as f32 + 0.5 - 20.0) / 15.5;
                let dy = (y as f32 + 0.5 - 18.0) / 17.0;
                if dx * dx + dy * dy <= 1.0 || (y > 28 && (x as f32 - 19.5).abs() < 18.0) {
                    let t = if x > 27 { 2 } else if x < 9 && y < 20 { 0 } else { 1 };
                    d.set(x, y, Mt::Hat, t);
                }
            }
        }
        d.layer();
    }
    // shoulders / clothes
    p_body(&mut d, sp);
    d.layer();
    // neck
    for y in 25..34 {
        for x in 16..24 {
            let t = if y < 29 { 3 } else if x > 21 { 3 } else { 2 };
            d.set(x, y, Mt::Skin, t);
        }
    }
    p_collar(&mut d, sp);
    d.layer();
    // head
    for y in 3..31 {
        for x in 8..32 {
            if in_head(x, y) {
                let rel = (x as f32 + 0.5 - 20.0) / p_head_hw(y).max(1.0);
                let mut t = 1;
                if rel > 0.62 || (y >= 27 && rel > 0.1) {
                    t = 2;
                }
                if rel < -0.55 && (12..=22).contains(&y) {
                    t = 0;
                }
                if y >= 29 {
                    t = 2;
                }
                d.set(x, y, Mt::Skin, t);
            }
        }
    }
    // ears
    for (ex, t) in [(9, 1u8), (30, 2u8)] {
        for y in 18..23 {
            d.set(ex, y, Mt::Skin, t);
        }
        d.set(ex, 20, Mt::Skin, 3);
    }
    d.set(9, 18, Mt::Skin, 0);
    p_face(&mut d, sp, old);
    if l.has(Extra::Beard) {
        p_beard(&mut d, sp);
    }
    d.layer();
    p_hair(&mut d, sp);
    // cast shadow of the fringe on the forehead
    for y in (1..PS).rev() {
        for x in 0..PS {
            if d.is(x, y, Mt::Skin) && d.is(x, y - 1, Mt::Hair) && y > 8 {
                d.darken(x, y, 2);
            }
        }
    }
    if sp.hair == PHair::Hood {
        for y in 0..34 {
            for x in 0..PS {
                let dx = (x as f32 + 0.5 - 20.0) / 15.5;
                let dy = (y as f32 + 0.5 - 18.0) / 17.0;
                let ox = (x as f32 + 0.5 - 20.0) / 9.6;
                let oy = (y as f32 + 0.5 - 20.0) / 12.5;
                if dx * dx + dy * dy <= 1.0 && ox * ox + oy * oy > 1.0 {
                    let t = if x > 27 { 2 } else if x < 10 && y < 18 { 0 } else { 1 };
                    let t = if (x == 12 || x == 27) && y > 6 { 2 } else { t };
                    d.set(x, y, Mt::Hat, t);
                }
            }
        }
    }
    p_head_extras(&mut d, sp);
    let mut c = resolve(&d, &pal);
    // soft rim light along the left edge of the silhouette
    let _ = &mut c;
    c
}

fn p_body(d: &mut Doll, sp: &PSpec) {
    let l = &sp.l;
    let stout = l.body == Body::Stout;
    for y in 30..PS {
        let hw = (9.5 + (y - 30) as f32 * 2.6).min(if stout { 20.0 } else { 18.0 });
        for x in 0..PS {
            let dx = x as f32 + 0.5 - 20.0;
            if dx.abs() <= hw {
                let rel = dx / hw;
                let t = if rel > 0.7 { 3 } else if rel > 0.35 { 2 } else if rel < -0.6 && y < 35 { 0 } else { 1 };
                d.set(x, y, Mt::Top, t);
            }
        }
    }
    // folds
    for y in 34..PS {
        d.darken(9 + (y - 34) / 3, y, 2);
        d.darken(30 - (y - 34) / 3, y, 3);
    }
}

fn p_collar(d: &mut Doll, sp: &PSpec) {
    let l = &sp.l;
    match sp.who {
        "wren" => {
            // shirt V
            for y in 31..PS {
                let hw = ((y - 31) / 2).min(3);
                for x in 20 - hw - 1..20 + hw + 1 {
                    d.set(x, y, Mt::Top2, if x > 20 { 2 } else { 1 });
                }
            }
            // coat lapels
            for y in 32..PS {
                let k = (y - 32) / 2;
                d.set(16 - k, y, Mt::Top, 0);
                d.set(24 + k, y, Mt::Top, 2);
            }
            // satchel strap across the chest
            for k in 0..9 {
                d.set(27 - k, 31 + k, Mt::Belt, 1);
                d.set(28 - k, 31 + k, Mt::Belt, 2);
            }
            // scarf wrapped high round the neck, knot + tail on the right
            for y in 27..33 {
                let hw = 6 + (y - 27) / 2;
                for x in 20 - hw..20 + hw {
                    let rel = x - (20 - hw);
                    let t = if y == 27 || rel < 2 { 0 } else if x > 20 + hw - 4 { 2 } else { 1 };
                    let t = if (x + y) % 5 == 0 && t == 1 { 2 } else { t };
                    d.set(x, y, Mt::Acc, t);
                }
            }
            for (k, y) in (31..PS).enumerate() {
                let x = 23 + (k as i32) / 3;
                d.set(x, y, Mt::Acc, 1);
                d.set(x + 1, y, Mt::Acc, 1);
                d.set(x + 2, y, Mt::Acc, 2);
                d.set(x + 3, y, Mt::Acc, 3);
            }
        }
        "izzy" => {
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 1).min(4);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Top2, if x >= 20 { 2 } else { 1 });
                }
            }
            // big jacket collar
            for y in 30..35 {
                for k in 0..3 {
                    d.set(14 - (y - 30) / 2 + k - 1, y, Mt::Top, if k == 0 { 0 } else { 1 });
                    d.set(25 + (y - 30) / 2 - k + 1, y, Mt::Top, if k == 0 { 3 } else { 2 });
                }
            }
            // zip/placket and a strap
            for y in 35..PS {
                d.set(20, y, Mt::Metal, if y % 2 == 0 { 0 } else { 2 });
            }
            for k in 0..8 {
                d.set(11 + k / 2, 32 + k, Mt::Belt, 1);
            }
        }
        "sela" | "priestess" => {
            for y in 30..PS {
                let hw = ((y - 30) / 2 + 2).min(6);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Top2, if x >= 22 { 2 } else { 1 });
                }
                // wave trim along the collar edge
                d.set(20 - hw - 1, y, Mt::Acc, if y % 3 == 0 { 0 } else { 1 });
                d.set(20 + hw, y, Mt::Acc, if y % 3 == 0 { 1 } else { 2 });
            }
            for x in 6..34 {
                if (x * 2 + 1) % 5 == 0 {
                    d.darken(x, 39, 3);
                }
            }
            d.set(20, 36, Mt::Gem, 0);
            d.set(19, 36, Mt::Gem, 1);
            d.set(19, 37, Mt::Gem, 2);
            d.set(20, 37, Mt::Gem, 2);
        }
        "odile" | "thessaly" => {
            // shawl over the shoulders, pinned with a brooch
            for y in 30..PS {
                let hw = (11.0 + (y - 30) as f32 * 2.4).min(19.0);
                for x in 0..PS {
                    let dx = x as f32 + 0.5 - 20.0;
                    let inner = (y - 30) as f32 * 0.9;
                    if dx.abs() <= hw && dx.abs() >= 4.0 - inner * 0.4 && !(y > 33 && dx.abs() < inner - 1.0) {
                        let t = if dx > hw * 0.5 { 2 } else if dx < -hw * 0.7 { 0 } else { 1 };
                        let t = if (x % 3 == 0 && y % 2 == 0) && t == 1 { 2 } else { t };
                        d.set(x, y, Mt::Acc, t);
                    }
                }
            }
            if sp.who == "thessaly" {
                for (k, x) in (13..28).step_by(2).enumerate() {
                    let y = 31 + ((x as f32 - 20.0).abs() * -0.25 + 3.0) as i32;
                    d.set(x, y, if k % 2 == 0 { Mt::Gem } else { Mt::Metal }, 1);
                }
            } else {
                d.paint(19, 34, &["!m", "mM"], false);
            }
        }
        "mayor" => {
            for y in 30..PS {
                for x in 17..23 {
                    d.set(x, y, Mt::Top2, if x > 20 { 2 } else { 1 });
                }
            }
            // gold chain of office
            for x in 8..32 {
                let dx = (x as f32 + 0.5 - 20.0) / 12.0;
                let y = 31 + ((1.0 - dx * dx) * 6.0) as i32;
                d.set(x, y, Mt::Metal, if x % 2 == 0 { 0 } else { 2 });
            }
            d.paint(18, 37, &[".!m.", "!qgM", "mgGM"], false);
        }
        "orin" => {
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 2).min(5);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Top2, if x > 20 { 2 } else { 1 });
                }
            }
            for x in 4..36 {
                d.set(x, 38, Mt::Metal, if x < 20 { 1 } else { 2 });
            }
        }
        "kael" => {
            // open rolled shirt collar
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 2).min(5);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Skin, if x > 21 { 2 } else { 1 });
                }
                d.set(20 - hw - 1, y, Mt::Top, 0);
                d.set(20 + hw, y, Mt::Top, 2);
            }
            // leather apron bib with neck straps and a rivet
            for y in 35..PS {
                for x in 12..28 {
                    d.set(x, y, Mt::Cloth, if x > 24 { 2 } else if x == 12 || y == 35 { 0 } else { 1 });
                }
            }
            for k in 0..6 {
                d.set(12 - k / 3, 34 - k, Mt::Cloth, 2);
                d.set(27 + k / 3, 34 - k, Mt::Cloth, 2);
            }
            d.set(13, 36, Mt::Metal, 0);
            d.set(26, 36, Mt::Metal, 1);
            // scorch marks + soot on the shirt
            for (x, y) in [(18, 37), (19, 38), (22, 36), (8, 33), (32, 35)] {
                d.darken(x, y, 3);
            }
        }
        "hilde" | "sigrun" => {
            let big = sp.who == "sigrun";
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 2).min(5);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Skin, if x > 21 { 2 } else { 1 });
                }
                d.set(20 - hw - 1, y, Mt::Top, 0);
                d.set(20 + hw, y, Mt::Top, 2);
            }
            // leather apron bib (Sigrun's is a hand-me-down, far too big)
            let (x0, x1, y0) = if big { (9, 31, 34) } else { (12, 28, 35) };
            for y in y0..PS {
                for x in x0..x1 {
                    d.set(x, y, Mt::Cloth, if x > x1 - 4 { 2 } else if x == x0 || y == y0 { 0 } else { 1 });
                }
            }
            for k in 0..6 {
                d.set(x0 - k / 3, y0 - 1 - k, Mt::Cloth, 2);
                d.set(x1 - 1 + k / 3, y0 - 1 - k, Mt::Cloth, 2);
            }
            d.set(x0 + 1, y0 + 1, Mt::Metal, 0);
            d.set(x1 - 2, y0 + 1, Mt::Metal, 1);
            if big {
                // rolled-over top edge and a crude patch
                for x in x0..x1 {
                    d.set(x, y0 + 1, Mt::Cloth, 2);
                }
                d.paint(13, 37, &["LlL", "l_l"], false);
                // crystal shard on a cord
                for k in 0..5 {
                    d.set(15 + k, 30 + k, Mt::Ink, 1);
                    d.set(25 - k, 30 + k, Mt::Ink, 1);
                }
                d.paint(19, 34, &[".q.", "qgG", "gGG", ".G."], false);
            } else {
                for (x, y) in [(17, 37), (23, 36), (8, 34)] {
                    d.darken(x, y, 3);
                }
            }
        }
        "gerta" => {
            // blue scarf wrapped high under the chin
            for y in 28..35 {
                let hw = 8 + (y - 28) / 2;
                for x in 20 - hw..20 + hw {
                    let t = if y == 28 || x < 20 - hw + 2 { 0 } else if x > 20 + hw - 4 { 2 } else { 1 };
                    d.set(x, y, Mt::Acc, if (x + 2 * y) % 6 == 0 && t == 1 { 2 } else { t });
                }
            }
            for y in 33..PS {
                d.set(22, y, Mt::Acc, 1);
                d.set(23, y, Mt::Acc, 2);
                d.set(24, y, Mt::Acc, 3);
            }
            for y in 35..PS {
                d.set(16, y, Mt::Metal, if y % 2 == 0 { 0 } else { 2 });
            }
        }
        "keeper" => {
            // oilskin coat with a high buttoned collar, rimed with frost
            for y in 28..36 {
                let k = (35 - y) / 3;
                for j in 0..4 {
                    d.set(12 - k + j, y, Mt::Top, if j == 0 { 0 } else { 1 });
                    d.set(27 + k - j, y, Mt::Top, if j == 0 { 3 } else { 2 });
                }
            }
            for y in (34..PS).step_by(3) {
                d.set(19, y, Mt::Metal, 0);
                d.set(20, y, Mt::Metal, 2);
            }
            for (x, y) in [(6, 35), (9, 33), (13, 29), (27, 29), (31, 34), (34, 37), (3, 38), (24, 38)] {
                d.set(x, y, Mt::White, 0);
            }
        }
        "fisher" => {
            // open shirt under a work vest, neckerchief
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 3).min(7);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Top2, if x > 21 { 2 } else { 1 });
                }
            }
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 1).min(3);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Skin, 2);
                }
            }
            for y in 34..PS {
                let k = (y - 34) / 2;
                for x in 6..14 - k {
                    d.set(x, y, Mt::Top, if x == 6 { 0 } else { 1 });
                }
                for x in 26 + k..34 {
                    d.set(x, y, Mt::Top, 2);
                }
            }
            d.paint(14, 29, &["aaa'aaaaaAAA", ".aAaaaaaaAA.", "....aaAA....", ".....aA....."], false);
        }
        "vesper" => {
            // dark inner shirt
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 1).min(4);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Top2, if x > 20 { 2 } else { 1 });
                }
            }
            // tall standing collar, ragged at the tips
            for y in 25..36 {
                let k = (35 - y) / 3;
                for j in 0..4 {
                    let tl = 13 - k + j;
                    let tr = 26 + k - j;
                    if !(y < 27 && j == 0) {
                        d.set(tl, y, Mt::Top, if j == 0 { 0 } else { 1 });
                        d.set(tr, y, Mt::Top, if j == 0 { 3 } else { 2 });
                    }
                }
            }
            d.clear(11, 25);
            d.clear(28, 26);
            // silver clasp
            d.paint(19, 34, &["!m", "MM"], false);
            // torn coat edge on the shoulders
            for x in (2..38).step_by(5) {
                d.clear(x, 39);
                d.darken(x + 1, 38, 3);
            }
        }
        "ilse" => {
            // coat lapels
            for y in 33..PS {
                let k = (y - 33) / 2;
                d.set(14 - k, y, Mt::Top, 0);
                d.set(25 + k, y, Mt::Top, 2);
            }
            // thick fur collar
            for y in 28..36 {
                let hw = 10 + (y - 28);
                for x in 20 - hw..20 + hw {
                    let dx = (x as f32 + 0.5 - 20.0).abs();
                    if dx > 4.5 + (y - 28) as f32 * 0.4 || y > 33 {
                        let t = if x > 26 { 2 } else if (x * 3 + y * 2) % 5 == 0 { 0 } else { 1 };
                        let edge = (x + y) % 3 == 0 && (y == 28 || dx > hw as f32 - 1.0);
                        if !edge {
                            d.set(x, y, Mt::Cloth, t);
                        }
                    }
                }
            }
            // mustard scarf knotted at the throat
            for y in 29..PS {
                let hw = if y < 32 { 5 } else { 3 };
                for x in 20 - hw..20 + hw {
                    if y < 32 || x >= 18 {
                        let t = if y == 29 || x < 17 { 0 } else if x > 21 { 2 } else { 1 };
                        d.set(x, y, Mt::Acc, if (x + y) % 4 == 0 && t == 1 { 2 } else { t });
                    }
                }
            }
            // brass prosthetic hand raised at the bottom-left
            d.paint(
                3,
                31,
                &[
                    ".!.!.!...",
                    "!m!m!mM..",
                    "mMmMmMM..",
                    "mMmMmMM|.",
                    "!mmmmmMM|",
                    "mm!mmmMM|",
                    "mMMMMMM||",
                    ".LLLLLL_.",
                    ".lLlLlL_.",
                ],
                false,
            );
        }
        "hask" => {
            for y in 30..PS {
                d.set(19, y, Mt::Metal, 1);
                d.set(20, y, Mt::Metal, 2);
            }
            let _ = l;
        }
        _ => {
            // generic shirt collar + apron bib
            for y in 31..PS {
                let hw = ((y - 31) / 2 + 1).min(3);
                for x in 20 - hw..20 + hw {
                    d.set(x, y, Mt::Skin, 2);
                }
            }
            if l.has(Extra::Apron) {
                for y in 35..PS {
                    for x in 13..27 {
                        d.set(x, y, Mt::Cloth, if x > 23 { 2 } else { 1 });
                    }
                }
            }
        }
    }
}

fn p_face(d: &mut Doll, sp: &PSpec, old: bool) {
    let l = &sp.l;
    let masked = sp.who == "hask";
    if masked {
        p_mask(d);
        return;
    }
    let female = l.female;
    // eyes (both share a top-left highlight)
    let eye: &[&str] = if old {
        &["kkkkk", "SFkFS", "WEQEW", ".SSS."]
    } else {
        &["kkkkk", "WFFFW", "WwkFW", "WEEQW", ".$SS."]
    };
    let eye: &[&str] = if sp.who == "vesper" {
        // heavy, downcast lids
        &["..kkk", "kkkkk", "kFFFk", "WEEQW", ".$SS."]
    } else if sp.who == "echo" {
        // blank, pupil-less glowing eyes: lost
        &["kkkkk", "WQQQW", "WEEEW", "WFFFW", ".$SS."]
    } else if sp.who == "keeper" {
        &["kkkkk", "SQQQS", "FEEEF", ".SSS."]
    } else {
        eye
    };
    let ey = if old { 18 } else { 17 };
    d.paint(12, ey, eye, false);
    d.paint(23, ey, eye, false);
    if sp.who == "vesper" {
        // tired shadows beneath the eyes
        for x in 13..17 {
            d.set(x, ey + 5, Mt::Skin, 2);
            d.set(x + 11, ey + 5, Mt::Skin, 2);
        }
    }
    if sp.who == "gerta" || sp.who == "keeper" {
        // deep wrinkles: forehead furrows, eye bags, laugh lines
        for x in 15..25 {
            if x % 4 != 0 {
                d.set(x, 11 + ((x as f32 - 19.5).abs() > 3.0) as i32, Mt::Skin, 2);
            }
        }
        for x in 12..17 {
            d.set(x, ey + 5, Mt::Skin, 2);
            d.set(x + 11, ey + 5, Mt::Skin, 2);
        }
        for (x, y) in [(10, 17), (10, 18), (29, 17), (29, 18), (14, 24), (14, 25), (25, 24), (25, 25), (16, 29), (23, 29)] {
            d.set(x, y, Mt::Skin, 2);
        }
    }
    if sp.who == "hilde" || sp.who == "fisher" {
        d.set(11, ey + 3, Mt::Skin, 2);
        d.set(28, ey + 3, Mt::Skin, 3);
    }
    if sp.who == "kael" || sp.who == "ilse" {
        // age lines
        d.set(11, ey + 3, Mt::Skin, 2);
        d.set(28, ey + 3, Mt::Skin, 3);
        d.set(16, 25, Mt::Skin, 2);
        d.set(23, 25, Mt::Skin, 3);
    }
    // lashes / outer flicks
    d.set(11, ey, Mt::Ink, 0);
    d.set(28, ey, Mt::Ink, 0);
    if female {
        d.set(11, ey - 1, Mt::Ink, 1);
        d.set(28, ey - 1, Mt::Ink, 1);
        d.set(11, ey + 1, Mt::Ink, 1);
        d.set(28, ey + 1, Mt::Ink, 1);
    }
    // brows
    let bm = if old { Mt::Hair } else { Mt::Hair };
    let by = 14;
    for k in 0..5 {
        let tilt = match sp.brow {
            1 => (k >= 3) as i32,
            -1 => -((k >= 3) as i32),
            _ => 0,
        };
        d.set(12 + k, by + tilt + (k == 0) as i32, bm, 3);
        d.set(27 - k, by + tilt + (k == 0) as i32, bm, 3);
    }
    if old {
        for k in 0..5 {
            d.set(12 + k, by - 1, bm, 1);
            d.set(27 - k, by - 1, bm, 1);
        }
        // wrinkles
        d.set(10, 19, Mt::Skin, 2);
        d.set(29, 19, Mt::Skin, 3);
        d.set(15, 25, Mt::Skin, 2);
        d.set(15, 26, Mt::Skin, 2);
        d.set(24, 25, Mt::Skin, 3);
        d.set(24, 26, Mt::Skin, 3);
        d.set(13, 22, Mt::Skin, 2);
        d.set(26, 22, Mt::Skin, 2);
    }
    // nose
    d.set(20, 22, Mt::Skin, 2);
    d.set(20, 23, Mt::Skin, 2);
    d.set(21, 24, Mt::Skin, 3);
    d.set(19, 24, Mt::Skin, 2);
    d.set(19, 21, Mt::Skin, 0);
    if sp.who == "kael" {
        // soot smudges on cheek and brow
        for (x, y) in [(25, 23), (26, 24), (27, 23), (13, 12), (14, 12)] {
            d.set(x, y, Mt::Skin, 3);
        }
    }
    if sp.who == "hilde" {
        for (x, y) in [(13, 24), (14, 25), (26, 15)] {
            d.set(x, y, Mt::Skin, 3);
        }
    }
    if sp.who == "sigrun" {
        // soot swiped across the nose
        for (x, y) in [(18, 22), (19, 22), (21, 23), (22, 23), (26, 25)] {
            d.set(x, y, Mt::Skin, 3);
        }
    }
    // blush
    if (female || sp.who == "wren") && !matches!(sp.who, "vesper" | "kael" | "echo" | "hilde") {
        for (x, y) in [(13, 23), (14, 23), (25, 23), (26, 23)] {
            d.set(x, y, Mt::Mouth, 0);
        }
    }
    // mouth
    match sp.mouth {
        PMouth::Smile => {
            d.paint(17, 26, &["R....R", ".RrrR."], false);
        }
        PMouth::Grin => {
            d.paint(17, 26, &["RRRRRR", ".RwwR.", "..rr.."], false);
        }
        PMouth::Flat => {
            d.paint(18, 27, &["RRRR"], false);
        }
        PMouth::Frown => {
            d.paint(17, 26, &[".RRRR.", "R....R"], false);
        }
    }
    // lip highlight / chin
    d.set(20, 28, Mt::Skin, 0);
    if sp.who == "sigrun" {
        // lopsided cheeky grin
        d.set(23, 25, Mt::Mouth, 2);
    }
    if sp.who == "echo" {
        // lips slightly parted, as if about to ask where it is
        d.paint(19, 27, &["rR"], false);
    }
    if sp.who == "vesper" {
        // the faint downturn of a woman who has stopped hoping
        d.set(17, 28, Mt::Mouth, 2);
        d.set(22, 28, Mt::Mouth, 2);
    }
}

fn p_mask(d: &mut Doll) {
    // barnacled bone mask with glowing eye-holes
    for y in 7..31 {
        for x in 8..32 {
            if in_head(x, y) && y >= 8 {
                let rel = (x as f32 + 0.5 - 20.0) / p_head_hw(y).max(1.0);
                let t = if rel > 0.55 { 2 } else if rel < -0.5 && y < 20 { 0 } else { 1 };
                d.set(x, y, Mt::Bone, t);
            }
        }
    }
    d.paint(12, 16, &["okkkko", "kkTtkk", "oktkko", ".okko."], false);
    d.paint(22, 16, &["okkkko", "kkTtkk", "oktkko", ".okko."], false);
    // nose ridge and teeth slits
    d.paint(19, 21, &["jN", "nN", "NN"], false);
    d.paint(15, 26, &["kNkNkNkNk", ".k.k.k.k."], false);
    // cracks + barnacles
    d.paint(25, 9, &["N.", ".N", ".N", "N."], false);
    for (x, y) in [(11, 11), (28, 24), (13, 27)] {
        d.paint(x - 1, y - 1, &[".j.", "jNN", ".N."], false);
    }
}

fn p_beard(d: &mut Doll, sp: &PSpec) {
    let long = sp.who == "orin";
    let bottom = if long { PS } else { 35 };
    for y in 23..bottom {
        for x in 6..34 {
            let dx = x as f32 + 0.5 - 20.0;
            let hw = if y < 30 { p_head_hw(y) + 0.6 } else { (p_head_hw(29) + 0.6 - (y - 29) as f32 * if long { 0.45 } else { 1.1 }).max(1.0) };
            if dx.abs() <= hw && !(y < 26 && dx.abs() < 7.0 && y > 23) {
                let rel = dx / hw;
                let t = if rel > 0.45 { 2 } else if rel < -0.4 { 0 } else { 1 };
                let t = if (x + y * 2) % 5 == 0 { 2 } else { t };
                let t = if (x * 3 + y) % 7 == 0 && rel > 0.0 { 3 } else { t };
                d.set(x, y, Mt::Hair, t);
            }
        }
    }
    // moustache over the lip
    d.paint(14, 25, &[".^hhhh..hhhH.", "^hhhH#RR#hhhH", ".hHH......HH."], false);
}

fn hair_mask(sp: &PSpec, x: i32, y: i32) -> bool {
    let xf = x as f32 + 0.5;
    let yf = y as f32 + 0.5;
    let cap = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let dx = (xf - cx) / rx;
        let dy = (yf - cy) / ry;
        dx * dx + dy * dy <= 1.0
    };
    // lock triangles hanging from y0 to tip
    let lock = |xc: f32, w: f32, y0: f32, tip: f32| yf >= y0 && yf <= tip && (xf - xc).abs() <= w * (tip - yf) / (tip - y0);
    match sp.hair {
        PHair::Tousled => {
            let top = cap(20.0, 12.5, 12.6, 10.5) && yf < 12.0;
            let spikes = [(9.0, 4.0, 6.0, 1.0), (14.0, 1.5, 9.0, 3.0), (24.0, 0.5, 30.0, 2.0), (30.0, 4.0, 33.0, 8.0)];
            let mut sp_hit = false;
            for (bx, by, tx, ty) in spikes {
                // thin triangle from base point area to tip
                let t = ((yf - ty) / (by + 5.0 - ty)).clamp(0.0, 1.0);
                let cx = tx + (bx - tx) * t;
                if yf >= ty && yf <= by + 5.0 && (xf - cx).abs() <= 0.6 + t * 2.2 {
                    sp_hit = true;
                }
            }
            let bangs = [(10.5, 2.6, 11.0, 19.0), (14.5, 2.6, 11.0, 16.5), (18.5, 2.4, 11.0, 15.5), (22.5, 2.6, 11.0, 16.0), (26.5, 2.6, 11.0, 17.0), (29.6, 2.0, 11.0, 21.0)];
            let b = bangs.iter().any(|&(xc, w, y0, tip)| lock(xc, w, y0, tip));
            let sides = (xf < 11.0 || xf > 29.0) && yf < 23.0 && cap(20.0, 13.0, 11.6, 13.0);
            top || sp_hit || b || sides
        }
        PHair::Braid => {
            let top = cap(20.0, 12.5, 12.0, 10.0) && yf < 12.0;
            // side-swept bangs
            let bangs = [(12.0, 3.2, 11.0, 17.0), (17.0, 3.0, 11.0, 14.5), (22.0, 3.0, 11.0, 14.0), (27.0, 3.0, 11.0, 15.5), (30.0, 2.0, 11.0, 22.0)];
            let b = bangs.iter().any(|&(xc, w, y0, tip)| lock(xc, w, y0, tip));
            let sides = (xf < 11.0 || xf > 29.0) && yf < 25.0 && cap(20.0, 13.0, 11.4, 14.0);
            // braid over the right shoulder
            let braid = yf >= 22.0 && (xf - (30.0 + (yf - 22.0) * 0.12)).abs() <= 2.6 - ((y as i32 % 3) == 0) as i32 as f32;
            top || b || sides || braid
        }
        PHair::Long => {
            let top = cap(20.0, 12.5, 12.2, 10.5) && yf < 12.0;
            // centre-parted fringe
            let bangs = [(12.0, 3.0, 11.0, 17.0), (16.0, 2.6, 11.0, 14.0), (24.0, 2.6, 11.0, 14.0), (28.0, 3.0, 11.0, 17.0)];
            let b = bangs.iter().any(|&(xc, w, y0, tip)| lock(xc, w, y0, tip));
            let sides = (xf < 11.5 || xf > 28.5) && yf < 34.0 && yf > 8.0 && cap(20.0, 16.0, 12.6, 22.0);
            top || b || sides
        }
        PHair::Short => {
            let top = cap(20.0, 12.5, 11.4, 9.5) && yf < 12.0;
            let bangs = [(13.0, 3.0, 11.0, 14.0), (18.0, 3.0, 11.0, 13.5), (23.0, 3.0, 11.0, 13.5), (27.5, 2.5, 11.0, 15.0)];
            let b = bangs.iter().any(|&(xc, w, y0, tip)| lock(xc, w, y0, tip));
            let sides = (xf < 11.0 || xf > 29.0) && yf < 19.0 && cap(20.0, 13.0, 11.0, 12.0);
            top || b || sides
        }
        PHair::Bun => {
            let top = cap(20.0, 13.0, 11.4, 10.0) && yf < 11.5;
            let bun = cap(20.0, 3.5, 5.0, 3.8);
            let sides = (xf < 11.0 || xf > 29.0) && yf < 19.0 && cap(20.0, 13.0, 11.2, 11.0);
            top || bun || sides
        }
        PHair::Bald => {
            // fringe round the sides and back
            (xf < 11.5 || xf > 28.5) && yf > 10.0 && yf < 23.0 && cap(20.0, 15.0, 11.6, 12.0)
        }
        PHair::Hood => false,
        PHair::Under => {
            let sides = (xf < 11.5 || xf > 28.5) && yf > 9.0 && yf < 22.0 && cap(20.0, 14.0, 11.8, 12.0);
            let top = cap(20.0, 12.5, 12.0, 10.0) && yf < 13.0;
            let wisps = lock(13.0, 1.6, 12.0, 16.0) || lock(27.0, 1.4, 12.0, 15.0);
            sides || top || wisps
        }
        PHair::Swept => {
            // hairline high on the forehead, everything drawn back
            let top = cap(20.0, 12.5, 12.4, 10.5) && yf < 9.0 + (xf - 20.0).abs() * 0.22;
            let sides = (xf < 11.0 || xf > 29.0) && yf < 23.0 && cap(20.0, 13.0, 11.6, 13.5);
            let stray = lock(13.0, 1.4, 8.5, 14.5) || lock(27.5, 1.2, 8.5, 13.0);
            let braid = yf >= 21.0 && (xf - (30.5 + (yf - 21.0) * 0.15)).abs() <= 2.8 - ((y % 3) == 0) as i32 as f32;
            top || sides || stray || braid
        }
    }
}

fn p_hair(d: &mut Doll, sp: &PSpec) {
    let mut m = vec![false; (PS * PS) as usize];
    for y in 0..PS {
        for x in 0..PS {
            m[(y * PS + x) as usize] = hair_mask(sp, x, y);
        }
    }
    let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < PS && y < PS && m[(y * PS + x) as usize];
    for y in 0..PS {
        for x in 0..PS {
            if !at(x, y) {
                continue;
            }
            let mut t = 1u8;
            let xf = x as f32 + 0.5;
            let yf = y as f32 + 0.5;
            // shaded right side + underside of locks
            if x >= 27 || !at(x + 1, y) || !at(x, y + 1) {
                t = 2;
            }
            if !at(x, y + 1) && x > 22 {
                t = 3;
            }
            // highlight sheen arc
            let dist = ((xf - 16.0).powi(2) + (yf - 12.0).powi(2) * 1.6).sqrt();
            if dist > 6.0 && dist < 7.6 && yf < 11.0 && xf < 26.0 {
                t = 0;
            }
            if !at(x - 1, y) && !at(x, y - 1) && x < 20 {
                t = 0;
            }
            // strand separations
            if sp.hair != PHair::Bald && yf > 10.0 && yf < 24.0 && (x == 16 || x == 20 || x == 24) && at(x, y - 1) && yf < 14.0 {
                t = t.max(2);
            }
            if matches!(sp.hair, PHair::Braid | PHair::Swept) && yf > 22.0 && xf > 27.0 {
                // braid lobes
                t = if (y % 3) == 0 { 3 } else if (y % 3) == 1 && x < 31 { 0 } else { 1 };
                if !at(x + 1, y) {
                    t = 2;
                }
            }
            if sp.hair == PHair::Long && yf > 20.0 && (x == 10 || x == 30) {
                t = 3;
            }
            d.set(x, y, Mt::Hair, t);
        }
    }
    // parting / crown line
    if sp.hair == PHair::Bun {
        for y in 4..11 {
            d.set(20, y + 2, Mt::Hair, 3);
        }
        d.set(16, 4, Mt::Hair, 0);
        d.set(17, 3, Mt::Hair, 0);
        if sp.who == "ilse" {
            // a streak of early grey swept back from the temple
            for (x, y) in [(13, 9), (13, 8), (14, 7), (15, 6), (16, 5), (17, 4), (14, 8), (15, 7)] {
                if d.is(x, y, Mt::Hair) {
                    d.set(x, y, Mt::Bone, if y < 6 { 0 } else { 1 });
                }
            }
            // pencil stuck through the bun
            d.paint(22, 0, &["...\\", "..d.", ".D..", "/..."], false);
        } else {
            // hair pin
            d.paint(22, 1, &["...!", "..m.", ".m..", "M..."], false);
        }
    }
    if sp.hair == PHair::Swept {
        // combed-back strands
        for (x0, y0) in [(14, 4), (19, 3), (24, 4)] {
            for k in 0..4 {
                d.set(x0 + k / 2 - 1, y0 + k + 1, Mt::Hair, 2);
            }
        }
        d.paint(28, 21, &[".aA", "aaA", ".A."], false);
    }
    if sp.hair == PHair::Bald {
        // scalp shine
        d.set(14, 6, Mt::Skin, 0);
        d.set(15, 5, Mt::Skin, 0);
        d.set(16, 5, Mt::Skin, 0);
    }
}

fn p_head_extras(d: &mut Doll, sp: &PSpec) {
    let l = &sp.l;
    if l.has(Extra::Goggles) {
        // brass goggles pushed up on the forehead
        let strap_y = 9;
        for x in 8..32 {
            if d.is(x, strap_y, Mt::Hair) || d.is(x, strap_y + 1, Mt::Hair) {
                d.set(x, strap_y, Mt::Belt, 1);
                d.set(x, strap_y + 1, Mt::Belt, 2);
            }
        }
        for cx in [14, 25] {
            d.paint(cx - 3, 6, &[".!mmM.", "!mqgmM", "mqgGGM", "mgGGGM", "MmGGM|", ".MM||."], false);
        }
        d.set(19, 9, Mt::Metal, 1);
        d.set(20, 9, Mt::Metal, 2);
    }
    if l.has(Extra::Circlet) {
        for x in 8..32 {
            let y = 11 + ((x as f32 - 19.5).abs() * 0.12) as i32;
            if d.is(x, y, Mt::Hair) || d.is(x, y, Mt::Skin) {
                d.set(x, y, Mt::Metal, if x < 20 { 0 } else { 1 });
            }
        }
        d.paint(18, 10, &[".!m.", "!qgM", "mgGM", ".MM."], false);
    }
    if sp.who == "hask" {
        // hood rim: inner shadow + gold trim round the face opening
        for y in 2..PS {
            for x in 0..PS {
                if d.is(x, y, Mt::Hat) {
                    let near_face = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| d.is(x + dx, y + dy, Mt::Bone) || d.is(x + dx, y + dy, Mt::Ink));
                    if near_face {
                        d.set(x, y, Mt::Hat, 3);
                    }
                }
            }
        }
        for y in 2..PS {
            for x in 0..PS {
                if d.is(x, y, Mt::Hat) && d.get(x, y).unwrap().t != 3 {
                    let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| d.get(x + dx, y + dy).map(|p| p.m == Mt::Hat && p.t == 3).unwrap_or(false));
                    if near && (x + y) % 1 == 0 {
                        d.set(x, y, Mt::Metal, if x < 20 { 0 } else { 1 });
                    }
                }
            }
        }
        // shadow over the mask top
        for x in 8..32 {
            for y in 6..11 {
                d.darken(x, y, 2);
            }
        }
    }
    let cap = |x: i32, y: i32, cx: f32, cy: f32, rx: f32, ry: f32| {
        let dx = (x as f32 + 0.5 - cx) / rx;
        let dy = (y as f32 + 0.5 - cy) / ry;
        dx * dx + dy * dy <= 1.0
    };
    if sp.who == "hilde" {
        // rust bandana tied over the crown, knot + tails at the back right
        for y in 0..PS {
            for x in 0..PS {
                let xf = x as f32 + 0.5 - 20.0;
                if cap(x, y, 20.0, 13.0, 12.6, 11.0) && (y as f32) < 12.0 + xf.abs() * 0.08 {
                    let t = if x > 27 { 2 } else if x < 14 && y < 8 { 0 } else { 1 };
                    let t = if (x - y * 2).rem_euclid(9) == 0 && t == 1 { 2 } else { t };
                    d.set(x, y, Mt::Hat, t);
                }
            }
        }
        for x in 8..32 {
            d.darken(x, 12, 2);
        }
        d.paint(29, 9, &[".yyY", "yyYY}", ".Y}Y}", "..y.Y}", "..yY.}", "...Y..}"], false);
        // ponytail peeking out below
        d.paint(30, 18, &["hH", "hH", "^H", "hH", ".H"], false);
    }
    if sp.who == "gerta" {
        // fur ruff round the hood opening + wisps of grey hair
        let mut inner = vec![];
        for y in 0..PS {
            for x in 0..PS {
                if d.is(x, y, Mt::Hat) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| matches!(d.get(x + dx, y + dy).map(|p| p.m), Some(Mt::Skin) | Some(Mt::Hair))) {
                    inner.push((x, y));
                }
            }
        }
        let mut outer = vec![];
        for &(x, y) in &inner {
            for (dx, dy) in [(1, 0), (-1, 0), (0, -1), (0, 1)] {
                if d.is(x + dx, y + dy, Mt::Hat) && (x * 2 + y) % 5 != 0 {
                    outer.push((x + dx, y + dy));
                }
            }
        }
        for (x, y) in outer {
            d.set(x, y, Mt::Cloth, if x > 27 { 2 } else { 1 });
        }
        for (x, y) in inner {
            d.set(x, y, Mt::Cloth, if x > 27 { 1 } else if (x * 3 + y) % 4 == 0 { 1 } else { 0 });
        }
        for (x, y) in [(12, 10), (13, 11), (13, 12), (14, 10), (26, 10), (27, 11), (26, 12), (25, 10)] {
            d.set(x, y, Mt::Hair, if x < 20 { 0 } else { 1 });
        }
    }
    if sp.who == "keeper" {
        // sou'wester: rounded crown, short front brim, long flap down the back right
        for y in 0..PS {
            for x in 0..PS {
                let crown = cap(x, y, 19.0, 7.5, 10.5, 6.0) && y < 11;
                let brim = y >= 9 && y <= 12 && x >= 6 && x <= 33 && (y as f32) < 11.0 + (x as f32 - 20.0) * 0.1 + 1.5;
                let flap = x >= 27 && x <= 35 && y >= 10 && (y as f32) < 26.0 - (35 - x) as f32 * 0.6;
                if crown || brim || flap {
                    let t = if y >= 11 && !flap { 2 } else if x > 26 { 2 } else if x < 13 && y < 7 { 0 } else { 1 };
                    d.set(x, y, Mt::Hat, t);
                }
            }
        }
        for x in 6..28 {
            d.set(x, 12, Mt::Hat, 3);
            d.darken(x, 13, 2);
        }
        // rime on the crown, icicles off the brim
        for (x, y) in [(12, 4), (14, 3), (17, 2), (20, 2), (23, 3), (8, 9), (11, 9)] {
            d.set(x, y, Mt::White, 0);
        }
        for (x, y0, n) in [(8, 13, 2), (15, 13, 1), (31, 25, 3), (34, 21, 2)] {
            for k in 0..n {
                d.set(x, y0 + k, Mt::White, if k == n - 1 { 1 } else { 0 });
            }
        }
    }
    if sp.who == "fisher" {
        // battered straw hat: crown with a band, wide brim, shade on the brow
        for y in 0..PS {
            for x in 0..PS {
                let crown = x >= 11 && x <= 28 && y >= 2 && y <= 9 && cap(x, y, 20.0, 8.0, 10.0, 7.0);
                let brim = cap(x, y, 20.0, 10.5, 19.0, 2.6);
                if crown || brim {
                    let t = if x > 28 || (brim && y >= 11) { 2 } else if x < 14 && y < 6 { 0 } else { 1 };
                    let t = if crown && (x + y * 3) % 5 == 0 && t == 1 { 2 } else { t };
                    d.set(x, y, Mt::Hat, t);
                }
            }
        }
        for x in 11..30 {
            if d.is(x, 8, Mt::Hat) {
                d.set(x, 8, Mt::Acc, if x < 20 { 1 } else { 2 });
            }
        }
        for x in 2..38 {
            for y in 13..16 {
                if d.is(x, y, Mt::Skin) {
                    d.darken(x, y, 2);
                }
            }
        }
        // frayed brim edge
        for x in (3..37).step_by(4) {
            d.set(x, 13, Mt::Hat, 3);
        }
    }
    if sp.who == "vesper" || sp.who == "kael" {
        // coloured rim light from the lantern / forge on the right edge of face & hair
        let mut marks = vec![];
        for y in 6..PS {
            for x in (1..PS).rev() {
                if let Some(p) = d.get(x, y) {
                    if !d.has(x + 1, y) && x >= 24 && matches!(p.m, Mt::Skin | Mt::Hair | Mt::Top) {
                        marks.push((x, y, p.m));
                    }
                    break;
                }
            }
        }
        for (x, y, m) in marks {
            let t = if m == Mt::Skin { 1 } else { 2 };
            if y % 5 != 0 || m == Mt::Skin {
                d.set(x, y, Mt::Glow, t);
            }
        }
    }
    if l.has(Extra::Beads) && sp.who == "thessaly" {
        for (x, y) in [(9, 24), (9, 27), (30, 24), (30, 27)] {
            d.set(x, y, Mt::Gem, 1);
            d.set(x, y + 1, Mt::Metal, 1);
        }
    }
}
