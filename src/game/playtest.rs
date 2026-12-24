//! `--playtest <outdir> [wide]`: an accelerated, "natural" play-through bot for QA.
//!
//! Unlike `--autoplay` (which jumps between story beats with preset levels), this walks every map
//! with real movement + collision, talks to NPCs, opens chests, fights every visible monster,
//! shops like a player and only levels up from what it fights. It writes:
//!   report.md       static content checks, per-map exploration notes, battle stats, playtime estimate
//!   sheet_NN.png    contact sheets of labelled screenshots (map arrivals, conversations, battles)
use super::*;
use crate::app::{draw_frame, make_rt, screen_cam};
use crate::art::tiles::solid;
use crate::content::data::*;
use crate::content::story::script;
use crate::content::world::{map_def, map_rows};
use crate::engine::script::Cmd;
use std::collections::{HashMap, HashSet, VecDeque};

pub const ALL_MAPS: &[&str] = &[
    "lighthouse_in", "lighthouse_out", "cliff_path", "saltmere", "saltmere_inn", "tide_shrine", "overworld_past", "old_mere", "oldmere_house", "kelpwood",
    "reef_caves_1", "reef_caves_2", "bell_sanctum", "ruin_docks", "ember_shore", "emberhold_isle", "cinderfall", "cinderfall_hall", "ashen_wastes",
    "glass_grotto", "forge_depths", "ember_crucible", "frozen_bay", "frost_coast", "rimehaven", "rimehaven_lab", "frozen_lighthouse", "glacier_pass",
    "clockwork_vault", "frost_belfry", "hollow_shore", "hollow_sea", "echo_halls", "memory_garden", "hollow_spire", "dawn_bell",
];

const DT: f32 = 1.0 / 60.0;

struct Cap {
    label: String,
    img: Image,
}

#[derive(Default)]
struct Stats {
    battles: usize,
    battle_time: f32,
    walk_time: f32,
    story_time: f32,
    dialog_chars: usize,
    losses: usize,
}

struct Pt {
    rep: Vec<String>,
    caps: Vec<Cap>,
    rt: RenderTarget,
    chapter: usize,
    stats: [Stats; 5],
    battle_log: Vec<String>,
    talked: HashSet<String>,
    seen_dialog: bool,
}

impl Pt {
    fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        println!("{}", s);
        self.rep.push(s);
    }
}

pub async fn run(args: Vec<String>) {
    let dir = args.get(2).cloned().unwrap_or("playtest".into());
    let _ = std::fs::create_dir_all(&dir);
    let wide = args.iter().any(|a| a == "wide");
    set_wide(wide);
    let assets = crate::art::assets::Assets::new();
    let mut audio = crate::engine::audio::Audio::empty();
    audio.enabled = false;
    let mut g = Game::new(assets, audio, Settings { wide, music: 0.0, sfx: 0.0, fullscreen: false, pad_labels: 0, lang: String::new() });
    g.auto = true;
    let mut p = Pt { rep: vec![], caps: vec![], rt: make_rt(), chapter: 1, stats: Default::default(), battle_log: vec![], talked: HashSet::new(), seen_dialog: false };
    p.note("# Tide of Eras — playtest report\n");
    p.note("## 1. Static content checks\n");
    let issues = static_issues(Some(&g.assets));
    if issues.is_empty() {
        p.note("No static issues found.");
    }
    for i in issues {
        p.note(format!("- [static] {}", i));
    }
    p.note("\n## 2. Play-through log (natural levels, real walking)\n");
    play(&mut g, &mut p).await;
    summary(&g, &mut p);
    std::fs::write(format!("{}/report.md", dir), p.rep.join("\n")).ok();
    write_sheets(&p, &dir);
    println!("playtest done: {} captures, report at {}/report.md", p.caps.len(), dir);
}

// ====================================================================== static checks

fn walk_cmds(cmds: &[Cmd], f: &mut dyn FnMut(&Cmd)) {
    for c in cmds {
        f(c);
        match c {
            Cmd::Ask(_, _, a, b) | Cmd::If(_, a, b) | Cmd::IfMember(_, a, b) | Cmd::IfItem(_, a, b) => {
                walk_cmds(a, f);
                walk_cmds(b, f);
            }
            _ => {}
        }
    }
}

