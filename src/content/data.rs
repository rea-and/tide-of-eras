//! Static game data: heroes, techs, items, equipment, enemies, formations, shops.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Elem {
    Phys,
    Tide,
    Spark,
    Ember,
    Shade,
}

impl Elem {
    pub fn name(self) -> &'static str {
        match self {
            Elem::Phys => "Physical",
            Elem::Tide => "Tide",
            Elem::Spark => "Spark",
            Elem::Ember => "Ember",
            Elem::Shade => "Shade",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Enemy,
    AllEnemies,
    Area,   // enemies within radius of chosen enemy
    Line,   // enemies near line from user to chosen enemy
    Ally,
    AllAllies,
    SelfOnly,
    AllyKO, // revive
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    /// physical damage multiplier
    Phys(f32),
    /// magic damage with base power
    Magic(f32),
    Heal(f32),
    Revive(f32),
    GuardAll,
    SecondWind,
    Stun(f32),
    /// raise every ally's power for a while
    RallyAll,
    /// fill the target's ATB gauge
    Haste,
}

#[derive(Clone, Debug)]
pub struct Tech {
    pub id: &'static str,
    pub name: &'static str,
    pub user: &'static str,
    /// partner for dual techs (None for single techs)
    pub partner: Option<&'static str>,
    /// second partner for the triple tech
    pub partner2: Option<&'static str>,
    pub level: u32,
    pub mp: i32,
    pub partner_mp: i32,
    pub partner2_mp: i32,
    pub target: Target,
    pub elem: Elem,
    pub effect: Effect,
    pub extra: Option<Effect>,
    pub desc: &'static str,
    pub fx: &'static str,
}

pub fn techs() -> Vec<Tech> {
    use Effect::*;
    use Target::*;
    let t = |id, name, user, level, mp, target, elem, effect, desc, fx| Tech {
        id,
        name,
        user,
        partner: None,
        partner2: None,
        level,
        mp,
        partner_mp: 0,
        partner2_mp: 0,
        target,
        elem,
        effect,
        extra: None,
        desc,
        fx,
    };
    let mut v = vec![
        t("gaff", "Gaff Strike", "wren", 2, 2, Enemy, Elem::Phys, Phys(1.7), "A hooking blow that bites deep.", "slash"),
        t("flare", "Lantern Flare", "wren", 4, 4, AllEnemies, Elem::Spark, Magic(13.0), "Lighthouse lamp-light sears all foes.", "spark"),
        t("sweep", "Riptide Sweep", "wren", 6, 5, Area, Elem::Phys, Phys(1.35), "A wide spinning sweep around a foe.", "slash"),
        t("wind", "Second Wind", "wren", 8, 6, SelfOnly, Elem::Phys, SecondWind, "Restore vigor and raise power.", "buff"),
        t("bolt", "Bolt Shot", "izzy", 1, 2, Enemy, Elem::Phys, Phys(1.5), "A rivet bolt that never misses.", "shot"),
        t("patch", "Patch Kit", "izzy", 1, 3, Ally, Elem::Phys, Heal(22.0), "Quick field repairs for one ally.", "heal"),
        t("flash", "Flash Bomb", "izzy", 5, 5, Area, Elem::Ember, Magic(17.0), "Blinding blast that may stun.", "fire"),
        t("chain", "Chain Harpoon", "izzy", 7, 6, Line, Elem::Phys, Phys(1.6), "Pierces every foe in a line.", "shot"),
        t("mend", "Mend", "sela", 1, 3, Ally, Elem::Tide, Heal(26.0), "Soothing water heals one ally.", "heal"),
        t("undertow", "Undertow", "sela", 1, 3, Enemy, Elem::Tide, Magic(16.0), "Drags a foe into crushing water.", "water"),
        t("veil", "Tidal Veil", "sela", 4, 6, AllAllies, Elem::Tide, GuardAll, "A veil of water guards the party.", "buff"),
        t("deluge", "Deluge", "sela", 6, 9, AllEnemies, Elem::Tide, Magic(21.0), "A crashing wave hits all foes.", "water"),
        t("rouse", "Rouse", "sela", 8, 8, AllyKO, Elem::Tide, Revive(0.4), "Wakes a fallen ally.", "heal"),
    ];
    v[6].extra = Some(Stun(0.35));
    // ---- chapters 2-4
    let mut more = vec![
        t("lampstrike", "Lamp Strike", "wren", 12, 5, Enemy, Elem::Spark, Phys(2.1), "A lantern-lit blow. Shade-things hate it.", "spark"),
        t("tidebreak", "Tide Breaker", "wren", 16, 7, Line, Elem::Phys, Phys(1.9), "A charging thrust through a line of foes.", "slash"),
        t("rally", "Keeper's Rally", "wren", 20, 9, AllAllies, Elem::Phys, RallyAll, "Raises the whole party's power.", "buff"),
        t("beam", "Lighthouse Beam", "wren", 25, 12, AllEnemies, Elem::Spark, Phys(1.5), "Sweeps every foe with blinding light.", "spark"),
        t("thermite", "Thermite", "izzy", 12, 7, Area, Elem::Ember, Magic(44.0), "A white-hot charge. Melts frost.", "fire"),
        t("overclock", "Overclock", "izzy", 15, 6, Ally, Elem::Phys, Haste, "Fills an ally's gauge instantly.", "buff"),
        t("shocknet", "Shock Net", "izzy", 19, 10, AllEnemies, Elem::Spark, Magic(40.0), "A crackling net that may stun all.", "spark"),
        t("bertha", "Big Bertha", "izzy", 24, 14, Enemy, Elem::Ember, Magic(96.0), "One enormous, very illegal shell.", "fire"),
        t("riptide", "Riptide", "sela", 12, 8, Area, Elem::Tide, Magic(48.0), "A churning current around a foe.", "water"),
        t("renewal", "Tidal Renewal", "sela", 15, 12, AllAllies, Elem::Tide, Heal(58.0), "Gentle waters heal the whole party.", "heal"),
        t("grace", "Undine's Grace", "sela", 20, 14, AllyKO, Elem::Tide, Revive(1.0), "Fully restores a fallen ally.", "heal"),
        t("maelstrom", "Maelstrom", "sela", 24, 16, AllEnemies, Elem::Tide, Magic(80.0), "The sea itself rises against all foes.", "water"),
    ];
    more[6].extra = Some(Stun(0.3));
    v.extend(more);
    let d = |id, name, user, partner, mp, pmp, target, elem, effect, desc, fx| Tech {
        id,
        name,
        user,
        partner: Some(partner),
        partner2: None,
        level: 1,
        mp,
        partner_mp: pmp,
        partner2_mp: 0,
        target,
        elem,
        effect,
        extra: None,
        desc,
        fx,
    };
    v.push(d("grapple", "Grapple Drop", "wren", "izzy", 3, 2, Enemy, Elem::Phys, Phys(3.2), "Izzy harpoons, Wren drops from above.", "grapple"));
    v.push(d("beacon", "Beacon Tide", "wren", "sela", 4, 3, AllEnemies, Elem::Spark, Magic(30.0), "Lamp-light rides a shining wave.", "beacon"));
    v.push(d("steam", "Steam Burst", "izzy", "sela", 4, 4, Area, Elem::Ember, Magic(32.0), "Bomb meets tide: scalding steam!", "steam"));
    v.push(d("lamplance", "Lamp Lance", "wren", "izzy", 7, 6, Line, Elem::Spark, Phys(3.4), "Izzy's arc-line rides Wren's lit hook.", "grapple"));
    v.push(d("aurora", "Aurora Tide", "wren", "sela", 8, 8, AllEnemies, Elem::Spark, Magic(70.0), "A wave of light like the northern sky.", "beacon"));
    v.push(d("geyser", "Geyser Cannon", "izzy", "sela", 9, 9, Enemy, Elem::Tide, Magic(125.0), "Pressurised sea, fired point-blank.", "steam"));
    let mut tri = d("tideoferas", "Tide of Eras", "wren", "izzy", 12, 10, AllEnemies, Elem::Spark, Magic(170.0), "Three ages, one tide. Every Bell answers.", "triple");
    tri.partner2 = Some("sela");
    tri.partner2_mp = 14;
    v.push(tri);
    v
}

/// The triple tech is taught by the story (flag), not by level.
pub const TRIPLE_FLAG: &str = "triple_tech";

/// Single techs a dual tech requires to be known.
pub fn dual_requires(id: &str) -> (&'static str, &'static str) {
    match id {
        "grapple" => ("gaff", "bolt"),
        "beacon" => ("flare", "undertow"),
        "steam" => ("flash", "undertow"),
        "lamplance" => ("lampstrike", "shocknet"),
        "aurora" => ("lampstrike", "riptide"),
        "geyser" => ("thermite", "riptide"),
        "tideoferas" => ("tidebreak", "shocknet"),
        _ => ("", ""),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Weapon,
    Armor,
    Accessory,
    Consumable,
    Key,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub price: i32,
    pub who: &'static str, // for weapons: which hero; "" = anyone
    pub atk: i32,
    pub def: i32,
    pub mag: i32,
    pub mdef: i32,
    pub spd: i32,
    pub hp: i32,
    pub desc: &'static str,
    pub use_fx: Use,
}

/// What a consumable does when used (in battle or from the field menu).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    None,
    Heal(i32),
    HealAll(i32),
    Mp(i32),
    Revive(f32),
    Cure,
    /// full HP and MP for one ally
    Full,
}

impl Use {
    pub fn revives(self) -> bool {
        matches!(self, Use::Revive(_))
    }
    pub fn all(self) -> bool {
        matches!(self, Use::HealAll(_))
    }
}

pub fn items() -> Vec<Item> {
    let base = Item { id: "", name: "", slot: Slot::Consumable, price: 0, who: "", atk: 0, def: 0, mag: 0, mdef: 0, spd: 0, hp: 0, desc: "", use_fx: Use::None };
    let c = |id, name, price, use_fx, desc| Item { id, name, price, desc, use_fx, ..base.clone() };
    let w = |id, name, who, price, atk, mag, desc| Item { id, name, slot: Slot::Weapon, who, price, atk, mag, desc, ..base.clone() };
    let a = |id, name, price, def, mdef, desc| Item { id, name, slot: Slot::Armor, price, def, mdef, desc, ..base.clone() };
    vec![
        c("tonic", "Tonic", 12, Use::Heal(60), "Restores 60 HP."),
        c("hitonic", "Hi-Tonic", 45, Use::Heal(220), "Restores 220 HP."),
        c("moonwater", "Moonwater", 35, Use::Mp(15), "Restores 15 MP."),
        c("salt", "Rousing Salt", 60, Use::Revive(0.33), "Revives a fallen ally."),
        c("clearwater", "Clearwater", 10, Use::Cure, "Cures poison."),
        c("tidecake", "Tidecake", 120, Use::HealAll(100), "Restores 100 HP to the whole party."),
        c("megatonic", "Mega Tonic", 160, Use::Heal(600), "Restores 600 HP."),
        c("tidewater", "Tidewater", 80, Use::Mp(45), "Restores 45 MP."),
        c("lifeember", "Life Ember", 300, Use::Revive(1.0), "Revives an ally with full HP."),
        c("feastcake", "Festival Cake", 420, Use::HealAll(450), "Restores 450 HP to the whole party."),
        c("dawndew", "Dawn Dew", 900, Use::Full, "Fully restores one ally's HP and MP."),
        w("boathook", "Boathook", "wren", 0, 5, 0, "Wren's trusty lighthouse hook."),
        w("irongaff", "Iron Gaff", "wren", 130, 10, 0, "A salvager's iron gaff."),
        w("coralpike", "Coral Pike", "wren", 240, 16, 1, "Light, sharp, and grown not forged."),
        w("tidespear", "Tideglass Spear", "wren", 900, 24, 4, "Ancient Tidewright glass spear."),
        w("rivetbow", "Rivet Bow", "izzy", 0, 6, 1, "Izzy's homemade crossbow."),
        w("harpoongun", "Harpoon Gun", "izzy", 250, 12, 2, "Spring-loaded and very loud."),
        w("tempest", "Tempest Launcher", "izzy", 900, 19, 5, "Fires storm-charged bolts."),
        w("driftstaff", "Driftwood Staff", "sela", 0, 3, 4, "Carved from shrine driftwood."),
        w("coralrod", "Coral Rod", "sela", 220, 6, 9, "Hums with the tide's pull."),
        w("pearlscepter", "Pearl Scepter", "sela", 900, 9, 15, "Relic of the Tide Order."),
        // chapter 2 (forge)
        w("obsidianhook", "Obsidian Hook", "wren", 1500, 34, 4, "Volcanic glass, sharp as a promise."),
        w("emberrepeater", "Ember Repeater", "izzy", 1500, 28, 9, "Forge-tuned, fires three bolts a breath."),
        w("emberrod", "Ember Rod", "sela", 1400, 12, 23, "Warm to the touch. Always."),
        // chapter 3 (frost)
        w("glassedge", "Glassedge Hook", "wren", 0, 42, 5, "Cut from the Matriarch's own crystal."),
        w("frostbrand", "Frostbrand Hook", "wren", 3200, 46, 6, "Rimehaven steel, quenched in snowmelt."),
        w("arcrifle", "Arc Rifle", "izzy", 3200, 38, 14, "A Marrow family design. Hums ominously."),
        w("aurorastaff", "Aurora Staff", "sela", 3000, 17, 32, "Holds a sliver of the northern lights."),
        // chapter 4 (hollow)
        w("dawnlance", "Dawn Lance", "wren", 0, 60, 10, "Forged from all five Bells' echoes."),
        w("tidecannon", "Tidebreaker", "izzy", 0, 50, 20, "Izzy's masterpiece. Mostly safe."),
        w("dawnrod", "Dawnstar Rod", "sela", 0, 22, 44, "The first light after the longest night."),
        a("vest", "Sailcloth Vest", 0, 3, 2, "Sturdy, salt-stiff canvas."),
        a("coat", "Leather Coat", 110, 7, 3, "Oiled leather, warm and tough."),
        a("sharkmail", "Sharkskin Mail", 210, 12, 6, "Rough scales turn blades."),
        a("tiderobe", "Tidewright Robe", 700, 10, 14, "Woven with ward-threads."),
        a("slagplate", "Slag Plate", 1300, 19, 9, "Forge-hammered plates over leather."),
        a("emberrobe", "Emberweave Robe", 1300, 14, 19, "Fireproof, mostly."),
        a("furmail", "Furmail", 2800, 26, 14, "Mail lined with white bear fur."),
        a("rimecoat", "Rime Coat", 2800, 21, 24, "Bellwright's coat, rune-stitched."),
        a("echoplate", "Echo Plate", 0, 33, 28, "Armour remembered from every age."),
        a("dawnweave", "Dawnweave", 5200, 28, 36, "Light as morning, tough as tide."),
        Item { id: "shell", name: "Lucky Shell", slot: Slot::Accessory, price: 150, spd: 1, desc: "Speed +1. Waves favor you.", ..base.clone() },
        Item { id: "band", name: "Power Band", slot: Slot::Accessory, price: 260, atk: 4, desc: "Power +4.", ..base.clone() },
        Item { id: "pendant", name: "Seaglass Pendant", slot: Slot::Accessory, price: 300, mdef: 6, hp: 25, desc: "Max HP +25, M.Def +6.", ..base.clone() },
        Item { id: "embercharm", name: "Ember Charm", slot: Slot::Accessory, price: 1100, mag: 7, desc: "Magic +7.", ..base.clone() },
        Item { id: "forgering", name: "Forge Ring", slot: Slot::Accessory, price: 1200, atk: 8, desc: "Power +8.", ..base.clone() },
        Item { id: "frostring", name: "Frost Ring", slot: Slot::Accessory, price: 2200, def: 7, mdef: 7, desc: "Defense +7, M.Def +7.", ..base.clone() },
        Item { id: "speedgear", name: "Speed Gear", slot: Slot::Accessory, price: 2600, spd: 2, desc: "Speed +2. Tick tock.", ..base.clone() },
        Item { id: "herocrest", name: "Hero's Crest", slot: Slot::Accessory, price: 0, atk: 10, mag: 10, hp: 80, desc: "Power +10, Magic +10, HP +80.", ..base.clone() },
        Item { id: "sunstone", name: "Sunstone", slot: Slot::Accessory, price: 0, atk: 6, mag: 6, spd: 1, desc: "Power +6, Magic +6, Speed +1.", ..base.clone() },
        Item { id: "keeperlamp", name: "Keeper's Lantern", slot: Slot::Accessory, price: 0, atk: 8, mag: 8, mdef: 8, spd: 1, desc: "A Halloway lantern. All stats up.", ..base.clone() },
        Item { id: "tidecrest", name: "Tidewright Crest", slot: Slot::Accessory, price: 0, atk: 12, mag: 12, def: 8, mdef: 8, hp: 120, spd: 1, desc: "The mark of the first Bell-makers.", ..base.clone() },
        Item { id: "moment_name", name: "Lost Moment: a Name", slot: Slot::Key, desc: "A warm moment someone forgot. It whispers 'Tuesday'.", ..base.clone() },
        Item { id: "moment_boat", name: "Lost Moment: a Boat", slot: Slot::Key, desc: "A small blue boat, bobbing in a memory.", ..base.clone() },
        Item { id: "moment_song", name: "Lost Moment: a Song", slot: Slot::Key, desc: "A lullaby, three notes long.", ..base.clone() },
        Item { id: "embercore", name: "Heartfire", slot: Slot::Key, desc: "Living flame from the Crucible. It purrs.", ..base.clone() },
        Item { id: "bellheart", name: "Bellheart", slot: Slot::Key, desc: "The resonance core of an old Tidewright engine.", ..base.clone() },
        Item { id: "journal", name: "Vesper's Journal", slot: Slot::Key, desc: "A Bellwright's journal. The last pages are frozen shut.", ..base.clone() },
        Item { id: "compass", name: "Tide Compass", slot: Slot::Key, desc: "Izzy's salvaged relic. Its needle points to... when?", ..base.clone() },
        Item { id: "bellshard", name: "Bell Shard", slot: Slot::Key, desc: "A fragment of the Drowned Bell. It hums.", ..base.clone() },
    ]
}

pub fn item(id: &str) -> Item {
    items().into_iter().find(|i| i.id == id).unwrap_or_else(|| items()[0].clone())
}

#[derive(Clone, Debug)]
pub struct HeroDef {
    pub id: &'static str,
    pub name: &'static str,
    pub hp: f32,
    pub mp: f32,
    pub pow: f32,
    pub def: f32,
    pub mag: f32,
    pub mdef: f32,
    pub spd: f32,
    pub g_hp: f32,
    pub g_mp: f32,
    pub g_pow: f32,
    pub g_def: f32,
    pub g_mag: f32,
    pub g_mdef: f32,
    pub g_spd: f32,
    pub weapon: &'static str,
    pub armor: &'static str,
    pub attack_fx: &'static str,
}

pub fn hero(id: &str) -> HeroDef {
    match id {
        "izzy" => HeroDef {
            id: "izzy",
            name: "Izzy",
            hp: 62.0,
            mp: 12.0,
            pow: 8.0,
            def: 5.0,
            mag: 8.0,
            mdef: 6.0,
            spd: 11.0,
            g_hp: 11.0,
            g_mp: 2.6,
            g_pow: 1.9,
            g_def: 1.2,
            g_mag: 1.7,
            g_mdef: 1.2,
            g_spd: 0.35,
            weapon: "rivetbow",
            armor: "vest",
            attack_fx: "shot",
        },
        "sela" => HeroDef {
            id: "sela",
            name: "Sela",
            hp: 56.0,
            mp: 18.0,
            pow: 6.0,
            def: 4.0,
            mag: 11.0,
            mdef: 9.0,
            spd: 9.0,
            g_hp: 9.5,
            g_mp: 3.6,
            g_pow: 1.0,
            g_def: 1.0,
            g_mag: 2.2,
            g_mdef: 1.7,
            g_spd: 0.3,
            weapon: "driftstaff",
            armor: "vest",
            attack_fx: "hit",
        },
        _ => HeroDef {
            id: "wren",
            name: "Wren",
            hp: 72.0,
            mp: 8.0,
            pow: 10.0,
            def: 6.0,
            mag: 4.0,
            mdef: 5.0,
            spd: 10.0,
            g_hp: 13.0,
            g_mp: 1.8,
            g_pow: 2.3,
            g_def: 1.4,
            g_mag: 0.8,
            g_mdef: 1.0,
            g_spd: 0.3,
            weapon: "boathook",
            armor: "vest",
            attack_fx: "slash",
        },
    }
}

pub fn xp_for_level(l: u32) -> i32 {
    // total xp needed to reach level l
    if l <= 1 {
        0
    } else {
        let l = l as f32 - 1.0;
        (l * l * 14.0 + l * 16.0) as i32
    }
}

#[derive(Clone, Debug)]
pub struct EnemyDef {
    pub id: &'static str,
    pub name: &'static str,
    /// sprite id (lets returning enemies reuse art with a tint)
    pub art: &'static str,
    pub tint: Option<[f32; 3]>,
    pub hp: i32,
    pub pow: i32,
    pub def: i32,
    pub mag: i32,
    pub mdef: i32,
    pub spd: i32,
    pub xp: i32,
    pub gold: i32,
    pub drop: Option<(&'static str, f32)>,
    pub weak: Vec<(Elem, f32)>,
    pub flying: bool,
    pub boss: bool,
}

/// Colour tints for returning enemies.
pub const TINT_EMBER: [f32; 3] = [1.0, 0.62, 0.42];
pub const TINT_ASH: [f32; 3] = [0.72, 0.68, 0.70];
pub const TINT_FROST: [f32; 3] = [0.70, 0.88, 1.0];
pub const TINT_ECHO: [f32; 3] = [0.72, 0.62, 1.0];

/// Enemy stats, with per-chapter reward tuning applied (see `reward_scale`).
pub fn enemy(id: &str) -> EnemyDef {
    let mut d = enemy_base(id);
    let (xs, gs) = reward_scale(id);
    d.xp = ((d.xp as f32) * xs).round() as i32;
    d.gold = ((d.gold as f32) * gs).round() as i32;
    // chapter 2-4 field monsters: a bit tougher so regular fights stay tense at the intended levels
    if !d.boss && xs < 0.95 {
        d.hp = (d.hp as f32 * 1.2) as i32;
        d.pow = (d.pow as f32 * 1.15) as i32;
        d.mag = (d.mag as f32 * 1.15) as i32;
    }
    d
}

/// XP / gold multipliers per chapter, tuned with the `--playtest` bot so a player who fights what
/// they meet lands near the designed levels (Ch2 ends ~L18, Ch3 ~L25, Ch4 ~L32) and Chapter 1
/// money covers Old Mere's gear.
fn reward_scale(id: &str) -> (f32, f32) {
    const CH1: &[&str] = &["gullhawk", "tidejelly", "shellback", "mossback", "thornling", "acolyte", "wisp", "reefcrab", "spineel", "coralgolem"];
    const CH2: &[&str] = &["cinderling", "ashhound", "magmaslug", "obsidian_golem", "forge_imp", "scorchwing", "ember_wisp", "ash_acolyte", "cinderjaw", "pyraxis_body", "pyraxis_vent", "glass_matriarch"];
    const CH3: &[&str] = &["frostfang", "rimewisp", "icebeetle", "clock_sentry", "snowwraith", "glacier_golem", "frost_crab", "frozen_imp", "rime_acolyte", "frostwarden", "rime_colossus", "colossus_arm", "lamp_specter"];
    if CH1.contains(&id) {
        (1.35, 1.6)
    } else if CH2.contains(&id) {
        (0.6, 1.0)
    } else if CH3.contains(&id) {
        (0.5, 0.75)
    } else if id == "hask" || id.starts_with("gorrak") {
        (1.0, 1.0)
    } else {
        (0.42, 0.65) // chapter 4
    }
}

fn enemy_base(id: &str) -> EnemyDef {
    let e = |id, name, hp, pow, def, mag, mdef, spd, xp, gold| EnemyDef {
        id,
        name,
        art: id,
        tint: None,
        hp,
        pow,
        def,
        mag,
        mdef,
        spd,
        xp,
        gold,
        drop: None,
        weak: vec![],
        flying: false,
        boss: false,
    };
    use Elem::*;
    match id {
        // ---------------------------------------------------------------- chapter 1
        "gullhawk" => EnemyDef { flying: true, weak: vec![(Spark, 1.6)], drop: Some(("tonic", 0.25)), ..e("gullhawk", "Gullhawk", 30, 8, 3, 3, 3, 12, 6, 8) },
        "tidejelly" => EnemyDef { weak: vec![(Spark, 2.0), (Tide, 0.4)], drop: Some(("clearwater", 0.3)), ..e("tidejelly", "Tidejelly", 38, 7, 5, 6, 2, 7, 7, 6) },
        "shellback" => EnemyDef { weak: vec![(Ember, 1.5), (Phys, 0.8)], drop: Some(("tonic", 0.3)), ..e("shellback", "Shellback", 46, 10, 12, 2, 3, 6, 10, 14) },
        "mossback" => EnemyDef { weak: vec![(Ember, 1.8)], drop: Some(("tonic", 0.3)), ..e("mossback", "Mossback", 82, 14, 8, 4, 4, 7, 15, 16) },
        "thornling" => EnemyDef { weak: vec![(Ember, 2.0), (Tide, 0.5)], drop: Some(("clearwater", 0.3)), ..e("thornling", "Thornling", 58, 13, 6, 6, 6, 10, 14, 12) },
        "acolyte" => EnemyDef { weak: vec![(Spark, 1.6), (Tide, 0.6)], drop: Some(("moonwater", 0.25)), ..e("acolyte", "Drowned Acolyte", 92, 15, 9, 13, 9, 10, 22, 28) },
        "wisp" => EnemyDef { flying: true, weak: vec![(Spark, 2.0), (Phys, 0.6)], drop: Some(("moonwater", 0.3)), ..e("wisp", "Lantern Wisp", 52, 8, 4, 15, 14, 13, 17, 14) },
        "reefcrab" => EnemyDef { weak: vec![(Spark, 1.6), (Tide, 0.5), (Phys, 0.85)], drop: Some(("hitonic", 0.15)), ..e("reefcrab", "Reef Crab", 128, 19, 16, 4, 6, 7, 28, 32) },
        "spineel" => EnemyDef { weak: vec![(Ember, 1.6), (Tide, 0.5)], drop: Some(("clearwater", 0.4)), ..e("spineel", "Spine Eel", 90, 18, 9, 8, 7, 13, 26, 24) },
        "coralgolem" => EnemyDef { weak: vec![(Spark, 1.5), (Tide, 0.5)], drop: Some(("hitonic", 0.2)), ..e("coralgolem", "Coral Golem", 165, 21, 15, 10, 8, 6, 36, 44) },
        "hask" => EnemyDef { boss: true, weak: vec![(Spark, 1.3), (Tide, 0.5)], drop: Some(("pendant", 1.0)), ..e("hask", "Brother Hask", 500, 17, 11, 17, 13, 11, 220, 320) },
        "gorrak_body" => EnemyDef { boss: true, weak: vec![(Spark, 1.3), (Tide, 0.3)], ..e("gorrak_body", "Gorrak", 1120, 23, 13, 19, 13, 9, 650, 700) },
        "gorrak_claw" => EnemyDef { boss: true, weak: vec![(Spark, 1.4), (Tide, 0.3)], ..e("gorrak_claw", "Gorrak's Claw", 340, 22, 17, 4, 8, 11, 90, 0) },

        // ---------------------------------------------------------------- chapter 2: Emberhold (weak to Tide)
        "cinderling" => EnemyDef { flying: true, weak: vec![(Tide, 2.0), (Ember, 0.2)], drop: Some(("tonic", 0.3)), ..e("cinderling", "Cinderling", 150, 22, 10, 24, 18, 15, 42, 30) },
        "ashhound" => EnemyDef { weak: vec![(Tide, 1.6), (Ember, 0.5)], drop: Some(("hitonic", 0.15)), ..e("ashhound", "Ash Hound", 210, 28, 14, 8, 10, 17, 46, 34) },
        "magmaslug" => EnemyDef { weak: vec![(Tide, 2.0), (Phys, 0.8), (Ember, 0.1)], drop: Some(("clearwater", 0.4)), ..e("magmaslug", "Magma Slug", 260, 24, 22, 18, 12, 7, 48, 36) },
        "obsidian_golem" => EnemyDef { weak: vec![(Spark, 1.6), (Tide, 1.4), (Phys, 0.6), (Ember, 0.2)], drop: Some(("hitonic", 0.3)), ..e("obsidian_golem", "Obsidian Golem", 380, 34, 28, 6, 14, 6, 70, 60) },
        "forge_imp" => EnemyDef { weak: vec![(Tide, 1.6), (Ember, 0.4)], drop: Some(("moonwater", 0.3)), ..e("forge_imp", "Forge Imp", 170, 22, 12, 22, 16, 18, 44, 48) },
        "scorchwing" => EnemyDef { flying: true, weak: vec![(Spark, 1.5), (Tide, 1.5), (Ember, 0.3)], drop: Some(("tonic", 0.3)), ..e("scorchwing", "Scorchwing", 180, 26, 12, 20, 14, 20, 46, 38) },
        "ember_wisp" => EnemyDef { art: "wisp", tint: Some(TINT_EMBER), flying: true, weak: vec![(Tide, 2.0), (Phys, 0.6)], drop: Some(("moonwater", 0.3)), ..e("ember_wisp", "Ember Wisp", 160, 16, 10, 26, 22, 16, 44, 30) },
        "ash_acolyte" => EnemyDef { art: "acolyte", tint: Some(TINT_ASH), weak: vec![(Spark, 1.6), (Tide, 1.2)], drop: Some(("hitonic", 0.25)), ..e("ash_acolyte", "Hollow Acolyte", 240, 26, 16, 26, 18, 14, 58, 60) },
        "cinderjaw" => EnemyDef { boss: true, weak: vec![(Tide, 1.5), (Ember, 0.2)], drop: Some(("forgering", 1.0)), ..e("cinderjaw", "Cinderjaw", 1500, 32, 18, 26, 16, 16, 480, 600) },
        "pyraxis_body" => EnemyDef { boss: true, weak: vec![(Tide, 1.4), (Ember, 0.0)], drop: Some(("embercharm", 1.0)), ..e("pyraxis_body", "Pyraxis", 3400, 36, 20, 32, 18, 10, 1300, 1500) },
        "pyraxis_vent" => EnemyDef { boss: true, weak: vec![(Tide, 2.0), (Ember, 0.0)], ..e("pyraxis_vent", "Magma Vent", 520, 26, 18, 26, 12, 12, 120, 0) },

        // ---------------------------------------------------------------- chapter 3: Rimehaven (weak to Ember)
        "frostfang" => EnemyDef { weak: vec![(Ember, 1.8), (Tide, 0.5)], drop: Some(("hitonic", 0.25)), ..e("frostfang", "Frostfang", 330, 40, 20, 10, 14, 20, 62, 40) },
        "rimewisp" => EnemyDef { flying: true, weak: vec![(Ember, 2.0), (Phys, 0.6), (Tide, 0.5)], drop: Some(("moonwater", 0.4)), ..e("rimewisp", "Rime Wisp", 260, 20, 14, 38, 30, 18, 60, 44) },
        "icebeetle" => EnemyDef { weak: vec![(Ember, 1.6), (Spark, 1.4), (Phys, 0.6)], drop: Some(("megatonic", 0.1)), ..e("icebeetle", "Ice Beetle", 420, 42, 36, 10, 16, 8, 66, 52) },
        "clock_sentry" => EnemyDef { weak: vec![(Spark, 2.0), (Tide, 1.3)], drop: Some(("tidewater", 0.15)), ..e("clock_sentry", "Clockwork Sentry", 380, 44, 28, 20, 20, 14, 70, 70) },
        "snowwraith" => EnemyDef { flying: true, weak: vec![(Ember, 2.0), (Spark, 1.3), (Phys, 0.7)], drop: Some(("tidewater", 0.2)), ..e("snowwraith", "Snow Wraith", 300, 30, 18, 42, 34, 16, 68, 50) },
        "glacier_golem" => EnemyDef { weak: vec![(Ember, 1.8), (Phys, 0.7), (Tide, 0.3)], drop: Some(("megatonic", 0.2)), ..e("glacier_golem", "Glacier Golem", 620, 50, 34, 20, 24, 7, 95, 90) },
        "frost_crab" => EnemyDef { art: "reefcrab", tint: Some(TINT_FROST), weak: vec![(Ember, 1.7), (Tide, 0.4)], drop: Some(("hitonic", 0.3)), ..e("frost_crab", "Rime Crab", 400, 44, 32, 10, 18, 9, 64, 50) },
        "frozen_imp" => EnemyDef { art: "forge_imp", tint: Some(TINT_FROST), weak: vec![(Ember, 1.8)], drop: Some(("tidewater", 0.15)), ..e("frozen_imp", "Rime Imp", 300, 34, 18, 34, 22, 20, 60, 70) },
        "rime_acolyte" => EnemyDef { art: "acolyte", tint: Some(TINT_FROST), weak: vec![(Spark, 1.5), (Ember, 1.4)], drop: Some(("tidewater", 0.2)), ..e("rime_acolyte", "Choir Acolyte", 360, 36, 22, 40, 28, 15, 72, 80) },
        "frostwarden" => EnemyDef { art: "glacier_golem", tint: Some([0.85, 0.95, 1.0]), boss: true, weak: vec![(Ember, 1.6), (Phys, 0.8)], drop: Some(("frostring", 1.0)), ..e("frostwarden", "Old Frostwarden", 2800, 52, 32, 30, 26, 10, 900, 900) },
        "rime_colossus" => EnemyDef { boss: true, weak: vec![(Spark, 1.5), (Ember, 1.4), (Tide, 0.4)], drop: Some(("speedgear", 1.0)), ..e("rime_colossus", "Rime Colossus", 6200, 54, 30, 42, 26, 9, 2200, 2000) },
        "colossus_arm" => EnemyDef { boss: true, weak: vec![(Spark, 1.6), (Ember, 1.3), (Tide, 0.4)], ..e("colossus_arm", "Piston Arm", 1400, 46, 30, 20, 20, 12, 200, 0) },

        // ---------------------------------------------------------------- chapter 4: the Hollow (weak to Spark)
        "hollow_shade" => EnemyDef { weak: vec![(Spark, 1.8), (Shade, 0.0)], drop: Some(("tidewater", 0.25)), ..e("hollow_shade", "Hollow Shade", 520, 58, 30, 50, 30, 20, 95, 80) },
        "echo_knight" => EnemyDef { weak: vec![(Tide, 1.5), (Spark, 1.3), (Phys, 0.7)], drop: Some(("megatonic", 0.25)), ..e("echo_knight", "Echo Knight", 760, 66, 44, 20, 30, 13, 110, 100) },
        "voidray" => EnemyDef { flying: true, weak: vec![(Spark, 1.6), (Shade, 0.2)], drop: Some(("tidewater", 0.3)), ..e("voidray", "Voidray", 560, 50, 28, 60, 40, 22, 105, 90) },
        "time_eater" => EnemyDef { weak: vec![(Spark, 1.5), (Tide, 1.3)], drop: Some(("lifeember", 0.15)), ..e("time_eater", "Time Eater", 820, 70, 32, 40, 32, 12, 125, 110) },
        "bell_wraith" => EnemyDef { flying: true, weak: vec![(Phys, 1.4), (Spark, 1.4), (Shade, 0.5)], drop: Some(("tidewater", 0.3)), ..e("bell_wraith", "Bell Wraith", 600, 40, 30, 66, 50, 18, 115, 100) },
        "echo_golem" => EnemyDef { art: "coralgolem", tint: Some(TINT_ECHO), weak: vec![(Spark, 1.6), (Tide, 0.6)], drop: Some(("megatonic", 0.25)), ..e("echo_golem", "Echo of the Reef", 900, 68, 40, 30, 30, 9, 120, 90) },
        "echo_pyre" => EnemyDef { art: "obsidian_golem", tint: Some(TINT_ECHO), weak: vec![(Spark, 1.6), (Tide, 1.4), (Phys, 0.7)], drop: Some(("megatonic", 0.25)), ..e("echo_pyre", "Echo of the Forge", 950, 72, 44, 20, 30, 8, 125, 95) },
        "echo_frost" => EnemyDef { art: "glacier_golem", tint: Some(TINT_ECHO), weak: vec![(Spark, 1.5), (Ember, 1.5), (Phys, 0.8)], drop: Some(("megatonic", 0.25)), ..e("echo_frost", "Echo of the Ice", 1000, 74, 40, 30, 34, 8, 130, 100) },
        "echo_acolyte" => EnemyDef { art: "acolyte", tint: Some(TINT_ECHO), weak: vec![(Spark, 1.7)], drop: Some(("tidewater", 0.3)), ..e("echo_acolyte", "Echo of the Drowned", 700, 56, 30, 60, 40, 16, 110, 100) },
        "echo_hound" => EnemyDef { art: "ashhound", tint: Some(TINT_ECHO), weak: vec![(Spark, 1.6), (Tide, 1.2)], drop: Some(("megatonic", 0.2)), ..e("echo_hound", "Echo Hound", 640, 64, 30, 20, 26, 22, 105, 80) },
        "glass_matriarch" => EnemyDef { boss: true, weak: vec![(Tide, 1.5), (Spark, 1.3), (Ember, 0.2)], drop: Some(("sunstone", 1.0)), ..e("glass_matriarch", "Glass Matriarch", 2800, 36, 26, 30, 20, 14, 900, 900) },
        "lamp_specter" => EnemyDef { boss: true, flying: true, weak: vec![(Ember, 1.6), (Spark, 1.3), (Tide, 0.5)], drop: Some(("keeperlamp", 1.0)), ..e("lamp_specter", "The Last Keeper", 4400, 42, 26, 52, 40, 15, 1800, 1500) },
        "echo_gorrak_body" => EnemyDef { art: "gorrak_body", tint: Some(TINT_ECHO), boss: true, weak: vec![(Spark, 1.4), (Tide, 0.4)], drop: Some(("tidecrest", 1.0)), ..e("echo_gorrak_body", "Echo of Gorrak", 9000, 68, 38, 64, 38, 13, 5000, 5000) },
        "echo_gorrak_claw" => EnemyDef { art: "gorrak_claw", tint: Some(TINT_ECHO), boss: true, weak: vec![(Spark, 1.5), (Tide, 0.4)], ..e("echo_gorrak_claw", "Echo Claw", 1800, 62, 38, 20, 30, 15, 300, 0) },
        "vesper" => EnemyDef { boss: true, weak: vec![(Spark, 1.3), (Shade, 0.2)], ..e("vesper", "Vesper", 6800, 62, 34, 70, 44, 18, 3000, 3000) },
        "hollow_tide" => EnemyDef { boss: true, weak: vec![(Spark, 1.4), (Shade, 0.0)], ..e("hollow_tide", "The Hollow Tide", 8800, 68, 36, 74, 46, 14, 0, 0) },
        "hollow_hand" => EnemyDef { boss: true, weak: vec![(Spark, 1.6), (Shade, 0.0)], ..e("hollow_hand", "Hollow Hand", 1900, 60, 32, 40, 30, 15, 0, 0) },
        _ => e("tidejelly", "???", 10, 5, 1, 1, 1, 5, 1, 1),
    }
}

/// A formation: list of (enemy id, screen x, screen y) in the 320x180 battle view.
pub fn formation(id: &str) -> Vec<(&'static str, f32, f32)> {
    match id {
        // ---------------------------------------------------------------- chapter 1
        "gull1" => vec![("gullhawk", 214.0, 70.0)],
        "gull2" => vec![("gullhawk", 200.0, 64.0), ("gullhawk", 250.0, 100.0)],
        "jelly2" => vec![("tidejelly", 210.0, 90.0), ("tidejelly", 250.0, 120.0)],
        "shell_gull" => vec![("shellback", 220.0, 110.0), ("gullhawk", 240.0, 60.0)],
        "coast3" => vec![("tidejelly", 200.0, 80.0), ("gullhawk", 250.0, 70.0)],
        "moss2" => vec![("mossback", 210.0, 90.0), ("mossback", 255.0, 120.0)],
        "thorn3" => vec![("thornling", 200.0, 70.0), ("thornling", 240.0, 100.0), ("thornling", 205.0, 130.0)],
        "moss_thorn" => vec![("mossback", 215.0, 110.0), ("thornling", 250.0, 75.0)],
        "wisp2" => vec![("wisp", 210.0, 60.0), ("wisp", 255.0, 95.0)],
        "acolyte2" => vec![("acolyte", 210.0, 80.0), ("acolyte", 250.0, 115.0)],
        "acolyte_wisp" => vec![("acolyte", 220.0, 95.0), ("wisp", 255.0, 60.0), ("wisp", 260.0, 125.0)],
        "crab1" => vec![("reefcrab", 230.0, 100.0)],
        "crab_eel" => vec![("reefcrab", 215.0, 110.0), ("spineel", 255.0, 75.0)],
        "eel3" => vec![("spineel", 205.0, 70.0), ("spineel", 250.0, 95.0), ("spineel", 210.0, 128.0)],
        "golem" => vec![("coralgolem", 225.0, 95.0), ("wisp", 265.0, 60.0)],
        "golem2" => vec![("coralgolem", 210.0, 80.0), ("coralgolem", 255.0, 118.0)],
        "hask" => vec![("hask", 236.0, 88.0), ("acolyte", 200.0, 60.0), ("acolyte", 205.0, 125.0)],
        "gorrak" => vec![("gorrak_body", 238.0, 82.0), ("gorrak_claw", 196.0, 52.0), ("gorrak_claw", 198.0, 128.0)],

        // ---------------------------------------------------------------- chapter 2
        "cinder2" => vec![("cinderling", 210.0, 65.0), ("cinderling", 255.0, 105.0)],
        "hound2" => vec![("ashhound", 210.0, 90.0), ("ashhound", 252.0, 122.0)],
        "shore_mix" => vec![("ashhound", 220.0, 110.0), ("cinderling", 250.0, 62.0)],
        "slug_cinder" => vec![("magmaslug", 215.0, 105.0), ("cinderling", 255.0, 65.0), ("cinderling", 262.0, 128.0)],
        "imp3" => vec![("forge_imp", 205.0, 70.0), ("forge_imp", 245.0, 100.0), ("forge_imp", 210.0, 130.0)],
        "wing2" => vec![("scorchwing", 215.0, 60.0), ("scorchwing", 255.0, 100.0)],
        "waste_mix" => vec![("ashhound", 210.0, 110.0), ("scorchwing", 240.0, 58.0), ("ember_wisp", 262.0, 118.0)],
        "acolyte_hound" => vec![("ash_acolyte", 220.0, 95.0), ("ashhound", 255.0, 125.0), ("ember_wisp", 255.0, 60.0)],
        "golem_slug" => vec![("obsidian_golem", 225.0, 95.0), ("magmaslug", 262.0, 125.0)],
        "obsidian2" => vec![("obsidian_golem", 210.0, 80.0), ("obsidian_golem", 255.0, 118.0)],
        "depths_mix" => vec![("forge_imp", 205.0, 68.0), ("obsidian_golem", 240.0, 100.0), ("scorchwing", 268.0, 58.0)],
        "acolyte2b" => vec![("ash_acolyte", 210.0, 78.0), ("ash_acolyte", 250.0, 115.0)],
        "cinderjaw" => vec![("cinderjaw", 236.0, 96.0), ("ashhound", 200.0, 62.0), ("ashhound", 205.0, 128.0)],
        "pyraxis" => vec![("pyraxis_body", 240.0, 80.0), ("pyraxis_vent", 196.0, 58.0), ("pyraxis_vent", 198.0, 128.0)],

        // ---------------------------------------------------------------- chapter 3
        "fang2" => vec![("frostfang", 210.0, 88.0), ("frostfang", 254.0, 120.0)],
        "rime2" => vec![("rimewisp", 212.0, 62.0), ("rimewisp", 256.0, 102.0)],
        "bay_mix" => vec![("frostfang", 218.0, 108.0), ("rimewisp", 252.0, 60.0), ("frost_crab", 262.0, 125.0)],
        "beetle2" => vec![("icebeetle", 212.0, 90.0), ("icebeetle", 256.0, 122.0)],
        "pass_mix" => vec![("frostfang", 205.0, 70.0), ("snowwraith", 245.0, 58.0), ("icebeetle", 230.0, 118.0)],
        "wraith2" => vec![("snowwraith", 212.0, 62.0), ("snowwraith", 258.0, 104.0)],
        "imp_fang" => vec![("frozen_imp", 210.0, 70.0), ("frozen_imp", 214.0, 128.0), ("frostfang", 252.0, 100.0)],
        "golem_ice" => vec![("glacier_golem", 228.0, 96.0), ("rimewisp", 266.0, 58.0)],
        "sentry3" => vec![("clock_sentry", 205.0, 70.0), ("clock_sentry", 248.0, 100.0), ("clock_sentry", 210.0, 130.0)],
        "vault_mix" => vec![("clock_sentry", 210.0, 90.0), ("rime_acolyte", 250.0, 70.0), ("icebeetle", 255.0, 125.0)],
        "choir2" => vec![("rime_acolyte", 212.0, 80.0), ("rime_acolyte", 252.0, 116.0), ("snowwraith", 262.0, 56.0)],
        "golem2b" => vec![("glacier_golem", 212.0, 80.0), ("glacier_golem", 258.0, 120.0)],
        "frostwarden" => vec![("frostwarden", 236.0, 92.0), ("frostfang", 198.0, 62.0), ("frostfang", 202.0, 128.0)],
        "colossus" => vec![("rime_colossus", 242.0, 84.0), ("colossus_arm", 194.0, 56.0), ("colossus_arm", 196.0, 128.0)],

        // ---------------------------------------------------------------- chapter 4
        "shade2" => vec![("hollow_shade", 212.0, 88.0), ("hollow_shade", 256.0, 120.0)],
        "ray2" => vec![("voidray", 212.0, 62.0), ("voidray", 258.0, 104.0)],
        "shore_hollow" => vec![("hollow_shade", 212.0, 104.0), ("voidray", 250.0, 60.0), ("echo_hound", 262.0, 126.0)],
        "echo_reef" => vec![("echo_golem", 222.0, 96.0), ("echo_acolyte", 262.0, 62.0), ("echo_acolyte", 266.0, 128.0)],
        "echo_forge" => vec![("echo_pyre", 226.0, 98.0), ("echo_hound", 262.0, 126.0), ("echo_hound", 258.0, 64.0)],
        "echo_ice" => vec![("echo_frost", 226.0, 98.0), ("bell_wraith", 262.0, 60.0)],
        "knight2" => vec![("echo_knight", 212.0, 86.0), ("echo_knight", 256.0, 120.0)],
        "eater_mix" => vec![("time_eater", 228.0, 100.0), ("hollow_shade", 262.0, 64.0)],
        "wraith_ray" => vec![("bell_wraith", 212.0, 62.0), ("voidray", 254.0, 98.0), ("bell_wraith", 214.0, 130.0)],
        "spire_mix" => vec![("echo_knight", 210.0, 100.0), ("time_eater", 252.0, 76.0), ("bell_wraith", 262.0, 128.0)],
        "eater2" => vec![("time_eater", 212.0, 86.0), ("time_eater", 256.0, 120.0)],
        "vesper" => vec![("vesper", 240.0, 92.0)],
        "matriarch" => vec![("glass_matriarch", 238.0, 98.0), ("ember_wisp", 200.0, 60.0), ("ember_wisp", 204.0, 128.0)],
        "specter" => vec![("lamp_specter", 238.0, 90.0), ("rimewisp", 200.0, 58.0), ("rimewisp", 204.0, 126.0)],
        "echo_gorrak" => vec![("echo_gorrak_body", 238.0, 82.0), ("echo_gorrak_claw", 196.0, 52.0), ("echo_gorrak_claw", 198.0, 128.0)],
        "hollow_tide" => vec![("hollow_tide", 242.0, 82.0), ("hollow_hand", 194.0, 54.0), ("hollow_hand", 196.0, 130.0)],
        _ => vec![("tidejelly", 220.0, 90.0)],
    }
}

/// Battle music for special formations (default: "battle", or "boss" for boss fights).
pub fn formation_music(id: &str) -> Option<&'static str> {
    match id {
        "vesper" => Some("vesper"),
        "hollow_tide" => Some("final_boss"),
        _ => None,
    }
}

pub fn shop(id: &str) -> Vec<&'static str> {
    match id {
        "saltmere_items" => vec!["tonic", "moonwater", "clearwater", "salt"],
        "saltmere_gear" => vec!["irongaff", "coat", "shell"],
        "oldmere_items" => vec!["tonic", "hitonic", "moonwater", "clearwater", "salt", "tidecake"],
        "oldmere_gear" => vec!["coralpike", "harpoongun", "coralrod", "sharkmail", "band"],
        "kelp_trader" => vec!["tonic", "hitonic", "moonwater", "salt", "coralpike", "harpoongun", "coralrod", "sharkmail"],
        "ember_items" => vec!["hitonic", "moonwater", "clearwater", "salt", "tidecake", "tidewater"],
        "ember_gear" => vec!["obsidianhook", "emberrepeater", "emberrod", "slagplate", "emberrobe", "embercharm", "pendant"],
        "rime_items" => vec!["hitonic", "megatonic", "tidewater", "salt", "lifeember", "tidecake", "feastcake"],
        "rime_gear" => vec!["frostbrand", "arcrifle", "aurorastaff", "furmail", "rimecoat", "frostring", "forgering"],
        "echo_items" => vec!["megatonic", "tidewater", "lifeember", "feastcake", "dawndew"],
        "echo_gear" => vec!["dawnweave", "frostring", "speedgear", "embercharm"],
        _ => vec!["tonic"],
    }
}
