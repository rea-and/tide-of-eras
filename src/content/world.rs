//! Map definitions: layout (from maps_gen.rs) plus NPCs, warps, chests, encounters, events.
use crate::art::tiles::Theme;

#[derive(Clone, Debug)]
pub struct Warp {
    pub x: i32,
    pub y: i32,
    pub to: &'static str,
    pub tx: i32,
    pub ty: i32,
    pub dir: usize,
    /// flag required; if missing, `deny` script runs instead
    pub need: Option<&'static str>,
    pub deny: &'static str,
}

#[derive(Clone, Debug)]
pub struct NpcDef {
    pub id: &'static str,
    pub look: &'static str,
    pub x: i32,
    pub y: i32,
    pub dir: usize,
    pub wander: bool,
    pub script: &'static str,
    pub show_if: Option<&'static str>,
    pub hide_if: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct ChestDef {
    pub id: &'static str,
    pub x: i32,
    pub y: i32,
    pub item: &'static str, // "gold" for money
    pub n: i32,
}

#[derive(Clone, Debug)]
pub struct EncounterDef {
    pub x: i32,
    pub y: i32,
    pub formation: &'static str,
}

#[derive(Clone, Debug)]
pub struct Trigger {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub script: &'static str,
}

#[derive(Clone, Debug)]
pub struct PropDef {
    pub id: &'static str,
    pub kind: &'static str,
    /// pixel position (bottom-centre anchor)
    pub px: f32,
    pub py: f32,
    pub show_if: Option<&'static str>,
    pub hide_if: Option<&'static str>,
    pub solid: bool,
}

pub struct MapDef {
    pub id: &'static str,
    pub title: &'static str,
    pub theme: Theme,
    pub music: &'static str,
    pub warps: Vec<Warp>,
    pub npcs: Vec<NpcDef>,
    pub chests: Vec<ChestDef>,
    pub encounters: Vec<EncounterDef>,
    pub triggers: Vec<Trigger>,
    pub inspects: Vec<(i32, i32, &'static str)>,
    pub saves: Vec<(i32, i32)>,
    pub props: Vec<PropDef>,
    pub on_enter: &'static str,
    /// tiles changed when a flag is set
    pub mods: Vec<(&'static str, i32, i32, char)>,
    pub tint: bool,
}

fn w(x: i32, y: i32, to: &'static str, tx: i32, ty: i32, dir: usize) -> Warp {
    Warp { x, y, to, tx, ty, dir, need: None, deny: "" }
}
fn wn(x: i32, y: i32, to: &'static str, tx: i32, ty: i32, dir: usize, need: &'static str, deny: &'static str) -> Warp {
    Warp { x, y, to, tx, ty, dir, need: Some(need), deny }
}
fn npc(id: &'static str, look: &'static str, x: i32, y: i32, dir: usize, script: &'static str) -> NpcDef {
    NpcDef { id, look, x, y, dir, wander: false, script, show_if: None, hide_if: None }
}
fn wander(mut n: NpcDef) -> NpcDef {
    n.wander = true;
    n
}
fn hide_if(mut n: NpcDef, f: &'static str) -> NpcDef {
    n.hide_if = Some(f);
    n
}
fn show_if(mut n: NpcDef, f: &'static str) -> NpcDef {
    n.show_if = Some(f);
    n
}
fn chest(id: &'static str, x: i32, y: i32, item: &'static str, n: i32) -> ChestDef {
    ChestDef { id, x, y, item, n }
}
fn enc(x: i32, y: i32, formation: &'static str) -> EncounterDef {
    EncounterDef { x, y, formation }
}
fn trig(x: i32, y: i32, w: i32, h: i32, script: &'static str) -> Trigger {
    Trigger { x, y, w, h, script }
}
fn prop(id: &'static str, kind: &'static str, px: f32, py: f32, solid: bool) -> PropDef {
    PropDef { id, kind, px, py, show_if: None, hide_if: None, solid }
}

pub fn map_title(id: &str) -> &'static str {
    match id {
        "lighthouse_in" => "Saltmere Light",
        "lighthouse_out" => "Saltmere Light",
        "cliff_path" => "Cliff Road",
        "saltmere" => "Saltmere",
        "saltmere_inn" => "Gull & Anchor Inn",
        "tide_shrine" => "Tidecaller Shrine",
        "overworld_past" => "Coast of Mere",
        "old_mere" => "Old Mere",
        "oldmere_house" => "Elder's House",
        "kelpwood" => "Kelpwood",
        "reef_caves_1" => "Reef Caves",
        "reef_caves_2" => "Drowned Chapel",
        "bell_sanctum" => "Bell Sanctum",
        "ruin_docks" => "Saltmere?",
        "ember_shore" => "Emberhold Shore",
        "cinderfall" => "Cinderfall",
        "cinderfall_hall" => "Forge Hall",
        "ashen_wastes" => "Ashen Wastes",
        "forge_depths" => "Forge Depths",
        "ember_crucible" => "The Crucible",
        "frozen_bay" => "Frozen Bay",
        "rimehaven" => "Rimehaven",
        "rimehaven_lab" => "Marrow Workshop",
        "glacier_pass" => "Glacier Pass",
        "clockwork_vault" => "Clockwork Vault",
        "frost_belfry" => "Frost Belfry",
        "hollow_shore" => "Hollow Shore",
        "echo_halls" => "Echo Halls",
        "hollow_spire" => "Hollow Spire",
        "dawn_bell" => "The Dawn Bell",
        "emberhold_isle" => "Emberhold",
        "frost_coast" => "The Frozen Coast",
        "hollow_sea" => "The Hollow Sea",
        "glass_grotto" => "Glass Grotto",
        "frozen_lighthouse" => "Saltmere Light (frozen)",
        "memory_garden" => "Memory Garden",
        _ => "???",
    }
}

fn base(id: &'static str, theme: Theme, music: &'static str) -> MapDef {
    MapDef {
        id,
        title: map_title(id),
        theme,
        music,
        warps: vec![],
        npcs: vec![],
        chests: vec![],
        encounters: vec![],
        triggers: vec![],
        inspects: vec![],
        saves: vec![],
        props: vec![],
        on_enter: "",
        mods: vec![],
        tint: false,
    }
}

pub fn map_def(id: &str) -> MapDef {
    match id {
        "lighthouse_in" => MapDef {
            warps: vec![w(6, 8, "lighthouse_out", 11, 9, 0), w(7, 8, "lighthouse_out", 11, 9, 0)],
            npcs: vec![npc("odile", "odile", 8, 4, 2, "odile")],
            inspects: vec![(1, 2, "logbook"), (2, 2, "logbook"), (7, 2, "lamp_stairs"), (12, 2, "bed"), (12, 3, "bed"), (12, 5, "crate"), (1, 5, "barrel")],
            saves: vec![(2, 7)],
            on_enter: "lh_in_enter",
            ..base("lighthouse_in", Theme::Interior, "lighthouse")
        },
        "lighthouse_out" => MapDef {
            warps: {
                let mut v = vec![w(11, 8, "lighthouse_in", 6, 7, 1)];
                for x in 9..=13 {
                    v.push(w(x, 17, "cliff_path", 8, 1, 0));
                }
                v
            },
            inspects: vec![(13, 10, "sign_lighthouse")],
            npcs: vec![show_if(npc("odile_end", "odile", 11, 9, 0, "odile_end"), "finale")],
            on_enter: "lh_out_enter",
            ..base("lighthouse_out", Theme::Present, "lighthouse")
        },
        "cliff_path" => MapDef {
            warps: {
                let mut v = vec![];
                for x in 5..=11 {
                    v.push(w(x, 0, "lighthouse_out", 11, 16, 1));
                }
                v.push(w(39, 9, "saltmere", 1, 13, 3));
                v.push(w(39, 10, "saltmere", 1, 14, 3));
                v
            },
            encounters: vec![enc(13, 3, "gull1"), enc(22, 5, "jelly2"), enc(24, 9, "shell_gull"), enc(33, 6, "gull2"), enc(16, 11, "coast3")],
            chests: vec![chest("cliff1", 2, 4, "tonic", 2), chest("cliff2", 24, 11, "gold", 40)],
            on_enter: "cliff_enter",
            ..base("cliff_path", Theme::Present, "field")
        },
        "saltmere" => MapDef {
            warps: vec![w(0, 13, "cliff_path", 38, 9, 2), w(0, 14, "cliff_path", 38, 10, 2), w(7, 6, "saltmere_inn", 6, 7, 1)],
            npcs: vec![
                hide_if(npc("izzy", "izzy", 39, 13, 2, "izzy_town"), "bell_raised"),
                hide_if(npc("mayor", "mayor", 36, 13, 0, "mayor"), "bell_raised"),
                npc("salvager", "salvager", 37, 14, 1, "salvager"),
                npc("merchant", "merchant", 10, 9, 0, "shop_saltmere_items"),
                npc("merchant2", "merchant2", 21, 9, 0, "shop_saltmere_gear"),
                wander(npc("kid", "kid", 14, 11, 0, "kid")),
                wander(npc("kid2", "kid2", 19, 16, 0, "kid2")),
                npc("woman", "woman", 28, 11, 2, "woman"),
                npc("oldman", "oldman", 12, 6, 0, "oldman"),
                npc("guard", "guard", 30, 12, 0, "guard"),
                npc("sailor", "sailor", 34, 17, 3, "sailor"),
                npc("fisher", "fisher", 35, 20, 0, "fisher"),
                npc("villager", "villager", 33, 13, 3, "crowd1"),
                npc("villager2", "villager2", 35, 15, 1, "crowd2"),
            ],
            props: vec![prop("winch", "winch", 38.5 * 16.0, 13.0 * 16.0, true), {
                let mut p = prop("bell", "bell", 41.5 * 16.0, 15.5 * 16.0, false);
                p.show_if = Some("raising");
                p
            }],
            inspects: vec![(25, 5, "door_locked"), (6, 20, "salvage_door"), (25, 21, "door_locked"), (14, 9, "well")],
            saves: vec![(16, 15)],
            on_enter: "saltmere_enter",
            ..base("saltmere", Theme::Present, "saltmere")
        },
        "saltmere_inn" => MapDef {
            warps: vec![w(6, 8, "saltmere", 7, 7, 0), w(7, 8, "saltmere", 7, 7, 0)],
            npcs: vec![npc("innkeep", "innkeep", 3, 2, 0, "inn_saltmere"), npc("sailor2", "sailor2", 4, 5, 2, "sailor2"), npc("patron", "villager", 10, 6, 1, "patron")],
            ..base("saltmere_inn", Theme::Interior, "saltmere")
        },
        "tide_shrine" => MapDef {
            warps: vec![w(10, 15, "overworld_past", 9, 4, 0), w(11, 15, "overworld_past", 9, 4, 0)],
            npcs: vec![hide_if(npc("sela", "sela", 10, 5, 1, "sela_shrine"), "sela_joined")],
            saves: vec![(14, 11)],
            on_enter: "shrine_enter",
            ..base("tide_shrine", Theme::Shrine, "past")
        },
        "overworld_past" => MapDef {
            warps: vec![
                w(9, 3, "tide_shrine", 10, 13, 1),
                w(12, 18, "old_mere", 17, 1, 0),
                wn(27, 13, "kelpwood", 1, 14, 3, "heard_of_caves", "kelp_deny"),
                wn(39, 24, "reef_caves_1", 1, 14, 3, "kelpwood_done", "caves_deny"),
            ],
            props: vec![
                prop("ow_shrine", "ow_shrine", 9.5 * 16.0, 3.5 * 16.0, false),
                prop("ow_village", "ow_village", 12.5 * 16.0, 18.9 * 16.0, false),
                prop("ow_cave", "ow_cave", 40.5 * 16.0, 24.9 * 16.0, false),
                prop("ow_maw", "ow_maw", 44.5 * 16.0, 30.9 * 16.0, false),
            ],
            ..base("overworld_past", Theme::Overworld, "past")
        },
        "old_mere" => MapDef {
            warps: vec![w(17, 0, "overworld_past", 12, 17, 1), w(18, 0, "overworld_past", 12, 17, 1), w(6, 6, "oldmere_house", 5, 7, 1)],
            npcs: vec![
                npc("om_fisher", "fisher_past", 14, 18, 0, "om_fisher"),
                npc("om_villager", "villager_past", 8, 9, 3, "om_villager"),
                npc("om_villager2", "villager2_past", 25, 7, 0, "om_villager2"),
                wander(npc("om_kid", "kid_past", 20, 12, 0, "om_kid")),
                npc("om_priestess", "priestess", 21, 15, 2, "om_priestess"),
                npc("om_merchant", "merchant_past", 13, 7, 0, "shop_oldmere_items"),
                npc("om_merchant2", "merchant_past", 22, 7, 0, "shop_oldmere_gear"),
                npc("om_oldman", "villager_past", 31, 18, 2, "om_oldman"),
            ],
            inspects: vec![(26, 5, "hut_door"), (5, 15, "hut_door"), (28, 15, "hut_door"), (20, 14, "well_past")],
            saves: vec![(19, 11)],
            on_enter: "oldmere_enter",
            ..base("old_mere", Theme::Past, "past")
        },
        "oldmere_house" => MapDef {
            warps: vec![w(5, 8, "old_mere", 6, 7, 0), w(6, 8, "old_mere", 6, 7, 0)],
            npcs: vec![npc("elder", "thessaly", 7, 3, 0, "elder")],
            inspects: vec![(3, 1, "elder_books"), (4, 1, "elder_books")],
            ..base("oldmere_house", Theme::Interior, "past")
        },
        "kelpwood" => MapDef {
            warps: vec![
                w(0, 13, "overworld_past", 25, 13, 2),
                w(0, 14, "overworld_past", 25, 13, 2),
                w(0, 15, "overworld_past", 25, 13, 2),
                w(49, 15, "reef_caves_1", 1, 14, 3),
                w(49, 16, "reef_caves_1", 1, 14, 3),
                w(49, 17, "reef_caves_1", 1, 15, 3),
            ],
            encounters: vec![
                enc(8, 10, "moss2"),
                enc(14, 6, "thorn3"),
                enc(18, 14, "wisp2"),
                enc(23, 20, "moss_thorn"),
                enc(28, 13, "acolyte2"),
                enc(34, 8, "wisp2"),
                enc(38, 19, "acolyte_wisp"),
                enc(44, 20, "thorn3"),
            ],
            chests: vec![chest("kelp1", 13, 24, "band", 1), chest("kelp2", 33, 3, "hitonic", 2), chest("kelp3", 47, 16, "moonwater", 2), chest("kelp4", 2, 15, "tonic", 3), chest("kelp5", 7, 9, "gold", 300)],
            npcs: vec![npc("kelp_trader", "merchant_past", 43, 16, 0, "shop_kelp_trader")],
            triggers: vec![trig(17, 8, 3, 2, "wrench")],
            props: vec![{
                let mut p = prop("wrench", "wrench", 18.5 * 16.0, 9.0 * 16.0, false);
                p.hide_if = Some("found_wrench");
                p
            }],
            saves: vec![(46, 15)],
            on_enter: "kelp_enter",
            ..base("kelpwood", Theme::Kelp, "kelpwood")
        },
        "reef_caves_1" => MapDef {
            warps: vec![w(0, 14, "kelpwood", 48, 16, 2), w(0, 15, "kelpwood", 48, 16, 2), w(45, 8, "reef_caves_2", 12, 16, 1), w(45, 9, "reef_caves_2", 12, 16, 1)],
            encounters: vec![enc(9, 14, "crab1"), enc(12, 4, "eel3"), enc(22, 9, "crab_eel"), enc(22, 18, "golem"), enc(33, 22, "eel3"), enc(39, 10, "golem2")],
            chests: vec![chest("reef1", 3, 12, "hitonic", 1), chest("reef2", 13, 3, "sharkmail", 1), chest("reef3", 28, 6, "gold", 200), chest("reef4", 42, 6, "moonwater", 2)],
            saves: vec![(43, 9)],
            on_enter: "caves_enter",
            ..base("reef_caves_1", Theme::Cave, "caves")
        },
        "reef_caves_2" => MapDef {
            warps: vec![
                w(11, 17, "reef_caves_1", 44, 9, 2),
                w(12, 17, "reef_caves_1", 44, 9, 2),
                w(13, 17, "reef_caves_1", 44, 9, 2),
                w(14, 17, "reef_caves_1", 44, 9, 2),
                w(25, 9, "bell_sanctum", 14, 23, 1),
                w(25, 10, "bell_sanctum", 15, 23, 1),
            ],
            npcs: vec![
                hide_if(npc("izzy", "izzy", 14, 5, 0, "izzy_tied"), "hask_defeated"),
                hide_if(npc("hask", "hask_npc", 12, 7, 0, ""), "hask_defeated"),
                hide_if(npc("acolyte1", "acolyte_npc", 10, 8, 0, ""), "hask_defeated"),
                hide_if(npc("acolyte2", "acolyte_npc", 15, 8, 0, ""), "hask_defeated"),
            ],
            triggers: vec![trig(6, 10, 15, 3, "hask_scene")],
            mods: vec![
                ("hask_defeated", 20, 9, 'c'),
                ("hask_defeated", 21, 9, 'c'),
                ("hask_defeated", 22, 9, 'c'),
                ("hask_defeated", 23, 9, 'c'),
                ("hask_defeated", 24, 9, 'c'),
                ("hask_defeated", 25, 9, 'c'),
                ("hask_defeated", 20, 10, 'c'),
                ("hask_defeated", 21, 10, 'c'),
                ("hask_defeated", 22, 10, 'c'),
                ("hask_defeated", 23, 10, 'c'),
                ("hask_defeated", 24, 10, 'c'),
                ("hask_defeated", 25, 10, 'c'),
            ],
            on_enter: "chapel_enter",
            ..base("reef_caves_2", Theme::Cave, "rift")
        },
        "bell_sanctum" => MapDef {
            warps: vec![
                w(13, 25, "reef_caves_2", 24, 9, 2),
                w(14, 25, "reef_caves_2", 24, 9, 2),
                w(15, 25, "reef_caves_2", 24, 10, 2),
                w(16, 25, "reef_caves_2", 24, 10, 2),
            ],
            npcs: vec![
                npc("orin", "orin", 4, 20, 3, "orin"),
                hide_if(npc("hask", "hask_npc", 15, 9, 1, ""), "gorrak_defeated"),
            ],
            encounters: vec![enc(8, 16, "acolyte2"), enc(20, 16, "golem"), enc(4, 10, "acolyte_wisp")],
            triggers: vec![trig(8, 10, 14, 4, "gorrak_scene")],
            props: vec![prop("bellframe", "bellframe", 15.0 * 16.0, 7.6 * 16.0, false), prop("bell", "bell", 15.0 * 16.0, 7.0 * 16.0, false)],
            saves: vec![(25, 20)],
            on_enter: "sanctum_enter",
            ..base("bell_sanctum", Theme::Shrine, "shrine")
        },
        "ruin_docks" => MapDef { on_enter: "ruin_enter", tint: true, ..base("ruin_docks", Theme::Present, "rift") },

        // ================================================================ WORLD MAPS
        "emberhold_isle" => MapDef {
            warps: vec![
                w(8, 22, "ember_shore", 34, 9, 2),
                w(14, 14, "cinderfall", 1, 14, 3),
                wn(24, 17, "ashen_wastes", 19, 27, 1, "kael_quest", "cinder_deny"),
                wn(31, 23, "glass_grotto", 1, 12, 3, "grotto_quest", "grotto_deny"),
            ],
            encounters: vec![enc(18, 20, "hound2"), enc(28, 18, "wing2"), enc(10, 12, "cinder2")],
            props: vec![
                prop("ow1", "ow_beach", 8.5 * 16.0, 22.9 * 16.0, false),
                prop("ow2", "ow_forge_village", 14.5 * 16.0, 14.9 * 16.0, false),
                prop("ow3", "ow_volcano", 20.5 * 16.0, 7.9 * 16.0, false),
                prop("ow4", "ow_wastes", 24.5 * 16.0, 17.9 * 16.0, false),
                prop("ow5", "ow_grotto", 31.5 * 16.0, 23.9 * 16.0, false),
            ],
            on_enter: "isle_enter",
            ..base("emberhold_isle", Theme::EmberWorld, "ember_field")
        },
        "frost_coast" => MapDef {
            warps: vec![
                w(10, 20, "frozen_bay", 38, 4, 2),
                w(20, 12, "rimehaven", 1, 14, 3),
                wn(33, 9, "glacier_pass", 1, 15, 3, "ilse_quest", "rime_deny"),
            ],
            encounters: vec![enc(15, 17, "fang2"), enc(28, 13, "rime2"), enc(6, 10, "pass_mix")],
            props: vec![
                prop("ow1", "ow_frozen_bay", 10.5 * 16.0, 20.9 * 16.0, false),
                prop("ow2", "ow_ice_city", 20.5 * 16.0, 12.9 * 16.0, false),
                prop("ow3", "ow_glacier", 33.5 * 16.0, 9.9 * 16.0, false),
            ],
            on_enter: "coast_enter",
            ..base("frost_coast", Theme::FrostWorld, "frost_field")
        },
        "hollow_sea" => MapDef {
            warps: vec![w(8, 20, "hollow_shore", 37, 7, 2), w(27, 11, "echo_halls", 26, 27, 1), w(36, 22, "memory_garden", 1, 15, 3)],
            encounters: vec![enc(16, 15, "shade2"), enc(30, 18, "ray2"), enc(22, 9, "wraith_ray")],
            props: vec![
                prop("ow1", "ow_hollow_shore", 8.5 * 16.0, 20.9 * 16.0, false),
                prop("ow2", "ow_echo_halls", 27.5 * 16.0, 11.9 * 16.0, false),
                prop("ow3", "ow_spire", 24.5 * 16.0, 4.9 * 16.0, false),
                prop("ow4", "ow_garden", 36.5 * 16.0, 22.9 * 16.0, false),
            ],
            on_enter: "sea_enter",
            ..base("hollow_sea", Theme::HollowWorld, "hollow")
        },
        // ================================================================ OPTIONAL DUNGEONS
        "glass_grotto" => MapDef {
            warps: vec![w(0, 12, "emberhold_isle", 30, 23, 2), w(0, 13, "emberhold_isle", 30, 23, 2)],
            npcs: vec![hide_if(npc("sigrun_cave", "sigrun", 37, 15, 2, ""), "sigrun_saved")],
            encounters: vec![enc(11, 13, "imp3"), enc(12, 5, "golem_slug"), enc(21, 6, "obsidian2"), enc(24, 19, "slug_cinder"), enc(28, 11, "depths_mix")],
            chests: vec![chest("grotto1", 10, 3, "glassedge", 1), chest("grotto2", 3, 10, "hitonic", 3), chest("grotto3", 25, 20, "gold", 800), chest("grotto4", 36, 11, "tidewater", 2)],
            triggers: vec![trig(33, 12, 1, 4, "matriarch_scene")],
            props: vec![{
                let mut p = prop("matriarch", "mon:glass_matriarch", 36.5 * 16.0, 13.9 * 16.0, true);
                p.hide_if = Some("matriarch_defeated");
                p
            }],
            saves: vec![(29, 16)],
            on_enter: "grotto_enter",
            ..base("glass_grotto", Theme::EmberCave, "ember_cave")
        },
        "frozen_lighthouse" => MapDef {
            warps: vec![w(9, 33, "frozen_bay", 5, 9, 0), w(10, 33, "frozen_bay", 5, 9, 0)],
            encounters: vec![enc(16, 28, "rime2"), enc(4, 22, "wraith2"), enc(16, 16, "choir2"), enc(4, 11, "golem_ice")],
            chests: vec![chest("lhouse1", 7, 28, "megatonic", 2), chest("lhouse2", 12, 22, "lifeember", 1), chest("lhouse3", 6, 16, "tidewater", 2)],
            triggers: vec![trig(8, 8, 3, 1, "specter_scene")],
            props: vec![
                prop("great_lamp", "great_lamp", 9.5 * 16.0, 4.6 * 16.0, true),
                {
                    let mut p = prop("specter", "mon:lamp_specter", 11.5 * 16.0, 6.6 * 16.0, false);
                    p.hide_if = Some("specter_defeated");
                    p
                },
            ],
            saves: vec![(14, 19)],
            on_enter: "lighthouse_enter",
            ..base("frozen_lighthouse", Theme::FrostCave, "frost_cave")
        },
        "memory_garden" => MapDef {
            warps: vec![w(0, 15, "hollow_sea", 35, 22, 2), w(0, 16, "hollow_sea", 35, 22, 2)],
            encounters: vec![enc(6, 9, "echo_reef"), enc(17, 22, "echo_ice"), enc(22, 12, "knight2"), enc(12, 8, "echo_forge")],
            chests: vec![chest("garden1", 16, 9, "moment_name", 1), chest("garden2", 35, 6, "moment_boat", 1), chest("garden3", 35, 25, "moment_song", 1), chest("garden4", 18, 24, "dawndew", 1)],
            triggers: vec![trig(25, 13, 1, 5, "echo_gorrak_scene")],
            props: vec![{
                let mut p = prop("echo_gorrak", "mon:gorrak_body", 30.5 * 16.0, 16.9 * 16.0, true);
                p.hide_if = Some("echo_gorrak_defeated");
                p
            }],
            saves: vec![(8, 15)],
            on_enter: "garden_enter",
            ..base("memory_garden", Theme::Hollow, "hollow")
        },
        // ================================================================ CHAPTER 2
        "ember_shore" => MapDef {
            warps: vec![w(35, 9, "emberhold_isle", 8, 21, 1), w(35, 10, "emberhold_isle", 8, 21, 1)],
            npcs: vec![hide_if(npc("vesper", "vesper", 27, 5, 0, ""), "ch2_vesper_seen")],
            encounters: vec![enc(14, 8, "cinder2"), enc(22, 6, "hound2"), enc(30, 12, "shore_mix"), enc(5, 12, "cinder2")],
            chests: vec![chest("eshore1", 2, 3, "hitonic", 2), chest("eshore2", 33, 3, "gold", 300)],
            saves: vec![(11, 13)],
            on_enter: "ember_shore_enter",
            ..base("ember_shore", Theme::Ember, "ember_field")
        },
        "cinderfall" => MapDef {
            warps: vec![
                w(0, 14, "emberhold_isle", 14, 15, 0),
                w(0, 15, "emberhold_isle", 14, 15, 0),
                wn(19, 0, "ashen_wastes", 19, 27, 1, "kael_quest", "cinder_deny"),
                wn(20, 0, "ashen_wastes", 20, 27, 1, "kael_quest", "cinder_deny"),
                w(19, 7, "cinderfall_hall", 8, 10, 1),
            ],
            npcs: vec![
                npc("ember_merchant", "forger2", 12, 11, 0, "shop_ember_items"),
                npc("ember_smith", "forger", 26, 11, 0, "shop_ember_gear"),
                npc("hearth", "ember_elder", 33, 8, 0, "inn_cinderfall"),
                npc("north_guard", "forger", 21, 1, 0, "cinder_guard"),
                wander(npc("ember_kid", "ember_kid", 22, 17, 0, "ember_kid")),
                npc("ember_elder", "ember_elder", 6, 8, 0, "ember_elder"),
                npc("forger_a", "forger", 10, 15, 3, "forger_a"),
                npc("forger_b", "forger2", 28, 16, 2, "forger_b"),
                npc("hilde", "forger2", 8, 21, 0, "hilde"),
                show_if(npc("sigrun", "sigrun", 9, 21, 0, "sigrun"), "sigrun_saved"),
                npc("bellows", "forger", 25, 20, 3, "bellows"),
                npc("poet", "ember_elder", 33, 13, 2, "ash_poet"),
                wander(npc("ember_kid2", "ember_kid", 13, 22, 0, "ember_kid2")),
                npc("lookout", "forger2", 20, 26, 1, "lookout"),
            ],
            chests: vec![chest("cfall1", 22, 27, "pendant", 1)],
            inspects: vec![(6, 6, "door_ember"), (33, 6, "door_ember"), (6, 20, "door_ember"), (33, 20, "door_ember"), (19, 16, "forge_well")],
            saves: vec![(17, 13)],
            on_enter: "cinderfall_enter",
            ..base("cinderfall", Theme::Ember, "ember_town")
        },
        "cinderfall_hall" => MapDef {
            warps: vec![w(8, 11, "cinderfall", 19, 8, 0), w(9, 11, "cinderfall", 19, 8, 0)],
            npcs: vec![npc("kael", "kael", 9, 6, 0, "kael"), npc("forger_hall", "forger", 4, 8, 3, "forger_hall")],
            inspects: vec![(2, 4, "anvil"), (14, 4, "anvil")],
            on_enter: "hall_enter",
            ..base("cinderfall_hall", Theme::EmberCave, "ember_town")
        },
        "ashen_wastes" => MapDef {
            warps: vec![
                w(19, 29, "emberhold_isle", 24, 16, 0),
                w(20, 29, "emberhold_isle", 24, 16, 0),
                w(49, 6, "forge_depths", 1, 14, 3),
                w(49, 7, "forge_depths", 1, 15, 3),
            ],
            encounters: vec![enc(14, 21, "hound2"), enc(7, 9, "cinder2"), enc(18, 12, "waste_mix"), enc(25, 20, "slug_cinder"), enc(40, 9, "wing2"), enc(44, 20, "acolyte_hound"), enc(46, 4, "imp3")],
            chests: vec![chest("waste1", 5, 25, "salt", 2), chest("waste2", 44, 15, "slagplate", 1), chest("waste3", 27, 3, "tidecake", 2), chest("waste4", 46, 27, "gold", 500)],
            triggers: vec![trig(29, 10, 1, 4, "cinderjaw_scene")],
            props: vec![{
                let mut p = prop("cinderjaw", "mon:cinderjaw", 34.5 * 16.0, 12.9 * 16.0, true);
                p.hide_if = Some("cinderjaw_defeated");
                p
            }],
            saves: vec![(27, 14)],
            on_enter: "wastes_enter",
            ..base("ashen_wastes", Theme::Ember, "ember_field")
        },
        "forge_depths" => MapDef {
            warps: vec![w(0, 14, "ashen_wastes", 48, 6, 2), w(0, 15, "ashen_wastes", 48, 7, 2), w(45, 8, "ember_crucible", 14, 21, 1), w(45, 9, "ember_crucible", 15, 21, 1)],
            encounters: vec![enc(9, 14, "imp3"), enc(13, 4, "golem_slug"), enc(22, 9, "depths_mix"), enc(24, 18, "obsidian2"), enc(33, 21, "acolyte2b"), enc(39, 11, "depths_mix")],
            chests: vec![chest("depth1", 3, 12, "hitonic", 3), chest("depth2", 13, 3, "emberrepeater", 1), chest("depth3", 28, 6, "gold", 600), chest("depth4", 42, 6, "tidewater", 2)],
            saves: vec![(43, 9)],
            on_enter: "depths_enter",
            ..base("forge_depths", Theme::EmberCave, "ember_cave")
        },
        "ember_crucible" => MapDef {
            warps: (13..=16).map(|x| w(x, 23, "forge_depths", 44, 8, 2)).collect(),
            npcs: vec![
                hide_if(npc("vesper", "vesper", 15, 8, 0, ""), "ch2_vesper_gone"),
                show_if(npc("kael", "kael", 12, 14, 1, "kael_crucible"), "pyraxis_defeated"),
                show_if(npc("forger_c", "forger", 18, 14, 1, ""), "pyraxis_defeated"),
            ],
            triggers: vec![trig(4, 12, 22, 3, "pyraxis_scene")],
            props: vec![
                {
                    let mut p = prop("bellmold", "bellmold", 15.0 * 16.0, 10.6 * 16.0, true);
                    p.hide_if = Some("ember_cast");
                    p
                },
                {
                    let mut p = prop("ember_bell", "ember_bell", 15.0 * 16.0, 10.6 * 16.0, true);
                    p.show_if = Some("ember_cast");
                    p
                },
            ],
            on_enter: "crucible_enter",
            ..base("ember_crucible", Theme::EmberCave, "ember_cave")
        },
        // ================================================================ CHAPTER 3
        "frozen_bay" => MapDef {
            warps: vec![w(39, 4, "frost_coast", 10, 19, 1), w(39, 5, "frost_coast", 10, 19, 1), wn(5, 8, "frozen_lighthouse", 9, 32, 1, "lamp_quest", "lighthouse_deny")],
            encounters: vec![enc(14, 12, "fang2"), enc(28, 12, "rime2"), enc(16, 4, "bay_mix"), enc(33, 20, "fang2"), enc(8, 14, "rime2")],
            chests: vec![chest("bay1", 3, 10, "megatonic", 1), chest("bay2", 36, 12, "tidewater", 2)],
            inspects: vec![(6, 8, "frozen_lighthouse"), (16, 10, "frozen_roof"), (26, 8, "frozen_roof")],
            saves: vec![(22, 18)],
            on_enter: "frozen_bay_enter",
            ..base("frozen_bay", Theme::Frost, "frost_field")
        },
        "rimehaven" => MapDef {
            warps: vec![
                w(0, 14, "frost_coast", 20, 13, 0),
                w(0, 15, "frost_coast", 20, 13, 0),
                wn(41, 14, "glacier_pass", 1, 15, 3, "ilse_quest", "rime_deny"),
                wn(41, 15, "glacier_pass", 1, 15, 3, "ilse_quest", "rime_deny"),
                w(7, 7, "rimehaven_lab", 7, 9, 1),
                wn(20, 10, "frost_belfry", 13, 20, 1, "bellheart_found", "tower_deny"),
                wn(21, 10, "frost_belfry", 14, 20, 1, "bellheart_found", "tower_deny"),
            ],
            npcs: vec![
                npc("rime_merchant", "rime_citizen", 9, 11, 0, "shop_rime_items"),
                npc("rime_smith", "rime_citizen2", 31, 11, 0, "shop_rime_gear"),
                npc("rime_inn", "rime_citizen2", 36, 8, 0, "inn_rime"),
                npc("rime_guard", "rime_guard", 40, 13, 2, "rime_guard"),
                npc("tower_guard", "rime_guard", 23, 11, 0, "tower_guard"),
                wander(npc("rime_kid", "rime_kid", 24, 16, 0, "rime_kid")),
                npc("rime_a", "rime_citizen", 12, 15, 3, "rime_a"),
                npc("rime_b", "rime_citizen2", 28, 24, 1, "rime_b"),
                npc("rime_c", "rime_citizen", 6, 24, 0, "rime_c"),
                npc("boiler", "rime_citizen2", 13, 12, 0, "boiler_tender"),
                npc("watch", "rime_guard", 2, 13, 3, "watchman"),
                npc("teacher", "rime_citizen2", 26, 17, 0, "teacher"),
                wander(npc("rime_kid2", "rime_kid", 30, 25, 0, "rime_kid2")),
                npc("fisher_r", "rime_citizen", 37, 24, 2, "ice_fisher"),
            ],
            inspects: vec![(6, 21, "door_rime"), (34, 21, "door_rime"), (14, 23, "door_rime"), (27, 23, "door_rime"), (34, 7, "door_rime")],
            saves: vec![(17, 16)],
            props: vec![prop("tower_bell", "frost_bell", 21.0 * 16.0, 6.2 * 16.0, false)],
            on_enter: "rimehaven_enter",
            ..base("rimehaven", Theme::Frost, "frost_town")
        },
        "rimehaven_lab" => MapDef {
            warps: vec![w(7, 10, "rimehaven", 7, 8, 0), w(8, 10, "rimehaven", 7, 8, 0)],
            npcs: vec![npc("ilse", "ilse", 8, 5, 0, "ilse")],
            inspects: vec![(1, 3, "lab_machine"), (1, 4, "lab_machine"), (13, 6, "lab_machine"), (14, 6, "lab_machine"), (2, 1, "lab_books"), (3, 1, "lab_books")],
            on_enter: "lab_enter",
            ..base("rimehaven_lab", Theme::Interior, "frost_town")
        },
        "glacier_pass" => MapDef {
            warps: vec![w(0, 14, "frost_coast", 33, 10, 0), w(0, 15, "frost_coast", 33, 10, 0), w(0, 16, "frost_coast", 33, 10, 0), w(49, 7, "clockwork_vault", 1, 14, 3), w(49, 8, "clockwork_vault", 1, 14, 3), w(49, 9, "clockwork_vault", 1, 15, 3)],
            encounters: vec![enc(8, 21, "fang2"), enc(20, 12, "pass_mix"), enc(15, 5, "wraith2"), enc(31, 14, "beetle2"), enc(40, 15, "imp_fang"), enc(30, 20, "golem_ice"), enc(25, 9, "pass_mix")],
            chests: vec![chest("pass1", 12, 5, "frostring", 1), chest("pass2", 45, 25, "megatonic", 2), chest("pass3", 4, 20, "lifeember", 1)],
            triggers: vec![trig(43, 7, 1, 3, "frostwarden_scene")],
            props: vec![{
                let mut p = prop("frostwarden", "mon:glacier_golem", 46.5 * 16.0, 8.9 * 16.0, true);
                p.hide_if = Some("frostwarden_defeated");
                p
            }],
            saves: vec![(38, 19)],
            on_enter: "pass_enter",
            ..base("glacier_pass", Theme::Frost, "frost_field")
        },
        "clockwork_vault" => MapDef {
            warps: vec![w(0, 14, "glacier_pass", 48, 8, 2), w(0, 15, "glacier_pass", 48, 8, 2)],
            encounters: vec![enc(9, 14, "sentry3"), enc(13, 5, "vault_mix"), enc(22, 9, "choir2"), enc(23, 19, "golem2b"), enc(33, 21, "vault_mix"), enc(38, 14, "sentry3")],
            chests: vec![chest("vault1", 3, 12, "lifeember", 1), chest("vault2", 15, 5, "rimecoat", 1), chest("vault3", 28, 7, "gold", 1500), chest("vault4", 42, 9, "tidewater", 3)],
            triggers: vec![trig(37, 6, 6, 1, "bellheart_scene")],
            props: vec![{
                let mut p = prop("bellheart", "bellheart", 40.5 * 16.0, 5.6 * 16.0, false);
                p.hide_if = Some("bellheart_found");
                p
            }],
            inspects: vec![(11, 3, "vesper_journal")],
            saves: vec![(38, 12)],
            on_enter: "vault_enter",
            ..base("clockwork_vault", Theme::FrostCave, "frost_cave")
        },
        "frost_belfry" => MapDef {
            warps: (12..=15).map(|x| w(x, 21, "rimehaven", 20, 11, 0)).collect(),
            npcs: vec![show_if(npc("vesper", "vesper", 14, 9, 0, ""), "belfry_vesper"), show_if(npc("ilse", "ilse", 11, 12, 1, ""), "colossus_defeated")],
            triggers: vec![trig(4, 12, 20, 3, "colossus_scene")],
            props: vec![prop("frost_bell", "frost_bell", 14.0 * 16.0, 7.4 * 16.0, true)],
            on_enter: "belfry_enter",
            ..base("frost_belfry", Theme::Frost, "frost_town")
        },
        // ================================================================ CHAPTER 4
        "hollow_shore" => MapDef {
            warps: vec![w(39, 5, "hollow_sea", 8, 19, 1), w(39, 6, "hollow_sea", 8, 19, 1)],
            npcs: vec![
                npc("odile_echo", "odile", 16, 6, 0, "odile_echo"),
                npc("echo_merchant", "echo_villager", 30, 9, 0, "shop_echo_items"),
                npc("echo_smith", "echo_villager", 33, 9, 0, "shop_echo_gear"),
                hide_if(wander(npc("echo_a", "echo_villager", 24, 16, 0, "echo_a")), "echo_a_home"),
                hide_if(npc("echo_b", "echo_villager", 9, 21, 1, "echo_b"), "echo_b_home"),
                hide_if(npc("echo_c", "echo_villager", 22, 14, 0, "echo_c"), "echo_c_home"),
            ],
            encounters: vec![enc(8, 18, "shade2"), enc(20, 12, "ray2"), enc(31, 13, "shore_hollow"), enc(36, 19, "shade2")],
            chests: vec![chest("hshore1", 14, 4, "lifeember", 2), chest("hshore2", 36, 17, "herocrest", 1)],
            saves: vec![(4, 17)],
            on_enter: "hollow_enter",
            ..base("hollow_shore", Theme::Hollow, "hollow")
        },
        "echo_halls" => MapDef {
            warps: vec![
                w(26, 29, "hollow_sea", 26, 12, 0),
                w(27, 29, "hollow_sea", 26, 12, 0),
                wn(26, 0, "hollow_spire", 15, 42, 1, "triple_tech", "halls_deny"),
                wn(27, 0, "hollow_spire", 16, 42, 1, "triple_tech", "halls_deny"),
            ],
            encounters: vec![enc(8, 17, "echo_reef"), enc(11, 11, "echo_reef"), enc(26, 6, "echo_forge"), enc(21, 5, "echo_forge"), enc(42, 17, "echo_ice"), enc(46, 13, "knight2"), enc(24, 25, "eater_mix")],
            chests: vec![chest("halls1", 3, 15, "tidecannon", 1), chest("halls2", 31, 2, "dawnlance", 1), chest("halls3", 48, 15, "dawnrod", 1), chest("halls4", 29, 24, "echoplate", 1)],
            triggers: vec![trig(24, 14, 5, 3, "hall_of_bells")],
            saves: vec![(30, 26)],
            on_enter: "halls_enter",
            ..base("echo_halls", Theme::Hollow, "hollow")
        },
        "hollow_spire" => MapDef {
            warps: vec![w(15, 43, "echo_halls", 26, 1, 0), w(16, 43, "echo_halls", 27, 1, 0), w(15, 0, "dawn_bell", 13, 20, 1), w(16, 0, "dawn_bell", 14, 20, 1)],
            encounters: vec![enc(8, 38, "spire_mix"), enc(15, 30, "eater2"), enc(20, 22, "wraith_ray"), enc(10, 14, "knight2"), enc(20, 7, "spire_mix")],
            chests: vec![chest("spire1", 16, 40, "lifeember", 2), chest("spire2", 4, 34, "dawndew", 1), chest("spire3", 25, 26, "feastcake", 2)],
            saves: vec![(17, 3)],
            on_enter: "spire_enter",
            ..base("hollow_spire", Theme::Hollow, "spire")
        },
        "dawn_bell" => MapDef {
            warps: vec![w(13, 21, "hollow_spire", 15, 1, 0), w(14, 21, "hollow_spire", 16, 1, 0)],
            npcs: vec![hide_if(npc("vesper", "vesper", 14, 9, 0, ""), "vesper_redeemed")],
            triggers: vec![trig(5, 13, 18, 3, "final_scene")],
            props: vec![prop("dawn_bell", "dawn_bell", 14.0 * 16.0, 7.4 * 16.0, true)],
            on_enter: "dawn_enter",
            ..base("dawn_bell", Theme::Hollow, "spire")
        },

        _ => base("lighthouse_in", Theme::Interior, "lighthouse"),
    }
}

pub fn map_rows(id: &str) -> &'static [&'static str] {
    crate::content::maps_gen::rows(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: &[&str] = &[
        "lighthouse_in",
        "lighthouse_out",
        "cliff_path",
        "saltmere",
        "saltmere_inn",
        "tide_shrine",
        "overworld_past",
        "old_mere",
        "oldmere_house",
        "kelpwood",
        "reef_caves_1",
        "reef_caves_2",
        "bell_sanctum",
        "ruin_docks",
        "ember_shore",
        "cinderfall",
        "cinderfall_hall",
        "ashen_wastes",
        "forge_depths",
        "ember_crucible",
        "frozen_bay",
        "rimehaven",
        "rimehaven_lab",
        "glacier_pass",
        "clockwork_vault",
        "frost_belfry",
        "hollow_shore",
        "echo_halls",
        "hollow_spire",
        "dawn_bell",
        "emberhold_isle",
        "frost_coast",
        "hollow_sea",
        "glass_grotto",
        "frozen_lighthouse",
        "memory_garden",
    ];

    #[test]
    fn warps_and_entities_in_bounds() {
        let mut errs: Vec<String> = vec![];
        macro_rules! chk { ($e:ident, $c:expr, $($f:tt)*) => { if !$c { $e.push(format!($($f)*)); } } }
        for id in ALL {
            let d = map_def(id);
            let rows = map_rows(id);
            chk!(errs, rows.len() > 1, "{} missing rows", id);
            let h = rows.len() as i32;
            let wd = rows[0].chars().count() as i32;
            let walk = |x: i32, y: i32| -> bool {
                if x < 0 || y < 0 || x >= wd || y >= h {
                    return false;
                }
                let c = rows[y as usize].chars().nth(x as usize).unwrap();
                !crate::art::tiles::solid(c) || c == 'D'
            };
            for wp in &d.warps {
                chk!(errs, walk(wp.x, wp.y) || wp.need.is_some() || d.mods.iter().any(|m| m.1 == wp.x && m.2 == wp.y), "{} warp at {},{} on solid tile", id, wp.x, wp.y);
                let trows = map_rows(wp.to);
                let th = trows.len() as i32;
                let tw = trows[0].chars().count() as i32;
                chk!(errs, wp.tx >= 0 && wp.ty >= 0 && wp.tx < tw && wp.ty < th, "{} warp target out of bounds", id);
                let c = trows[wp.ty as usize].chars().nth(wp.tx as usize).unwrap();
                let opened = map_def(wp.to).mods.iter().any(|m| m.1 == wp.tx && m.2 == wp.ty);
                chk!(errs, opened || !crate::art::tiles::solid(c), "{} -> {} lands on solid '{}' at {},{}", id, wp.to, c, wp.tx, wp.ty);
            }
            for n in &d.npcs {
                chk!(errs, walk(n.x, n.y), "{} npc {} on solid tile", id, n.id);
            }
            for c in &d.chests {
                chk!(errs, walk(c.x, c.y), "{} chest {} on solid tile", id, c.id);
            }
            for e in &d.encounters {
                chk!(errs, walk(e.x, e.y), "{} encounter at {},{} on solid tile", id, e.x, e.y);
            }
            for s in &d.saves {
                chk!(errs, walk(s.0, s.1), "{} save at {:?} on solid", id, s);
            }
        }
            assert!(errs.is_empty(), "\n{}", errs.join("\n"));
    }
}