/// Everything the content refers to by name must exist: scripts, items, enemies, maps, music, flags...
/// The font and prop checks need the loaded `assets` (a window); without them they are skipped.
fn static_issues(assets: Option<&crate::art::assets::Assets>) -> Vec<String> {
    let glyph = |ch: char| assets.is_none_or(|a| a.font.has_glyph(ch));
    let mut issues: Vec<String> = vec![];
    let mut ids: Vec<(String, String)> = vec![]; // (script id, where)
    let mut flags_checked: HashMap<String, String> = HashMap::new();
    let mut flags_set: HashSet<String> = HashSet::new();
    let songs: HashSet<&str> = crate::content::music::songs().iter().map(|s| s.name).collect();
    let sfx: HashSet<&str> = crate::engine::audio::make_sfx().iter().map(|s| s.0).collect();
    let looks: HashSet<&str> = crate::art::assets::LOOKS.iter().copied().collect();
    let monsters: HashSet<&str> = crate::art::assets::MONSTERS.iter().copied().collect();
    let portraits: HashSet<&str> = crate::art::assets::PORTRAITS.iter().copied().collect();
    for m in ALL_MAPS {
        let d = map_def(m);
        if !songs.contains(d.music) {
            issues.push(format!("map `{}` uses unknown music `{}`", m, d.music));
        }
        for n in &d.npcs {
            if !n.script.is_empty() {
                ids.push((n.script.to_string(), format!("{} npc {}", m, n.id)));
            }
            if !looks.contains(n.look) {
                issues.push(format!("map `{}` npc `{}` uses unknown look `{}` (falls back to villager)", m, n.id, n.look));
            }
            for f in [n.show_if, n.hide_if].into_iter().flatten() {
                flags_checked.entry(f.to_string()).or_insert(format!("{} npc {}", m, n.id));
            }
        }
        for t in &d.triggers {
            ids.push((t.script.to_string(), format!("{} trigger", m)));
        }
        for i in &d.inspects {
            ids.push((i.2.to_string(), format!("{} inspect {},{}", m, i.0, i.1)));
        }
        if !d.on_enter.is_empty() {
            ids.push((d.on_enter.to_string(), format!("{} on_enter", m)));
        }
        for w in &d.warps {
            if let Some(f) = w.need {
                flags_checked.entry(f.to_string()).or_insert(format!("{} warp", m));
                if w.deny.is_empty() {
                    issues.push(format!("map `{}` gated warp at {},{} has no deny script", m, w.x, w.y));
                } else {
                    ids.push((w.deny.to_string(), format!("{} warp deny", m)));
                }
            }
        }
        for c in &d.chests {
            if c.item != "gold" && item(c.item).id != c.item {
                issues.push(format!("map `{}` chest `{}` has unknown item `{}`", m, c.id, c.item));
            }
        }
        for e in &d.encounters {
            check_formation(e.formation, &format!("{} encounter", m), &monsters, &mut issues);
        }
        for pr in &d.props {
            let ok = if let Some(mid) = pr.kind.strip_prefix("mon:") { monsters.contains(mid) } else { assets.is_none_or(|a| a.props.contains_key(pr.kind)) };
            if !ok {
                issues.push(format!("map `{}` prop `{}` has no art for kind `{}`", m, pr.id, pr.kind));
            }
            for f in [pr.show_if, pr.hide_if].into_iter().flatten() {
                flags_checked.entry(f.to_string()).or_insert(format!("{} prop", m));
            }
        }
        for md in &d.mods {
            flags_checked.entry(md.0.to_string()).or_insert(format!("{} tile mod", m));
        }
    }
    ids.push(("new_game".into(), "start".into()));
    let mut speakers: HashMap<String, usize> = HashMap::new();
    let mut checked_scripts: HashSet<String> = HashSet::new();
    let mut long_lines = 0;
    let mut bad_chars: HashSet<char> = HashSet::new();
    for (id, at) in &ids {
        if !checked_scripts.insert(id.clone()) {
            continue;
        }
        let cmds = script(id);
        if cmds.is_empty() && !matches!(id.as_str(), "lab_enter" | "dawn_enter") {
            issues.push(format!("script `{}` (used by {}) is empty or missing", id, at));
        }
        walk_cmds(&cmds, &mut |c| match c {
            Cmd::Say(who, text) => {
                *speakers.entry(who.to_string()).or_default() += 1;
                for ch in text.chars().chain(who.chars()) {
                    if !glyph(ch) {
                        bad_chars.insert(ch);
                    }
                }
                if text.len() > 230 {
                    long_lines += 1;
                }
            }
            Cmd::Ask(who, text, _, _) => {
                *speakers.entry(who.to_string()).or_default() += 1;
                for ch in text.chars() {
                    if !glyph(ch) {
                        bad_chars.insert(ch);
                    }
                }
            }
            Cmd::Card(a, b, _) => {
                for ch in a.chars().chain(b.chars()) {
                    if !glyph(ch) {
                        bad_chars.insert(ch);
                    }
                }
                // the body wraps; only the title line must fit
                if assets.is_some_and(|s| s.font.width(a) > vw() - 16.0) {
                    issues.push(format!("card title too wide for the screen in `{}`: \"{}\"", id, a));
                }
            }
            Cmd::Flag(f) => {
                flags_set.insert(f.to_string());
            }
            Cmd::If(f, _, _) => {
                flags_checked.entry(f.to_string()).or_insert(format!("script {}", id));
            }
            Cmd::Music(m) if !songs.contains(m) => issues.push(format!("script `{}` plays unknown music `{}`", id, m)),
            Cmd::Sfx(s) if !sfx.contains(s) => issues.push(format!("script `{}` plays unknown sfx `{}`", id, s)),
            Cmd::Give(it, _) | Cmd::Take(it, _) | Cmd::IfItem(it, _, _) if item(it).id != *it => issues.push(format!("script `{}` uses unknown item `{}`", id, it)),
            Cmd::Battle(f, _) => check_formation(f, &format!("script {}", id), &monsters, &mut issues),
            Cmd::Shop(s) => {
                for it in shop(s) {
                    let d = item(it);
                    if d.id != it {
                        issues.push(format!("shop `{}` sells unknown item `{}`", s, it));
                    } else if d.price <= 0 {
                        issues.push(format!("shop `{}` sells `{}` for 0 marks (chest-only item?)", s, it));
                    }
                }
            }
            Cmd::Warp(m, x, y, _) => {
                let rows = map_rows(m);
                if rows.len() < 2 {
                    issues.push(format!("script `{}` warps to unknown map `{}`", id, m));
                } else if let Some(c) = rows.get(*y as usize).and_then(|r| r.chars().nth(*x as usize)) {
                    if solid(c) {
                        issues.push(format!("script `{}` warps onto a solid tile `{}` at {}:{},{}", id, c, m, x, y));
                    }
                }
            }
            _ => {}
        });
    }
    // flags set in code or by chests are fine
    for f in ["intro_done", "game_clear", TRIPLE_FLAG] {
        flags_set.insert(f.to_string());
    }
    let mut never: Vec<String> = flags_checked.iter().filter(|(f, _)| !flags_set.contains(*f) && !f.starts_with("chest_")).map(|(f, w)| format!("`{}` (checked by {})", f, w)).collect();
    never.sort();
    for n in never {
        issues.push(format!("flag {} is never set by any script", n));
    }
    if !bad_chars.is_empty() {
        issues.push(format!("dialogue uses characters the pixel font cannot draw: {:?}", bad_chars));
    }
    if long_lines > 0 {
        issues.push(format!("{} dialogue lines are very long (>230 chars, 4+ pages)", long_lines));
    }
    let mut talky: Vec<(String, usize)> = speakers.into_iter().filter(|(s, n)| *n >= 5 && !s.is_empty() && !portraits.contains(s.as_str()) && !s.starts_with("???")).collect();
    talky.sort_by_key(|t| std::cmp::Reverse(t.1));
    for (s, n) in talky {
        issues.push(format!("speaker `{}` has {} lines but no portrait", s, n));
    }
    // equipment progression: every shop weapon should beat the previous chapter's
    for (who, list) in [("wren", ["coralpike", "obsidianhook", "frostbrand", "dawnlance"]), ("izzy", ["harpoongun", "emberrepeater", "arcrifle", "tidecannon"]), ("sela", ["coralrod", "emberrod", "aurorastaff", "dawnrod"])] {
        let sc: Vec<i32> = list.iter().map(|w| item(w).atk + item(w).mag).collect();
        if sc.windows(2).any(|w| w[1] <= w[0]) {
            issues.push(format!("{}'s weapon tiers don't strictly improve: {:?} {:?}", who, list, sc));
        }
    }
    issues
}

