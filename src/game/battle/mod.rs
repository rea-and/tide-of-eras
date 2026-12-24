//! In-place ATB battle system with single and dual techs.
use crate::art::assets::Assets;
use crate::engine::audio::Audio;
use crate::content::data::*;
use crate::engine::gfx::*;
use crate::engine::input::Input;
use crate::game::party::*;
use crate::engine::ui;
use macroquad::prelude::*;
use std::collections::VecDeque;

mod action;
mod ai;
mod draw;
mod menu;

pub fn ui_h() -> f32 {
    if is_wide() { 56.0 } else { 66.0 }
}
fn play_h() -> f32 {
    vh() - ui_h()
}
/// Convert a formation coordinate (authored on a 320-wide grid) to screen space.
pub fn form_pos(x: f32, y: f32) -> (f32, f32) {
    let nx = x / 320.0;
    let ny = ((y - 40.0) / 100.0).clamp(0.0, 1.0);
    (nx * vw(), 26.0 + ny * (play_h() - 34.0))
}
fn hero_slot(i: usize) -> (f32, f32) {
    let (nx, ny) = match i {
        0 => (0.30, 0.55),
        1 => (0.17, 0.22),
        _ => (0.17, 0.88),
    };
    (nx * vw(), 26.0 + ny * (play_h() - 34.0))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Idle,
    Walk,
    Swing,
    Cast,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub enemy: bool,
    pub id: String,
    /// sprite id (enemies) and colour tint
    pub art: String,
    pub tint: Color,
    pub name: String,
    pub member: Option<usize>,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub pow: i32,
    pub def: i32,
    pub mag: i32,
    pub mdef: i32,
    pub spd: i32,
    pub atb: f32,
    pub x: f32,
    pub y: f32,
    pub hx: f32,
    pub hy: f32,
    pub alive: bool,
    pub fade: f32,
    pub flash: f32,
    pub poison: bool,
    pub stun: f32,
    pub guard: f32,
    pub atk_up: f32,
    pub weak: Vec<(Elem, f32)>,
    pub flying: bool,
    pub turns: i32,
    pub charging: bool,
    pub dead_turns: i32,
    pub used_heal: bool,
    pub xp: i32,
    pub gold: i32,
    pub drop: Option<(&'static str, f32)>,
    pub pose: Pose,
    pub hop: f32,
    pub face_left: bool,
}

impl Unit {
    fn elem_mult(&self, e: Elem) -> f32 {
        self.weak.iter().find(|w| w.0 == e).map(|w| w.1).unwrap_or(1.0)
    }
    fn ready(&self) -> bool {
        self.alive && self.atb >= 100.0 && self.stun <= 0.0
    }
}

#[derive(Clone, Debug)]
pub enum Kind {
    Attack,
    Tech(Tech),
    Item(String),
    Skill(&'static str),
}

#[derive(Clone, Debug)]
pub struct Action {
    pub actor: usize,
    pub partner: Option<usize>,
    /// second partner (triple tech)
    pub partner2: Option<usize>,
    pub kind: Kind,
    pub targets: Vec<usize>,
}

struct Running {
    act: Action,
    t: f32,
    dur: f32,
    impact: f32,
    hit_done: bool,
    melee: bool,
    fx: &'static str,
}

#[derive(Clone, Debug)]
enum Menu {
    Root(usize),
    Techs(usize, Vec<Tech>),
    Items(usize, Vec<String>),
    Target { kind: Kind, partner: Option<usize>, partner2: Option<usize>, cands: Vec<usize>, cur: usize, all: bool, back: Box<Menu> },
}

struct Popup {
    x: f32,
    y: f32,
    text: String,
    col: Color,
    t: f32,
    /// tag line ("Weak!") drawn above the number
    small: bool,
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max: f32,
    col: Color,
    size: f32,
    grav: f32,
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Outcome {
    Running,
    Won,
    Lost,
    Fled,
}

enum Phase {
    Intro(f32),
    Main,
    Victory(f32),
    Defeat(f32),
    Fled(f32),
}

const COMMANDS: [&str; 5] = ["Attack", "Tech", "Item", "Wait", "Flee"];
const CMD_TECH: usize = 1;
const CMD_ITEM: usize = 2;
const CMD_WAIT: usize = 3;

const HELP_WAIT: u8 = 1;
const HELP_ROOT: u8 = 2;
const HELP_TARGET: u8 = 4;

pub struct Battle {
    pub units: Vec<Unit>,
    music: &'static str,
    phase: Phase,
    ready: VecDeque<usize>,
    /// heroes with a full gauge holding their turn ("Wait") until another hero is ready
    waiting: Vec<usize>,
    menu: Option<(usize, Menu)>,
    queue: VecDeque<Action>,
    running: Option<Running>,
    popups: Vec<Popup>,
    parts: Vec<Particle>,
    pub boss: bool,
    msg: Option<(String, f32)>,
    rewards: Vec<String>,
    reward_idx: usize,
    pub cam: Vec2,
    t: f32,
    pub outcome: Outcome,
    rng: u32,
    pub shake: f32,
    /// white screen flash (triple tech)
    pub flash_t: f32,
    tutorial: bool,
    /// show a help line naming the buttons (the first few battles)
    pub help: bool,
    help_line: Vec<(&'static str, String)>,
    /// help lines the player no longer needs (bits: HELP_WAIT, HELP_ROOT, HELP_TARGET)
    help_learned: u8,
    pub auto: bool,
    /// strength of the light rim drawn around monsters (dark maps)
    pub rim: f32,
}

/// Build an enemy unit at formation position (`ex`,`ey` on the 320-wide grid).
fn enemy_unit(eid: &str, cam: Vec2, ex: f32, ey: f32) -> Unit {
    let d = enemy(eid);
    let (sx, sy) = form_pos(ex, ey);
    Unit {
        enemy: true,
        id: eid.to_string(),
        art: d.art.to_string(),
        tint: d.tint.map(|t| Color::new(t[0], t[1], t[2], 1.0)).unwrap_or(WHITE),
        name: d.name.to_string(),
        member: None,
        hp: d.hp,
        max_hp: d.hp,
        mp: 0,
        max_mp: 0,
        pow: d.pow,
        def: d.def,
        mag: d.mag,
        mdef: d.mdef,
        spd: d.spd,
        atb: 0.0,
        x: cam.x + sx,
        y: cam.y + sy,
        hx: cam.x + sx,
        hy: cam.y + sy,
        alive: true,
        fade: 1.0,
        flash: 0.0,
        poison: false,
        stun: 0.0,
        guard: 0.0,
        atk_up: 0.0,
        weak: d.weak.clone(),
        flying: d.flying,
        turns: 0,
        charging: false,
        dead_turns: 0,
        used_heal: false,
        xp: d.xp,
        gold: d.gold,
        drop: d.drop,
        pose: Pose::Idle,
        hop: 0.0,
        face_left: true,
    }
}

impl Battle {
    /// `cam` = world top-left of the view. `hero_pos` = current world positions of party actors, `enemy_origin` = encounter position.
    pub fn new(formation_id: &str, party: &Party, cam: Vec2, hero_pos: &[(f32, f32)], enemy_origin: (f32, f32), boss: bool, tutorial: bool) -> Self {
        let mut units = vec![];
        for (i, m) in party.members.iter().enumerate().take(3) {
            let s = m.stats();
            let (sx, sy) = hero_slot(i);
            let (fx, fy) = hero_pos.get(i).copied().unwrap_or((cam.x + sx, cam.y + sy));
            units.push(Unit {
                enemy: false,
                id: m.id.clone(),
                art: m.id.clone(),
                tint: WHITE,
                name: m.name().to_string(),
                member: Some(i),
                hp: m.hp,
                max_hp: s.max_hp,
                mp: m.mp,
                max_mp: s.max_mp,
                pow: s.pow,
                def: s.def,
                mag: s.mag,
                mdef: s.mdef,
                spd: s.spd,
                atb: 30.0 + i as f32 * 15.0,
                x: fx,
                y: fy,
                hx: cam.x + sx,
                hy: cam.y + sy,
                alive: m.hp > 0,
                fade: 1.0,
                flash: 0.0,
                poison: false,
                stun: 0.0,
                guard: 0.0,
                atk_up: 0.0,
                weak: vec![],
                flying: false,
                turns: 0,
                charging: false,
                dead_turns: 0,
                used_heal: false,
                xp: 0,
                gold: 0,
                drop: None,
                pose: Pose::Walk,
                hop: 0.0,
                face_left: false,
            });
        }
        for (k, (eid, ex, ey)) in formation(formation_id).into_iter().enumerate() {
            let mut u = enemy_unit(eid, cam, ex, ey);
            u.atb = 10.0 + k as f32 * 20.0;
            u.x = enemy_origin.0;
            u.y = enemy_origin.1;
            units.push(u);
        }
        // multiple same-name enemies get letters
        let names: Vec<String> = units.iter().map(|u| u.name.clone()).collect();
        for i in 0..units.len() {
            if units[i].enemy && names.iter().filter(|n| **n == names[i]).count() > 1 {
                let idx = names[..i].iter().filter(|n| **n == names[i]).count();
                units[i].name = format!("{} {}", crate::i18n::tr(&names[i]), (b'A' + idx as u8) as char);
            }
        }
        let music = formation_music(formation_id).unwrap_or(if boss { "boss" } else { "battle" });
        Battle {
            units,
            music,
            phase: Phase::Intro(0.0),
            ready: VecDeque::new(),
            waiting: vec![],
            menu: None,
            queue: VecDeque::new(),
            running: None,
            popups: vec![],
            parts: vec![],
            boss,
            msg: None,
            rewards: vec![],
            reward_idx: 0,
            cam,
            t: 0.0,
            outcome: Outcome::Running,
            rng: (0x1234567 ^ (miniquad::date::now() * 1000.0) as u64 as u32).max(1),
            shake: 0.0,
            flash_t: 0.0,
            tutorial,
            help: false,
            help_line: vec![],
            help_learned: 0,
            auto: false,
            rim: 0.0,
        }
    }

    /// Add an enemy mid-battle (summons). Reuses a dead slot of the same kind if there is one.
    fn spawn_enemy(&mut self, id: &str, fx: f32, fy: f32) {
        if let Some(k) = (0..self.units.len()).find(|&k| self.units[k].enemy && !self.units[k].alive && self.units[k].id == id) {
            let u = &mut self.units[k];
            u.alive = true;
            u.hp = u.max_hp;
            u.fade = 1.0;
            u.atb = 0.0;
            return;
        }
        let mut u = enemy_unit(id, self.cam, fx, fy);
        u.atb = 0.0;
        u.hop = 0.3;
        let same = self.units.iter().filter(|o| o.enemy && o.id == id).count();
        if same > 0 {
            u.name = format!("{} {}", crate::i18n::tr(&u.name), (b'A' + same as u8) as char);
        }
        self.units.push(u);
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 100000) as f32 / 100000.0
    }

    fn heroes(&self) -> Vec<usize> {
        (0..self.units.len()).filter(|&i| !self.units[i].enemy).collect()
    }

    fn living_enemies(&self) -> Vec<usize> {
        (0..self.units.len()).filter(|&i| self.units[i].enemy && self.units[i].alive).collect()
    }

    fn living_heroes(&self) -> Vec<usize> {
        (0..self.units.len()).filter(|&i| !self.units[i].enemy && self.units[i].alive).collect()
    }

    fn say(&mut self, s: impl Into<String>, secs: f32) {
        self.msg = Some((s.into(), secs));
    }

    fn popup(&mut self, i: usize, text: String, col: Color) {
        let u = &self.units[i];
        let h = if u.enemy { 20.0 } else { crate::art::chars::FH + 2.0 };
        // stack simultaneous numbers on the same unit so they don't overlap
        let stacked = self.popups.iter().filter(|p| !p.small && p.t < 0.3 && (p.x - u.x).abs() < 1.0).count() as f32;
        self.popups.push(Popup { x: u.x, y: u.y - h - stacked * 9.0, text, col, t: 0.0, small: false });
    }

    fn popup_small(&mut self, i: usize, text: String, col: Color) {
        let u = &self.units[i];
        let h = if u.enemy { 20.0 } else { crate::art::chars::FH + 2.0 };
        self.popups.push(Popup { x: u.x, y: u.y - h - 11.0, text, col, t: 0.0, small: true });
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, col: Color, speed: f32, life: f32, grav: f32, size: f32) {
        for _ in 0..n {
            let a = self.rand() * std::f32::consts::TAU;
            let s = speed * (0.4 + self.rand() * 0.8);
            let l = life * (0.6 + self.rand() * 0.6);
            self.parts.push(Particle { x, y, vx: a.cos() * s, vy: a.sin() * s, life: l, max: l, col, size, grav });
        }
    }

    pub fn update(&mut self, dt: f32, inp: &Input, party: &mut Party, audio: &Audio) {
        if self.help {
            // each hint retires as soon as the player has done that thing once
            match &self.menu {
                Some((_, Menu::Root(_))) if inp.confirm => self.help_learned |= HELP_ROOT,
                Some((_, Menu::Target { .. })) if inp.confirm => self.help_learned |= HELP_TARGET,
                _ => {}
            }
            if self.menu.is_some() {
                self.help_learned |= HELP_WAIT;
            }
            self.help_line = self.help_for(inp);
        }
        self.t += dt;
        self.shake = (self.shake - dt).max(0.0);
        self.flash_t = (self.flash_t - dt).max(0.0);
        for p in &mut self.popups {
            p.t += dt;
        }
        self.popups.retain(|p| p.t < 1.0);
        for p in &mut self.parts {
            p.life -= dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += p.grav * dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        if let Some((_, t)) = &mut self.msg {
            *t -= dt;
            if *t <= 0.0 {
                self.msg = None;
            }
        }
        for u in &mut self.units {
            u.flash = (u.flash - dt).max(0.0);
            u.hop = (u.hop - dt).max(0.0);
            if !u.alive && u.enemy {
                u.fade = (u.fade - dt * 2.0).max(0.0);
            }
        }

        match self.phase {
            Phase::Intro(t) => {
                let nt = t + dt;
                let k = (nt / 0.6).min(1.0);
                for u in &mut self.units {
                    u.x += (u.hx - u.x) * (k * 0.35).min(1.0);
                    u.y += (u.hy - u.y) * (k * 0.35).min(1.0);
                    if !u.enemy {
                        u.face_left = u.hx < u.x - 1.0;
                    }
                }
                if nt >= 0.75 {
                    for u in &mut self.units {
                        u.x = u.hx;
                        u.y = u.hy;
                        u.pose = Pose::Idle;
                        u.face_left = u.enemy;
                    }
                    self.phase = Phase::Main;
                    if self.tutorial {
                        self.say("When a hero's gauge fills, choose a command!", 3.5);
                    }
                } else {
                    self.phase = Phase::Intro(nt);
                }
            }
            Phase::Main => self.update_main(dt, inp, party, audio),
            Phase::Victory(t) => {
                let nt = t + dt;
                self.phase = Phase::Victory(nt);
                // all spoils are listed in one window; one confirm once they've all appeared
                let all_shown = nt > 0.4 + self.rewards.len() as f32 * 0.25;
                if all_shown && inp.confirm {
                    audio.sfx("confirm");
                    self.reward_idx = self.rewards.len();
                    self.outcome = Outcome::Won;
                } else if inp.confirm && nt > 0.5 {
                    // impatient players: reveal everything at once
                    self.phase = Phase::Victory(nt.max(0.4 + self.rewards.len() as f32 * 0.25));
                }
            }
            Phase::Defeat(t) => {
                let nt = t + dt;
                self.phase = Phase::Defeat(nt);
                if nt > 2.5 {
                    self.outcome = Outcome::Lost;
                }
            }
            Phase::Fled(t) => {
                let nt = t + dt;
                self.phase = Phase::Fled(nt);
                for u in &mut self.units {
                    if !u.enemy {
                        u.x -= 120.0 * dt;
                        u.pose = Pose::Walk;
                        u.face_left = true;
                    }
                }
                if nt > 0.8 {
                    self.outcome = Outcome::Fled;
                }
            }
        }
    }

    fn update_main(&mut self, dt: f32, inp: &Input, party: &mut Party, audio: &Audio) {
        // ATB fill (wait mode: paused while choosing or while an action plays)
        let paused = self.menu.is_some() || self.running.is_some() || !self.queue.is_empty();
        if !paused {
            let mut woke = false; // a hero became ready: those who chose to wait are up again too
            for i in 0..self.units.len() {
                let u = &mut self.units[i];
                if !u.alive {
                    continue;
                }
                if u.stun > 0.0 {
                    u.stun -= dt;
                    if !u.enemy && u.ready() && !self.ready.contains(&i) {
                        self.ready.push_back(i);
                        woke = true;
                    }
                    continue;
                }
                u.guard = (u.guard - dt).max(0.0);
                u.atk_up = (u.atk_up - dt).max(0.0);
                if u.atb < 100.0 {
                    u.atb = (u.atb + dt * (u.spd as f32 + 18.0) * 1.5).min(100.0);
                    if u.atb >= 100.0 {
                        if u.enemy {
                            let a = self.enemy_ai(i);
                            if let Some(a) = a {
                                self.queue.push_back(a);
                            }
                        } else if !self.ready.contains(&i) {
                            self.ready.push_back(i);
                            woke = true;
                        }
                    }
                }
            }
            if woke {
                self.end_waiting();
            }
            // poison ticks
            let tick = (self.t / 2.0).floor() != ((self.t - dt) / 2.0).floor();
            if tick {
                for i in 0..self.units.len() {
                    if self.units[i].alive && self.units[i].poison {
                        let d = (self.units[i].max_hp / 20).max(1);
                        self.damage(i, d, audio);
                        self.popup(i, d.to_string(), hex("#c080ff"));
                    }
                }
            }
        }

        // run current action
        if let Some(mut r) = self.running.take() {
            r.t += dt;
            self.animate(&r);
            if !r.hit_done && r.t >= r.impact {
                r.hit_done = true;
                self.apply(&r.act, party, audio);
            }
            if r.t >= r.dur {
                let a = r.act.actor;
                self.units[a].x = self.units[a].hx;
                self.units[a].y = self.units[a].hy;
                self.units[a].pose = Pose::Idle;
                self.units[a].face_left = self.units[a].enemy;
                for p in [r.act.partner, r.act.partner2].into_iter().flatten() {
                    self.units[p].x = self.units[p].hx;
                    self.units[p].y = self.units[p].hy;
                    self.units[p].pose = Pose::Idle;
                    self.units[p].face_left = false;
                }
                self.check_end(party, audio);
            } else {
                self.running = Some(r);
            }
            return;
        }
        // a side can be wiped out between actions (poison ticks): settle the battle right away,
        // otherwise enemies with no one left to target would wait forever
        if self.living_heroes().is_empty() || self.living_enemies().is_empty() {
            self.queue.clear();
            self.check_end(party, audio);
            return;
        }
        if let Some(act) = self.queue.pop_front() {
            self.start(act, audio);
            return;
        }
        // drop heroes that died, were stunned or lost their gauge
        self.ready.retain(|&i| self.units[i].ready());
        self.waiting.retain(|&i| self.units[i].alive && self.units[i].atb >= 100.0);
        if self.ready.is_empty() && self.waiting.iter().any(|&i| !self.can_wait(i)) {
            self.end_waiting(); // whoever they were waiting for is down
        }
        if self.menu.is_none() {
            if let Some(&h) = self.ready.front() {
                self.menu = Some((h, Menu::Root(0)));
            }
        }
        if self.menu.is_some() {
            if self.auto {
                self.auto_decide(party);
            } else {
                self.update_menu(inp, party, audio);
            }
        }
    }

    /// Holding a turn only makes sense while another living hero's gauge can still fill.
    fn can_wait(&self, h: usize) -> bool {
        self.living_heroes().into_iter().any(|k| k != h && !self.units[k].ready())
    }

    /// Everyone who chose "Wait" gets their turn back (after the heroes already in line).
    fn end_waiting(&mut self) {
        for i in std::mem::take(&mut self.waiting) {
            if self.units[i].ready() && !self.ready.contains(&i) {
                self.ready.push_back(i);
            }
        }
    }

    fn check_end(&mut self, party: &mut Party, audio: &Audio) {
        if self.living_heroes().is_empty() {
            self.phase = Phase::Defeat(0.0);
            self.menu = None;
            self.write_back(party);
            return;
        }
        if self.living_enemies().is_empty() {
            self.menu = None;
            self.ready.clear();
            self.waiting.clear();
            self.queue.clear();
            // rewards
            let xp: i32 = self.units.iter().filter(|u| u.enemy).map(|u| u.xp).sum();
            // catching your breath after a fight restores a little MP (keeps techs usable between lanterns)
            for u in self.units.iter_mut().filter(|u| !u.enemy && u.alive) {
                u.mp = (u.mp + (u.max_mp as f32 * 0.08).ceil() as i32).min(u.max_mp);
            }
            let gold: i32 = self.units.iter().filter(|u| u.enemy).map(|u| u.gold).sum();
            self.write_back(party);
            party.gold += gold;
            let mut lines = vec![crate::i18n::trf("Victory!  {} XP   {} Marks", &[&(xp).to_string(), &(gold).to_string()])];
            let drops: Vec<(&'static str, f32)> = self.units.iter().filter(|u| u.enemy).filter_map(|u| u.drop).collect();
            for (id, ch) in drops {
                if self.rand() < ch {
                    party.add_item(id, 1);
                    lines.push(crate::i18n::trf("Found {}!", &[item(id).name]));
                }
            }
            let mut lvl = false;
            for m in party.members.iter_mut().take(3) {
                let msgs = m.gain_xp(xp);
                if !msgs.is_empty() {
                    lvl = true;
                }
                lines.extend(msgs);
            }
            if lvl {
                audio.sfx("levelup");
            }
            self.rewards = lines;
            self.reward_idx = 0;
            self.phase = Phase::Victory(0.0);
            for u in &mut self.units {
                if !u.enemy && u.alive {
                    u.hop = 0.4;
                }
            }
        }
    }

    pub fn write_back(&self, party: &mut Party) {
        for u in &self.units {
            if let Some(m) = u.member {
                if let Some(pm) = party.members.get_mut(m) {
                    pm.hp = if u.alive { u.hp.max(1) } else { 0 };
                    pm.mp = u.mp.max(0);
                }
            }
        }
    }

    /// Dev tooling (screenshots): jump straight to a menu state.
    pub fn debug_menu(&mut self, which: &str, party: &Party) {
        for u in &mut self.units {
            u.x = u.hx;
            u.y = u.hy;
            u.pose = Pose::Idle;
            u.face_left = u.enemy;
            u.atb = if u.enemy { 40.0 } else { 100.0 };
        }
        self.phase = Phase::Main;
        let h = self.heroes()[0];
        self.ready = self.heroes().into();
        let menu = match which {
            "techs" => {
                let mut list = party.members[self.units[h].member.unwrap()].known_techs();
                for (d, _, _) in self.dual_techs(h, party) {
                    list.push(d);
                }
                let cur = list.iter().position(|t| t.partner2.is_some()).unwrap_or(list.len().saturating_sub(2));
                Menu::Techs(cur, list)
            }
            "target" => Menu::Target { kind: Kind::Attack, partner: None, partner2: None, cands: self.living_enemies(), cur: 0, all: false, back: Box::new(Menu::Root(0)) },
            "victory" => {
                self.rewards = vec!["Victory!  420 XP   380 Marks".into(), "Found Mega Tonic!".into(), "Wren reached Lv 21!".into(), "Sela learned Undine's Grace!".into()];
                for u in &mut self.units {
                    if u.enemy {
                        u.alive = false;
                        u.fade = 0.0;
                    }
                }
                self.phase = Phase::Victory(3.0);
                self.menu = None;
                return;
            }
            _ => Menu::Root(1),
        };
        self.menu = Some((h, menu));
    }

    pub fn music(&self) -> &'static str {
        self.music
    }

    pub fn victory_started(&self) -> bool {
        matches!(self.phase, Phase::Victory(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    struct Sim {
        b: Battle,
        party: Party,
        audio: Audio,
    }

    impl Sim {
        /// A level 12 party against enemies that can't be killed and can't hurt anyone.
        fn new(formation: &str) -> Sim {
            let mut party = Party::new_game();
            party.members = ["wren", "sela", "izzy"].iter().map(|i| Member::new(i, 12)).collect();
            party.flags.insert(TRIPLE_FLAG.into());
            let mut audio = Audio::empty();
            audio.enabled = false;
            let mut b = Battle::new(formation, &party, Vec2::ZERO, &[(0.0, 0.0); 3], (200.0, 90.0), false, false);
            for u in b.units.iter_mut().filter(|u| u.enemy) {
                (u.max_hp, u.hp, u.pow, u.mag) = (9_000_000, 9_000_000, 0, 0);
            }
            Sim { b, party, audio }
        }

        fn step(&mut self, f: impl FnOnce(&mut Input)) {
            let mut inp = Input::default();
            f(&mut inp);
            for u in self.b.units.iter_mut().filter(|u| !u.enemy && u.alive) {
                (u.hp, u.mp) = (u.max_hp, u.max_mp);
            }
            self.b.update(DT, &inp, &mut self.party, &self.audio);
        }

        /// Run until a hero's command menu opens; returns that hero.
        fn next_turn(&mut self) -> usize {
            for _ in 0..60 * 60 {
                if let Some((h, Menu::Root(_))) = self.b.menu {
                    return h;
                }
                self.step(|_| {});
            }
            panic!("no hero got a turn within a minute");
        }

        fn choose(&mut self, cmd: usize) {
            let h = self.next_turn();
            self.b.menu = Some((h, Menu::Root(cmd)));
            self.step(|i| i.confirm = true);
        }

        fn usable_combos(&self, h: usize, triple: bool) -> usize {
            self.b.dual_techs(h, &self.party).iter().filter(|(t, _, _)| t.partner2.is_some() == triple && self.b.tech_usable(h, t, &self.party)).count()
        }
    }

    #[test]
    fn waiting_once_makes_dual_techs_usable() {
        let mut s = Sim::new("crab1");
        let first = s.next_turn();
        s.choose(CMD_WAIT);
        let second = s.next_turn();
        assert_ne!(first, second);
        assert!(s.b.units[first].ready());
        assert!(s.usable_combos(second, false) > 0);
    }

    #[test]
    fn waiting_twice_makes_the_triple_tech_usable() {
        let mut s = Sim::new("crab1");
        s.choose(CMD_WAIT);
        // the second hero, then the first again: both hold on until the third is ready
        s.choose(CMD_WAIT);
        while s.b.heroes().iter().any(|&h| !s.b.units[h].ready()) {
            s.choose(CMD_WAIT);
        }
        let h = s.next_turn();
        assert_eq!(s.usable_combos(h, true), 1);
    }

    #[test]
    fn a_waiting_hero_gets_the_turn_back_if_the_others_fall() {
        let mut s = Sim::new("crab1");
        let first = s.next_turn();
        s.choose(CMD_WAIT);
        for h in s.b.heroes() {
            if h != first {
                s.b.units[h].alive = false;
            }
        }
        assert_eq!(s.next_turn(), first);
        // alone there is no one to wait for: the menu stays
        s.choose(CMD_WAIT);
        assert_eq!(s.next_turn(), first);
        assert!(s.b.waiting.is_empty());
    }

    #[test]
    fn stunned_heroes_act_only_after_the_stun() {
        let mut s = Sim::new("crab1");
        let first = s.next_turn();
        s.choose(CMD_WAIT);
        s.b.units[first].stun = 3.0;
        let second = s.next_turn();
        assert_ne!(first, second);
        assert!(!s.b.ready.contains(&first));
        assert_eq!(s.usable_combos(second, false), s.b.dual_techs(second, &s.party).iter().filter(|(t, p, _)| t.partner2.is_none() && *p != first && s.b.units[*p].ready()).count());
        // attacks all round until it is their turn again
        for _ in 0..40 {
            let h = s.next_turn();
            if h == first {
                assert!(s.b.units[first].stun <= 0.0);
                return;
            }
            s.choose(0);
            s.step(|i| i.confirm = true);
        }
        panic!("the stunned hero never got another turn");
    }

    #[test]
    fn bosses_cannot_be_fled() {
        let mut s = Sim::new("crab1");
        assert_eq!(s.b.commands().last(), Some(&"Flee"));
        s.b.boss = true;
        assert_eq!(s.b.commands().last(), Some(&"Wait"));
    }

    #[test]
    fn same_kind_enemies_get_letters() {
        let s = Sim::new("eel3");
        let names: Vec<&str> = s.b.units.iter().filter(|u| u.enemy).map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["Spine Eel A", "Spine Eel B", "Spine Eel C"]);
    }
}