fn check_formation(f: &str, at: &str, monsters: &HashSet<&str>, issues: &mut Vec<String>) {
    let list = formation(f);
    if list.len() == 1 && list[0].0 == "tidejelly" && f != "jelly1" {
        issues.push(format!("{} uses unknown formation `{}`", at, f));
        return;
    }
    for (e, _, _) in list {
        let d = enemy(e);
        if d.id != e {
            issues.push(format!("formation `{}` has unknown enemy `{}`", f, e));
        } else if !monsters.contains(d.art) {
            issues.push(format!("enemy `{}` uses art `{}` that isn't loaded", e, d.art));
        }
    }
}

// ====================================================================== the play-through

#[derive(Clone, Copy)]
enum Step {
    Story(&'static str, fn(&mut Game), fn(&Game) -> bool),
    Explore(&'static str),
    Chapter(usize),
}

fn plan() -> Vec<Step> {
    use Step::*;
    vec![
        Chapter(1),
        Story("intro", |g| g.start_new_game(), |g| g.party.flag("intro_done") && !g.busy()),
        Explore("lighthouse_in"),
        Explore("lighthouse_out"),
        Explore("cliff_path"),
        Explore("saltmere"),
        Explore("saltmere_inn"),
        Story("izzy", |g| { g.load_map("saltmere", 38, 13, 3, true); g.queue_script("izzy_town"); }, |g| g.party.flag("talked_izzy") && !g.busy()),
        Story("raising", |g| g.queue_script("mayor"), |g| g.map_id == "tide_shrine" && g.party.flag("met_sela") && !g.busy()),
        Explore("tide_shrine"),
        Explore("overworld_past"),
        Story("oldmere", |g| g.load_map("old_mere", 17, 1, 0, true), |g| g.party.flag("heard_of_caves") && !g.busy()),
        Explore("old_mere"),
        Explore("oldmere_house"),
        Story("elder", |g| { g.load_map("oldmere_house", 7, 5, 1, true); g.queue_script("elder"); }, |g| g.party.flag("elder_talked") && !g.busy()),
        Explore("kelpwood"),
        Story("wrench", |g| { g.load_map("kelpwood", 18, 9, 1, true); g.queue_script("wrench"); }, |g| g.party.flag("found_wrench") && !g.busy()),
        Explore("kelpwood"),
        Explore("reef_caves_1"),
        Story("hask", |g| { g.load_map("reef_caves_2", 12, 11, 1, true); g.queue_script("hask_scene"); }, |g| g.party.flag("hask_defeated") && g.party.has("izzy") && !g.busy() && g.battle.is_none()),
        Explore("bell_sanctum"),
        Story("orin", |g| { g.load_map("bell_sanctum", 14, 23, 1, true); g.queue_script("orin"); }, |g| g.party.flag("orin_talked") && !g.busy()),
        Story("gorrak", |g| g.queue_script("gorrak_scene"), |g| g.party.flag("chapter1_clear")),
        Chapter(2),
        Story("ch2_arrive", |_| {}, |g| g.map_id == "ember_shore" && g.party.flag("ch2_started") && !g.busy()),
        Explore("ember_shore"),
        Explore("emberhold_isle"),
        Explore("cinderfall"),
        Explore("cinderfall_hall"),
        Story("kael", |g| { g.load_map("cinderfall_hall", 9, 8, 1, true); g.queue_script("kael"); }, |g| g.party.flag("kael_quest") && !g.busy()),
        Explore("ashen_wastes"),
        Story("cinderjaw", |g| { g.load_map("ashen_wastes", 28, 12, 3, true); g.queue_script("cinderjaw_scene"); }, |g| g.party.flag("cinderjaw_defeated") && !g.busy() && g.battle.is_none()),
        Explore("ashen_wastes"),
        Explore("cinderfall"),
        Explore("glass_grotto"),
        Story("matriarch", |g| { g.load_map("glass_grotto", 32, 13, 3, true); g.queue_script("matriarch_scene"); }, |g| g.party.flag("sigrun_saved") && !g.busy() && g.battle.is_none()),
        Explore("cinderfall"),
        Explore("forge_depths"),
        Story("pyraxis", |g| { g.load_map("ember_crucible", 15, 15, 1, true); g.queue_script("pyraxis_scene"); }, |g| g.map_id == "frozen_bay" && g.party.flag("ch3_started") && !g.busy()),
        Chapter(3),
        Explore("frozen_bay"),
        Explore("frost_coast"),
        Explore("rimehaven"),
        Explore("rimehaven_lab"),
        Story("ilse", |g| { g.load_map("rimehaven_lab", 8, 7, 1, true); g.queue_script("ilse"); }, |g| g.party.flag("ilse_quest") && !g.busy()),
        Explore("rimehaven"),
        Explore("frozen_lighthouse"),
        Story("specter", |g| { g.load_map("frozen_lighthouse", 9, 9, 1, true); g.queue_script("specter_scene"); }, |g| g.party.flag("specter_defeated") && !g.busy() && g.battle.is_none()),
        Explore("glacier_pass"),
        Story("frostwarden", |g| { g.load_map("glacier_pass", 42, 8, 3, true); g.queue_script("frostwarden_scene"); }, |g| g.party.flag("frostwarden_defeated") && !g.busy() && g.battle.is_none()),
        Explore("glacier_pass"),
        Explore("clockwork_vault"),
        Story("bellheart", |g| { g.load_map("clockwork_vault", 40, 7, 1, true); g.queue_script("vesper_journal"); g.queue_script("bellheart_scene"); }, |g| g.party.flag("ilse_ready") && !g.busy()),
        Explore("rimehaven"),
        Story("colossus", |g| { g.load_map("frost_belfry", 14, 13, 1, true); g.queue_script("colossus_scene"); }, |g| g.map_id == "hollow_shore" && g.party.flag("ch4_started") && !g.busy()),
        Chapter(4),
        Explore("hollow_shore"),
        Explore("hollow_sea"),
        Explore("echo_halls"),
        Story("hall_of_bells", |g| { g.load_map("echo_halls", 26, 15, 1, true); g.queue_script("hall_of_bells"); }, |g| g.party.flag("triple_tech") && !g.busy()),
        Explore("echo_halls"),
        Explore("memory_garden"),
        Story("echo_gorrak", |g| { g.load_map("memory_garden", 24, 15, 3, true); g.queue_script("echo_gorrak_scene"); }, |g| g.party.flag("echo_gorrak_defeated") && !g.busy() && g.battle.is_none()),
        Explore("hollow_shore"),
        Explore("hollow_spire"),
        Story("finale", |g| { g.load_map("dawn_bell", 14, 15, 1, true); g.queue_script("final_scene"); }, |g| matches!(g.mode, Mode::Credits(_))),
    ]
}

async fn play(g: &mut Game, p: &mut Pt) {
    if let Ok(only) = std::env::var("TOE_PT_ONLY") {
        g.start_new_game();
        for _ in 0..3000 {
            tick(g, p, None).await;
        }
        explore(g, p, Box::leak(only.into_boxed_str())).await;
        return;
    }
    for step in plan() {
        match step {
            Step::Chapter(c) => {
                p.chapter = c;
                p.note(format!("\n### Chapter {}\n", c));
            }
            Step::Story(name, setup, done) => story(g, p, name, setup, done).await,
            Step::Explore(map) => explore(g, p, map).await,
        }
    }
}

fn heal(g: &mut Game) {
    for m in &mut g.party.members {
        let s = m.stats();
        m.hp = s.max_hp;
        m.mp = s.max_mp;
    }
}

fn levels(g: &Game) -> String {
    g.party.members.iter().map(|m| format!("{}", m.level)).collect::<Vec<_>>().join("/")
}

async fn story(g: &mut Game, p: &mut Pt, name: &str, setup: fn(&mut Game), done: fn(&Game) -> bool) {
    heal(g); // players save + rest before story beats
    let start_lv = levels(g);
    let mut tries = 0;
    setup(g);
    let mut t = 0.0;
    let mut shots = 0;
    loop {
        tick(g, p, None).await;
        t += DT;
        p.stats[p.chapter].story_time += DT;
        if matches!(g.mode, Mode::GameOver(_)) {
            tries += 1;
            p.stats[p.chapter].losses += 1;
            p.note(format!("- **[balance] lost story battle `{}` at natural levels {} (gold {})** — retrying with +2 levels", name, levels(g), g.party.gold));
            if tries > 4 {
                p.note(format!("- **[blocker] gave up on `{}`**", name));
                g.mode = Mode::Field;
                g.battle = None;
                g.stack.clear();
                g.queue.clear();
                g.dialog = None;
                heal(g);
                return;
            }
            boost(g, 2);
            g.mode = Mode::Field;
            g.battle = None;
            g.stack.clear();
            g.queue.clear();
            g.dialog = None;
            heal(g);
            setup(g);
            continue;
        }
        if done(g) {
            break;
        }
        if t > 900.0 {
            p.note(format!("- **[blocker] story step `{}` did not finish in 15 game-minutes** ({})", name, g.debug_state()));
            return;
        }
        if (t * 60.0) as i32 % 420 == 0 && shots < 4 && g.battle.is_none() {
            capture(g, p, &format!("ch{} story {}", p.chapter, name));
            shots += 1;
        }
    }
    p.note(format!("- story `{}` OK in {:.0}s (levels {} -> {})", name, t, start_lv, levels(g)));
}

fn boost(g: &mut Game, n: u32) {
    for m in &mut g.party.members {
        let id = m.id.clone();
        let (w, a, c, lv) = (m.weapon.clone(), m.armor.clone(), m.acc.clone(), m.level);
        *m = crate::game::party::Member::new(&id, lv + n);
        m.weapon = w;
        m.armor = a;
        m.acc = c;
    }
}

/// One simulated frame; handles battles (auto), dialogs (confirm) and captures.
async fn tick(g: &mut Game, p: &mut Pt, pad: Option<BotPad>) {
    if let Some(b) = g.battle.as_mut() {
        b.auto = true;
    }
    let in_battle = g.battle.is_some();
    g.bot = Some(if in_battle || g.busy() || !matches!(g.mode, Mode::Field) { BotPad { confirm: true, ..Default::default() } } else { pad.unwrap_or_default() });
    let had_dialog = g.dialog.is_some();
    g.update(DT);
    if g.frame % 240 == 0 {
        next_frame().await;
    }
    // stats + captures
    if in_battle {
        p.stats[p.chapter].battle_time += DT;
    }
    if !had_dialog {
        if let Some(d) = &g.dialog {
            let chars: usize = d.pages.iter().flatten().map(|l| l.len()).sum();
            p.stats[p.chapter].dialog_chars += chars;
            p.seen_dialog = true;
        }
    }
}

// ---------------------------------------------------------------------- exploration

fn entry_for(map: &str) -> Option<(i32, i32, usize)> {
    if map == "lighthouse_in" {
        return Some((7, 6, 1));
    }
    for m in ALL_MAPS {
        for w in map_def(m).warps {
            if w.to == map {
                return Some((w.tx, w.ty, w.dir));
            }
        }
    }
    None
}

#[derive(Clone, Debug)]
enum Target {
    Chest(String, i32, i32),
    Npc(String, i32, i32),
    Enemy(usize),
}

fn passable_grid(g: &Game) -> (i32, i32, Vec<bool>) {
    let w = g.world.as_ref().unwrap();
    let (gw, gh) = (w.grid.w, w.grid.h);
    let mut v = vec![false; (gw * gh) as usize];
    for y in 0..gh {
        for x in 0..gw {
            let c = w.grid.at(x, y);
            let mut ok = !solid(c) && c != 'D';
            let blocking_trigger = w.def.triggers.iter().any(|t| x >= t.x && x < t.x + t.w && y >= t.y && y < t.y + t.h && story_gate(t.script).map(|f| !g.party.flag(f)).unwrap_or(false));
            if w.def.warps.iter().any(|wp| wp.x == x && wp.y == y) || blocking_trigger {
                ok = false;
            }
            if w.def.chests.iter().any(|c| c.x == x && c.y == y) || w.def.saves.iter().any(|s| s.0 == x && s.1 == y) {
                ok = false;
            }
            for n in &w.npcs {
                if n.visible && (n.x / 16.0).floor() as i32 == x && ((n.y - 1.0) / 16.0).floor() as i32 == y {
                    ok = false;
                }
            }
            for pr in &w.props {
                if pr.visible && pr.solid && (pr.x / 16.0).floor() as i32 == x && ((pr.y - 1.0) / 16.0).floor() as i32 == y {
                    ok = false;
                }
            }
            v[(y * gw + x) as usize] = ok;
        }
    }
    (gw, gh, v)
}

/// Story-beat triggers the explorer must not walk into before the plan reaches them (script -> done flag).
fn story_gate(script: &str) -> Option<&'static str> {
    Some(match script {
        "hask_scene" => "hask_defeated",
        "gorrak_scene" => "gorrak_defeated",
        "cinderjaw_scene" => "cinderjaw_defeated",
        "matriarch_scene" => "matriarch_defeated",
        "pyraxis_scene" => "pyraxis_defeated",
        "specter_scene" => "specter_defeated",
        "frostwarden_scene" => "frostwarden_defeated",
        "bellheart_scene" => "bellheart_found",
        "colossus_scene" => "colossus_defeated",
        "hall_of_bells" => "triple_tech",
        "echo_gorrak_scene" => "echo_gorrak_defeated",
        "final_scene" => "hollow_defeated",
        _ => return None,
    })
}

fn bfs(gw: i32, gh: i32, pass: &[bool], start: (i32, i32)) -> Vec<Option<(i32, i32)>> {
    let mut prev: Vec<Option<(i32, i32)>> = vec![None; (gw * gh) as usize];
    let mut seen = vec![false; (gw * gh) as usize];
    let mut q = VecDeque::new();
    if start.0 < 0 || start.1 < 0 || start.0 >= gw || start.1 >= gh {
        return prev;
    }
    seen[(start.1 * gw + start.0) as usize] = true;
    q.push_back(start);
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= gw || ny >= gh {
                continue;
            }
            let k = (ny * gw + nx) as usize;
            if !seen[k] && pass[k] {
                seen[k] = true;
                prev[k] = Some((x, y));
                q.push_back((nx, ny));
            }
        }
    }
    prev
}

fn path_to(gw: i32, prev: &[Option<(i32, i32)>], start: (i32, i32), goal: (i32, i32)) -> Option<Vec<(i32, i32)>> {
    if goal == start {
        return Some(vec![goal]);
    }
    let mut v = vec![goal];
    let mut cur = goal;
    for _ in 0..4000 {
        let pr = prev[(cur.1 * gw + cur.0) as usize]?;
        if pr == start {
            v.reverse();
            return Some(v);
        }
        v.push(pr);
        cur = pr;
    }
    None
}

fn player_tile(g: &Game) -> (i32, i32) {
    ((g.player.x / 16.0).floor() as i32, ((g.player.y - 1.0) / 16.0).floor() as i32)
}

async fn explore(g: &mut Game, p: &mut Pt, map: &str) {
    let Some((ex, ey, ed)) = entry_for(map) else {
        p.note(format!("- [explore] no entry warp into `{}`", map));
        return;
    };
    g.load_map(map, ex, ey, ed, true);
    // let entry cutscenes play out
    for _ in 0..3600 {
        tick(g, p, None).await;
        if !g.busy() && g.battle.is_none() && g.pending_warp.is_none() && g.fade <= 0.01 {
            break;
        }
    }
    if g.map_id != map {
        p.note(format!("- [explore] entering `{}` sent the party to `{}` instead", map, g.map_id));
        return;
    }
    capture(g, p, &format!("ch{} arrive {}", p.chapter, map));
    let t0 = p.stats[p.chapter].walk_time;
    let (b0, lv0, gold0) = (p.stats[p.chapter].battles, levels(g), g.party.gold);
    let mut skipped: HashSet<String> = HashSet::new();
    let mut notes: Vec<String> = vec![];
    // shopping happens as soon as we're in a map with merchants
    let shops: Vec<(String, &'static str)> = g.world.as_ref().unwrap().npcs.iter().filter(|n| n.script.starts_with("shop_")).map(|n| (n.id.clone(), n.script)).collect();
    for (nid, sc) in shops {
        let mut sid = None;
        walk_cmds(&script(sc), &mut |c| {
            if let Cmd::Shop(s) = c {
                sid = Some(*s);
            }
        });
        if let Some(s) = sid {
            let bought = smart_shop(g, s);
            if !bought.is_empty() {
                notes.push(format!("bought at {}: {}", nid, bought.join(", ")));
            }
            p.talked.insert(format!("{}/{}", map, nid));
        }
    }
    for _round in 0..80 {
        if g.map_id != map {
            notes.push(format!("left the map unexpectedly (now in `{}`)", g.map_id));
            break;
        }
        let (gw, gh, pass) = passable_grid(g);
        let start = player_tile(g);
        let prev = bfs(gw, gh, &pass, start);
        let reach = |x: i32, y: i32| -> Option<Vec<(i32, i32)>> {
            // stand next to (x,y)
            let mut best: Option<Vec<(i32, i32)>> = None;
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= gw || ny >= gh || !pass[(ny * gw + nx) as usize] && (nx, ny) != start {
                    continue;
                }
                if let Some(pth) = path_to(gw, &prev, start, (nx, ny)) {
                    if best.as_ref().map(|b| pth.len() < b.len()).unwrap_or(true) {
                        best = Some(pth);
                    }
                }
            }
            best
        };
        let w = g.world.as_ref().unwrap();
        let mut cands: Vec<(Target, Vec<(i32, i32)>)> = vec![];
        for c in &w.def.chests {
            if !g.party.flag(&format!("chest_{}", c.id)) && !skipped.contains(c.id) {
                if let Some(pth) = reach(c.x, c.y) {
                    cands.push((Target::Chest(c.id.to_string(), c.x, c.y), pth));
                }
            }
        }
        for n in &w.npcs {
            let key = format!("{}/{}", map, n.id);
            if n.visible && !n.script.is_empty() && !p.talked.contains(&key) && !skipped.contains(&key) {
                let (nx, ny) = ((n.x / 16.0).floor() as i32, ((n.y - 1.0) / 16.0).floor() as i32);
                if let Some(pth) = reach(nx, ny) {
                    cands.push((Target::Npc(n.id.clone(), nx, ny), pth));
                }
            }
        }
        for (i, e) in w.enemies.iter().enumerate() {
            if e.alive && !skipped.contains(&format!("enemy{}", i)) {
                let (tx, ty) = ((e.x / 16.0).floor() as i32, ((e.y - 1.0) / 16.0).floor() as i32);
                if let Some(pth) = reach(tx, ty) {
                    cands.push((Target::Enemy(i), pth));
                }
            }
        }
        if cands.is_empty() {
            break;
        }
        cands.sort_by_key(|c| c.1.len());
        let (tgt, pth) = cands.remove(0);
        let dbg = std::env::var_os("TOE_PT_DEBUG").is_some();
        if dbg {
            println!("  [{}] at {:?} -> {:?} via {} steps (busy={} mode_field={})", map, player_tile(g), tgt, pth.len(), g.busy(), matches!(g.mode, Mode::Field));
        }
        let ok = go(g, p, &pth, &tgt).await;
        if dbg {
            println!("     ok={} now at {:?} walk={:.1}", ok, player_tile(g), p.stats[p.chapter].walk_time);
        }
        let key = match &tgt {
            Target::Chest(id, ..) => id.clone(),
            Target::Npc(id, ..) => format!("{}/{}", map, id),
            Target::Enemy(i) => format!("enemy{}", i),
        };
        if !ok {
            notes.push(format!("got stuck walking to {:?}", tgt));
            skipped.insert(key);
        } else if let Target::Npc(..) = tgt {
            p.talked.insert(key);
        }
        heal_if_low(g);
    }
    // report what remains unreachable
    if g.map_id == map {
        let w = g.world.as_ref().unwrap();
        let (gw, gh, pass) = passable_grid(g);
        let prev = bfs(gw, gh, &pass, player_tile(g));
        let reachable = |x: i32, y: i32| [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| path_to(gw, &prev, player_tile(g), (x + dx, y + dy)).is_some());
        for c in &w.def.chests {
            if !g.party.flag(&format!("chest_{}", c.id)) {
                notes.push(format!("chest `{}` ({}) at {},{} not opened ({})", c.id, c.item, c.x, c.y, if reachable(c.x, c.y) { "reachable" } else { "unreachable from here (behind an event/gate?)" }));
            }
        }
        let alive = w.enemies.iter().filter(|e| e.alive).count();
        if alive > 0 {
            notes.push(format!("{} field monster(s) left (unreachable or behind events)", alive));
        }
    }
    let eq = auto_equip(g);
    if !eq.is_empty() {
        notes.push(eq.join(", "));
    }
    heal(g);
    p.note(format!(
        "- explored `{}`: {:.0}s walking, {} battles, levels {} -> {}, gold {} -> {}{}",
        map,
        p.stats[p.chapter].walk_time - t0,
        p.stats[p.chapter].battles - b0,
        lv0,
        levels(g),
        gold0,
        g.party.gold,
        if notes.is_empty() { String::new() } else { format!("\n  - {}", notes.join("\n  - ")) }
    ));
}

fn heal_if_low(g: &mut Game) {
    // a player would use tonics / a save lantern when someone is low
    let low = g.party.members.iter().any(|m| m.hp * 3 < m.stats().max_hp);
    if low {
        for it in ["megatonic", "hitonic", "tonic"] {
            while g.party.count(it) > 0 {
                let Some(m) = g.party.members.iter_mut().filter(|m| m.hp > 0).min_by_key(|m| m.hp * 100 / m.stats().max_hp.max(1)) else { break };
                if m.hp * 2 >= m.stats().max_hp {
                    break;
                }
                let amt = match item(it).use_fx {
                    Use::Heal(n) => n,
                    _ => 0,
                };
                m.hp = (m.hp + amt).min(m.stats().max_hp);
                g.party.add_item(it, -1);
            }
        }
        for m in &mut g.party.members {
            if m.hp <= 0 {
                m.hp = m.stats().max_hp / 3; // revived at a lantern
            }
        }
    }
}

/// Walk along `pth`, then act on the target. Returns false if stuck.
async fn go(g: &mut Game, p: &mut Pt, pth: &[(i32, i32)], tgt: &Target) -> bool {
    let map = g.map_id.clone();
    let mut i = 0;
    let mut stuck = 0.0;
    let mut last = (g.player.x, g.player.y);
    let mut battles_before = p.stats[p.chapter].battles;
    while i < pth.len() {
        if g.map_id != map {
            return true;
        }
        if g.battle.is_some() {
            run_battle(g, p).await;
            battles_before = p.stats[p.chapter].battles;
            if matches!(tgt, Target::Enemy(_)) {
                return true;
            }
            continue;
        }
        if let Target::Enemy(e) = tgt {
            let alive = g.world.as_ref().map(|w| w.enemies.get(*e).map(|x| x.alive).unwrap_or(false)).unwrap_or(false);
            if !alive {
                return true;
            }
        }
        let (cx, cy) = tile_center(pth[i].0, pth[i].1);
        let (dx, dy) = (cx - g.player.x, cy - g.player.y);
        if dx.abs() < 2.5 && dy.abs() < 2.5 {
            i += 1;
            continue;
        }
        let pad = BotPad { left: dx < -2.0, right: dx > 2.0, up: dx.abs() <= 2.0 && dy < -2.0, down: dx.abs() <= 2.0 && dy > 2.0, run: true, confirm: false };
        tick(g, p, Some(pad)).await;
        p.stats[p.chapter].walk_time += DT;
        let moved = ((g.player.x - last.0).powi(2) + (g.player.y - last.1).powi(2)).sqrt();
        last = (g.player.x, g.player.y);
        if moved < 0.05 && !g.busy() {
            stuck += DT;
            if stuck > 2.0 {
                if std::env::var_os("TOE_PT_DEBUG").is_some() {
                    let (x, y) = (g.player.x, g.player.y);
                    println!(
                        "     STUCK at ({:.1},{:.1}) pad={:?} blocked u/d/l/r={}/{}/{}/{} fade={:.2} ft={:.2} mode_field={} warp={} cam_target={} invuln={:.2}",
                        x, y, (pad.left, pad.right, pad.up, pad.down),
                        g.blocked(x, y - 2.0, "player"), g.blocked(x, y + 2.0, "player"), g.blocked(x - 2.0, y, "player"), g.blocked(x + 2.0, y, "player"),
                        g.fade, g.fade_target, matches!(g.mode, Mode::Field), g.pending_warp.is_some(), g.cam_target.is_some(), g.invuln
                    );
                }
                return false;
            }
        } else {
            stuck = 0.0;
        }
    }
    let _ = battles_before;
    // act on the target
    match tgt {
        Target::Chest(_, x, y) | Target::Npc(_, x, y) => {
            let (px, py) = player_tile(g);
            g.player.dir = if *y > py { 0 } else if *y < py { 1 } else if *x < px { 2 } else { 3 };
            let mut talked = false;
            for _ in 0..1200 {
                let pad = BotPad { confirm: true, ..Default::default() };
                tick(g, p, Some(pad)).await;
                if g.dialog.is_some() && !talked {
                    talked = true;
                    // let the first page finish typing before the snapshot
                    for _ in 0..50 {
                        g.bot = Some(BotPad::default());
                        g.update(DT);
                    }
                    if let Target::Npc(id, ..) = tgt {
                        capture(g, p, &format!("ch{} talk {} @{}", p.chapter, id, g.map_id));
                    }
                }
                if g.battle.is_some() {
                    run_battle(g, p).await;
                }
                if matches!(g.mode, Mode::Shop(_)) {
                    g.mode = Mode::Field; // shop UI is tested separately
                }
                let chest_done = if let Target::Chest(id, ..) = tgt { g.party.flag(&format!("chest_{}", id)) } else { false };
                if (talked || chest_done) && !g.busy() && g.dialog.is_none() {
                    // stop pressing confirm so we don't re-trigger the conversation
                    for _ in 0..6 {
                        tick(g, p, Some(BotPad::default())).await;
                    }
                    break;
                }
            }
        }
        Target::Enemy(e) => {
            // step into the monster to start the fight
            for _ in 0..150 {
                if g.battle.is_some() {
                    run_battle(g, p).await;
                    break;
                }
                let Some((ex, ey, alive)) = g.world.as_ref().and_then(|w| w.enemies.get(*e)).map(|en| (en.x, en.y, en.alive)) else { break };
                if !alive {
                    break;
                }
                let (dx, dy) = (ex - g.player.x, ey - g.player.y);
                let pad = BotPad { left: dx < -1.0, right: dx > 1.0, up: dy < -1.0, down: dy > 1.0, run: true, confirm: false };
                tick(g, p, Some(pad)).await;
                p.stats[p.chapter].walk_time += DT;
            }
            let still = g.world.as_ref().and_then(|w| w.enemies.get(*e)).map(|en| en.alive).unwrap_or(false);
            return !still;
        }
    }
    true
}

async fn run_battle(g: &mut Game, p: &mut Pt) {
    let form = g.battle.as_ref().map(|b| b.units.iter().filter(|u| u.enemy).map(|u| u.id.clone()).collect::<Vec<_>>().join("+")).unwrap_or_default();
    let lv = levels(g);
    let mut t = 0.0;
    let mut captured = false;
    let mut min_frac: f32 = 1.0;
    while g.battle.is_some() {
        tick(g, p, None).await;
        t += DT;
        if let Some(b) = &g.battle {
            for u in b.units.iter().filter(|u| !u.enemy) {
                min_frac = min_frac.min(u.hp as f32 / u.max_hp.max(1) as f32);
            }
        }
        if !captured && t > 2.5 {
            capture(g, p, &format!("ch{} battle {}", p.chapter, form));
            captured = true;
        }
        if matches!(g.mode, Mode::GameOver(_)) {
            break;
        }
        if t > 900.0 {
            if let Some(b) = &g.battle {
                let st: Vec<String> = b.units.iter().map(|u| format!("{}:{}/{} atb{:.0} stun{:.1} alive{}", u.id, u.hp, u.max_hp, u.atb, u.stun, u.alive)).collect();
                p.note(format!("  stuck battle state: {} | mode {}", st.join(", "), g.debug_state()));
            }
            p.note(format!("- **[blocker] battle {} never ended**", form));
            g.battle = None;
            break;
        }
    }
    p.stats[p.chapter].battles += 1;
    let lost = matches!(g.mode, Mode::GameOver(_));
    p.battle_log.push(format!("ch{} | {} | Lv {} | {:.0}s | {} | lowest HP {:.0}%", p.chapter, form, lv, t, if lost { "LOST" } else { "won" }, min_frac * 100.0));
    if lost {
        p.stats[p.chapter].losses += 1;
        p.note(format!("- **[balance] party wiped by field battle {} at levels {}**", form, lv));
        g.mode = Mode::Field;
        g.battle = None;
        heal(g);
    }
}

/// Equip the best weapon/armor/accessory the party owns (chest finds), like a player would.
fn auto_equip(g: &mut Game) -> Vec<String> {
    let mut out = vec![];
    let score = |i: &Item| match i.slot {
        Slot::Weapon => i.atk * 2 + i.mag * 2,
        Slot::Armor => i.def + i.mdef,
        _ => i.atk + i.mag + i.def + i.mdef + i.spd * 4 + i.hp / 10,
    };
    for k in 0..g.party.members.len() {
        let id = g.party.members[k].id.clone();
        for slot in [Slot::Weapon, Slot::Armor, Slot::Accessory] {
            let cur_id = match slot {
                Slot::Weapon => g.party.members[k].weapon.clone(),
                Slot::Armor => g.party.members[k].armor.clone(),
                _ => g.party.members[k].acc.clone(),
            };
            let cur = if cur_id.is_empty() { -1 } else { score(&item(&cur_id)) };
            let owned: Vec<String> = g.party.inv.keys().cloned().collect();
            let best = owned
                .iter()
                .map(|o| item(o))
                .filter(|i| i.slot == slot && (slot != Slot::Weapon || i.who == id) && g.party.count(i.id) > 0)
                .max_by_key(|i| score(i));
            if let Some(b) = best {
                if score(&b) > cur {
                    g.party.add_item(b.id, -1);
                    if !cur_id.is_empty() {
                        g.party.add_item(&cur_id, 1);
                    }
                    match slot {
                        Slot::Weapon => g.party.members[k].weapon = b.id.to_string(),
                        Slot::Armor => g.party.members[k].armor = b.id.to_string(),
                        _ => g.party.members[k].acc = b.id.to_string(),
                    }
                    out.push(format!("{} equips {}", id, b.name));
                }
            }
        }
    }
    out
}

fn smart_shop(g: &mut Game, shop_id: &str) -> Vec<String> {
    let stock: Vec<Item> = shop(shop_id).into_iter().map(item).collect();
    let mut bought = vec![];
    let score_w = |i: &Item| i.atk * 2 + i.mag * 2;
    let score_a = |i: &Item| i.def + i.mdef;
    for k in 0..g.party.members.len() {
        let id = g.party.members[k].id.clone();
        let cur_w = item(&g.party.members[k].weapon);
        if let Some(best) = stock.iter().filter(|i| i.slot == Slot::Weapon && i.who == id && score_w(i) > score_w(&cur_w) && i.price <= g.party.gold).max_by_key(|i| score_w(i)) {
            g.party.gold -= best.price;
            g.party.members[k].weapon = best.id.to_string();
            bought.push(best.name.to_string());
        }
        let cur_a = item(&g.party.members[k].armor);
        if let Some(best) = stock.iter().filter(|i| i.slot == Slot::Armor && score_a(i) > score_a(&cur_a) && i.price <= g.party.gold).max_by_key(|i| score_a(i)) {
            g.party.gold -= best.price;
            g.party.members[k].armor = best.id.to_string();
            bought.push(best.name.to_string());
        }
    }
    for k in 0..g.party.members.len() {
        if g.party.members[k].acc.is_empty() {
            if let Some(best) = stock.iter().filter(|i| i.slot == Slot::Accessory && i.price <= g.party.gold / 2).max_by_key(|i| i.price) {
                g.party.gold -= best.price;
                g.party.members[k].acc = best.id.to_string();
                bought.push(best.name.to_string());
            }
        }
    }
    for it in stock.iter().filter(|i| i.slot == Slot::Consumable) {
        let want = match it.use_fx {
            Use::Heal(_) => 5,
            Use::Revive(_) => 2,
            Use::Mp(_) => 3,
            _ => 0,
        };
        while g.party.count(it.id) < want && g.party.gold >= it.price * 3 {
            g.party.gold -= it.price;
            g.party.add_item(it.id, 1);
        }
    }
    bought
}

// ---------------------------------------------------------------------- captures & summary

fn capture(g: &Game, p: &mut Pt, label: &str) {
    if p.caps.len() >= 420 {
        return;
    }
    draw_frame(g, &p.rt);
    set_camera(&screen_cam(&p.rt));
    let f = &g.assets.font;
    let w = f.width(label) + 6.0;
    fill(0.0, vh() - 11.0, w, 11.0, Color::new(0.0, 0.0, 0.0, 0.75));
    f.draw(label, 3.0, vh() - 10.0, hex("#ffe070"));
    set_default_camera();
    let img = p.rt.texture.get_texture_data();
    let (iw, ih) = (img.width as usize, img.height as usize);
    let mut b = img.bytes.clone();
    for y in 0..ih {
        b[y * iw * 4..(y + 1) * iw * 4].copy_from_slice(&img.bytes[(ih - 1 - y) * iw * 4..(ih - y) * iw * 4]);
    }
    for px in b.chunks_mut(4) {
        px[3] = 255;
    }
    p.caps.push(Cap { label: label.to_string(), img: Image { bytes: b, width: img.width, height: img.height } });
}

fn write_sheets(p: &Pt, dir: &str) {
    let (cols, rows) = (4usize, 3usize);
    let mut index = vec![];
    for (si, chunk) in p.caps.chunks(cols * rows).enumerate() {
        let (iw, ih) = (chunk[0].img.width as usize, chunk[0].img.height as usize);
        let (sw, sh) = (cols * (iw + 4) + 4, rows * (ih + 4) + 4);
        let mut bytes = vec![20u8; sw * sh * 4];
        for px in bytes.chunks_mut(4) {
            px[3] = 255;
        }
        for (k, c) in chunk.iter().enumerate() {
            let (ox, oy) = (4 + (k % cols) * (iw + 4), 4 + (k / cols) * (ih + 4));
            for y in 0..ih {
                let src = &c.img.bytes[y * iw * 4..(y + 1) * iw * 4];
                let dy = oy + y;
                bytes[(dy * sw + ox) * 4..(dy * sw + ox + iw) * 4].copy_from_slice(src);
            }
            index.push(format!("sheet_{:02} #{:2}: {}", si, k, c.label));
        }
        Image { bytes, width: sw as u16, height: sh as u16 }.export_png(&format!("{}/sheet_{:02}.png", dir, si));
    }
    std::fs::write(format!("{}/sheets.txt", dir), index.join("\n")).ok();
}

fn summary(g: &Game, p: &mut Pt) {
    p.note("\n## 3. Battles\n");
    p.note("chapter | enemies | party levels | duration | result | lowest HP");
    let log = p.battle_log.clone();
    for l in &log {
        p.note(format!("- {}", l));
    }
    p.note("\n## 4. Time per chapter (game time of the bot + estimated human overhead)\n");
    let mut total = 0.0;
    for c in 1..=4 {
        let s = &p.stats[c];
        // humans: ~1.6x slower walking (exploring, backtracking), ~12s of menu choices per battle,
        // reading at ~14 characters/second
        let human = s.walk_time * 1.6 + s.battle_time + s.battles as f32 * 12.0 + s.story_time * 0.5 + s.dialog_chars as f32 / 14.0;
        total += human;
        let line = format!(
            "- Chapter {}: {} battles ({} lost), bot {:.0} min (walk {:.0}, battle {:.0}, story {:.0}), dialogue {} chars → **estimated human time ≈ {:.0} min**",
            c,
            s.battles,
            s.losses,
            (s.walk_time + s.battle_time + s.story_time) / 60.0,
            s.walk_time / 60.0,
            s.battle_time / 60.0,
            s.story_time / 60.0,
            s.dialog_chars,
            human / 60.0
        );
        p.note(line);
    }
    p.note(format!("- **Whole game ≈ {:.1} hours** (final levels {}, gold {})", total / 3600.0, levels(g), g.party.gold));
}

#[cfg(test)]
mod tests {
    #[test]
    fn content_refers_only_to_things_that_exist() {
        let issues = super::static_issues(None);
        assert!(issues.is_empty(), "\n{}", issues.join("\n"));
    }
}
