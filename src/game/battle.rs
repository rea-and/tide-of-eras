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
        self.alive && self.atb >= 100.0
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

const HELP_WAIT: u8 = 1;
const HELP_ROOT: u8 = 2;
const HELP_TARGET: u8 = 4;

pub struct Battle {
    pub units: Vec<Unit>,
    music: &'static str,
    phase: Phase,
    ready: VecDeque<usize>,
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

/// Text with a 1px dark outline (damage numbers).
fn outlined(f: &crate::engine::font::Font, text: &str, x: f32, y: f32, col: Color) {
    let k = Color::new(0.04, 0.04, 0.1, col.a);
    let (x, y) = (x.round(), y.round());
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0)] {
        f.draw_center(text, x + dx, y + dy, k);
    }
    f.draw_center(text, x, y, col);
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
                units[i].name = format!("{} {}", names[i], (b'A' + idx as u8) as char);
            }
        }
        let music = formation_music(formation_id).unwrap_or(if boss { "boss" } else { "battle" });
        Battle {
            units,
            music,
            phase: Phase::Intro(0.0),
            ready: VecDeque::new(),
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
            rng: 0x1234567 ^ (get_time() * 1000.0) as u32,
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
            u.name = format!("{} {}", u.name, (b'A' + same as u8) as char);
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

    // ------------------------------------------------------------------ update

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
            for i in 0..self.units.len() {
                let u = &mut self.units[i];
                if !u.alive {
                    continue;
                }
                if u.stun > 0.0 {
                    u.stun -= dt;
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
                        }
                    }
                }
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
        // drop ready heroes that died
        self.ready.retain(|&i| self.units[i].alive && self.units[i].atb >= 100.0);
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

    fn enemy_ai(&mut self, i: usize) -> Option<Action> {
        let heroes = self.living_heroes();
        if heroes.is_empty() {
            return None;
        }
        let r = self.rand();
        let target = heroes[(self.rand() * heroes.len() as f32) as usize % heroes.len()];
        let id = self.units[i].id.clone();
        self.units[i].turns += 1;
        let turns = self.units[i].turns;
        let hp_frac = self.units[i].hp as f32 / self.units[i].max_hp as f32;
        let all = heroes.clone();
        let single = vec![target];
        let skill: (&'static str, Vec<usize>) = match id.as_str() {
            "gullhawk" if r < 0.35 => ("Dive", single),
            "tidejelly" if r < 0.4 => ("Sting", single),
            "shellback" if r < 0.25 && self.units[i].guard <= 0.0 => ("Shell Guard", vec![i]),
            "mossback" if r < 0.35 => ("Tongue Lash", single),
            "thornling" if r < 0.3 => ("Bramble Burst", all),
            "acolyte" if r < 0.45 => ("Brine Hex", single),
            "wisp" if r < 0.5 => ("Lure Glow", all),
            "reefcrab" if r < 0.35 => ("Crush", single),
            "spineel" if r < 0.4 => ("Venom Bite", single),
            "coralgolem" if hp_frac < 0.5 && r < 0.4 => ("Coral Mend", vec![i]),
            "coralgolem" if r < 0.35 => ("Coral Slam", single),
            "hask" => {
                if hp_frac < 0.4 && !self.units[i].used_heal {
                    self.units[i].used_heal = true;
                    ("Dark Tide", vec![i])
                } else if r < 0.35 {
                    ("Hollow Toll", all)
                } else if r < 0.65 {
                    ("Drown", single)
                } else {
                    ("Attack", single)
                }
            }
            "gorrak_body" | "echo_gorrak_body" => {
                // regrow claws that have been dead for a while
                let claw = if id == "gorrak_body" { "gorrak_claw" } else { "echo_gorrak_claw" };
                let dead_claw = (0..self.units.len()).find(|&k| self.units[k].id == claw && !self.units[k].alive && self.units[k].dead_turns >= 2);
                for k in 0..self.units.len() {
                    if self.units[k].id == claw && !self.units[k].alive {
                        self.units[k].dead_turns += 1;
                    }
                }
                if self.units[i].charging {
                    self.units[i].charging = false;
                    ("Maw Crush", all)
                } else if let Some(k) = dead_claw {
                    ("Regrow", vec![k])
                } else if turns % 4 == 3 {
                    self.units[i].charging = true;
                    ("Gape", vec![i])
                } else if r < 0.5 {
                    ("Tidal Surge", all)
                } else {
                    ("Abyssal Roar", all)
                }
            }
            "gorrak_claw" | "echo_gorrak_claw" if r < 0.4 => ("Clamp", single),
            "gorrak_claw" | "echo_gorrak_claw" => ("Pincer", single),
            "glass_matriarch" => {
                if hp_frac < 0.4 && !self.units[i].used_heal {
                    self.units[i].used_heal = true;
                    ("Crystal Mend", vec![i])
                } else if r < 0.35 {
                    ("Shard Rain", all)
                } else {
                    ("Glass Bite", single)
                }
            }
            "lamp_specter" => {
                if turns % 4 == 3 {
                    ("Lightless", single)
                } else if r < 0.4 {
                    ("Cold Lantern", all)
                } else {
                    ("Keeper's Grief", single)
                }
            }
            // ------------------------------------------------ chapter 2
            "cinderling" if r < 0.5 => ("Flicker Burn", single),
            "ashhound" | "echo_hound" if r < 0.2 && self.units[i].atk_up <= 0.0 => ("Howl", vec![i]),
            "ashhound" | "echo_hound" if r < 0.55 => ("Ash Fang", single),
            "magmaslug" if r < 0.45 => ("Magma Spit", single),
            "obsidian_golem" | "echo_pyre" if r < 0.25 && self.units[i].guard <= 0.0 => ("Harden", vec![i]),
            "obsidian_golem" | "echo_pyre" if r < 0.55 => ("Obsidian Smash", single),
            "forge_imp" if r < 0.3 => ("Fire Toss", all),
            "forge_imp" if r < 0.6 => ("Tong Pinch", single),
            "scorchwing" if r < 0.45 => ("Searing Dive", single),
            "ember_wisp" if r < 0.5 => ("Lure Glow", all),
            "ash_acolyte" if r < 0.3 => ("Hollow Toll", all),
            "ash_acolyte" if r < 0.65 => ("Ash Hex", single),
            "cinderjaw" => {
                if hp_frac < 0.4 && !self.units[i].used_heal {
                    self.units[i].used_heal = true;
                    ("Rekindle", vec![i])
                } else if r < 0.35 {
                    ("Ember Breath", all)
                } else {
                    ("Cinder Maul", single)
                }
            }
            "pyraxis_body" => {
                let dead_vent = (0..self.units.len()).find(|&k| self.units[k].id == "pyraxis_vent" && !self.units[k].alive && self.units[k].dead_turns >= 3);
                for k in 0..self.units.len() {
                    if self.units[k].id == "pyraxis_vent" && !self.units[k].alive {
                        self.units[k].dead_turns += 1;
                    }
                }
                if self.units[i].charging {
                    self.units[i].charging = false;
                    ("Eruption", all)
                } else if let Some(k) = dead_vent {
                    ("Rekindle Vent", vec![k])
                } else if turns % 4 == 3 {
                    self.units[i].charging = true;
                    ("Gather Heat", vec![i])
                } else if r < 0.5 {
                    ("Lava Wave", all)
                } else {
                    ("Molten Coil", single)
                }
            }
            "pyraxis_vent" => ("Fire Spout", single),
            // ------------------------------------------------ chapter 3
            "frostfang" if r < 0.45 => ("Frost Bite", single),
            "rimewisp" if r < 0.5 => ("Chill Glow", all),
            "icebeetle" if r < 0.2 && self.units[i].guard <= 0.0 => ("Shell Guard", vec![i]),
            "icebeetle" if r < 0.55 => ("Horn Ram", single),
            "clock_sentry" if r < 0.3 => ("Gear Volley", all),
            "clock_sentry" if r < 0.65 => ("Piston Strike", single),
            "snowwraith" if r < 0.45 => ("Whiteout", all),
            "glacier_golem" | "echo_frost" if hp_frac < 0.5 && !self.units[i].used_heal => {
                self.units[i].used_heal = true;
                ("Refreeze", vec![i])
            }
            "glacier_golem" | "echo_frost" if r < 0.45 => ("Glacier Slam", single),
            "frost_crab" if r < 0.4 => ("Crush", single),
            "frozen_imp" if r < 0.35 => ("Ice Toss", all),
            "frozen_imp" if r < 0.65 => ("Tong Pinch", single),
            "rime_acolyte" if r < 0.3 => ("Hollow Toll", all),
            "rime_acolyte" if r < 0.65 => ("Frost Hex", single),
            "frostwarden" => {
                if hp_frac < 0.45 && !self.units[i].used_heal {
                    self.units[i].used_heal = true;
                    ("Refreeze", vec![i])
                } else if r < 0.35 {
                    ("Avalanche", all)
                } else {
                    ("Glacier Slam", single)
                }
            }
            "rime_colossus" => {
                if self.units[i].charging {
                    self.units[i].charging = false;
                    ("Steam Vent", all)
                } else if turns % 4 == 2 {
                    self.units[i].charging = true;
                    ("Overheat", vec![i])
                } else if r < 0.45 {
                    ("Frost Cannon", single)
                } else {
                    ("Piston Crush", single)
                }
            }
            "colossus_arm" if r < 0.4 => ("Freeze Ray", single),
            "colossus_arm" => ("Piston Punch", single),
            // ------------------------------------------------ chapter 4
            "hollow_shade" if r < 0.2 && self.units[i].guard <= 0.0 => ("Fade", vec![i]),
            "hollow_shade" if r < 0.6 => ("Shadow Claw", single),
            "echo_knight" if r < 0.2 && self.units[i].guard <= 0.0 => ("Guard Stance", vec![i]),
            "echo_knight" if r < 0.6 => ("Echo Cleave", single),
            "voidray" if r < 0.5 => ("Starfall", all),
            "time_eater" if r < 0.45 => ("Devour Moment", single),
            "bell_wraith" if r < 0.5 => ("Dirge", all),
            "echo_golem" if r < 0.45 => ("Coral Slam", single),
            "echo_acolyte" if r < 0.45 => ("Drown", single),
            "vesper" => {
                if hp_frac < 0.5 && !self.units[i].used_heal {
                    self.units[i].used_heal = true;
                    ("Choir of Bells", vec![i])
                } else if r < 0.3 {
                    ("Silent Toll", all)
                } else if r < 0.5 {
                    ("Unwind", single)
                } else if r < 0.8 {
                    ("Hollow Lantern", single)
                } else {
                    ("Attack", single)
                }
            }
            "hollow_tide" => {
                let dead_hand = (0..self.units.len()).find(|&k| self.units[k].id == "hollow_hand" && !self.units[k].alive && self.units[k].dead_turns >= 5);
                for k in 0..self.units.len() {
                    if self.units[k].id == "hollow_hand" && !self.units[k].alive {
                        self.units[k].dead_turns += 1;
                    }
                }
                if self.units[i].charging {
                    self.units[i].charging = false;
                    ("Erase", all)
                } else if let Some(k) = dead_hand {
                    ("Reach", vec![k])
                } else if turns % 4 == 3 {
                    self.units[i].charging = true;
                    ("Gather Dark", vec![i])
                } else if r < 0.55 {
                    ("Tide of Nothing", all)
                } else {
                    ("Undertow", single)
                }
            }
            "hollow_hand" if r < 0.45 => ("Grasp", single),
            "hollow_hand" => ("Pull", single),
            _ => ("Attack", single),
        };
        Some(Action { actor: i, partner: None, partner2: None, kind: Kind::Skill(skill.0), targets: skill.1 })
    }

    fn start(&mut self, act: Action, audio: &Audio) {
        let a = act.actor;
        if !self.units[a].alive {
            return;
        }
        // re-target dead targets
        let mut act = act;
        let enemy_side = self.units[a].enemy;
        act.targets.retain(|&t| self.units[t].alive || matches!(&act.kind, Kind::Tech(t2) if t2.target == Target::AllyKO) || matches!(&act.kind, Kind::Item(id) if item(id).use_fx.revives()) || matches!(act.kind, Kind::Skill("Regrow" | "Rekindle Vent" | "Reach")));
        if act.targets.is_empty() {
            let pool = if enemy_side { self.living_heroes() } else { self.living_enemies() };
            let offensive = match &act.kind {
                Kind::Attack => true,
                Kind::Tech(t) => matches!(t.target, Target::Enemy | Target::Area | Target::Line | Target::AllEnemies),
                Kind::Skill(_) => true,
                Kind::Item(_) => false,
            };
            if offensive && !pool.is_empty() {
                act.targets = vec![pool[0]];
            } else if !offensive {
                act.targets = vec![a];
            } else {
                self.units[a].atb = 0.0;
                return;
            }
        }
        self.units[a].atb = 0.0;
        for p in [act.partner, act.partner2].into_iter().flatten() {
            self.units[p].atb = 0.0;
            self.ready.retain(|&x| x != p);
        }
        self.ready.retain(|&x| x != a);
        // costs
        if let Kind::Tech(t) = &act.kind {
            self.units[a].mp -= t.mp;
            if let Some(p) = act.partner {
                self.units[p].mp -= t.partner_mp;
            }
            if let Some(p) = act.partner2 {
                self.units[p].mp -= t.partner2_mp;
            }
        }
        let (name, melee, fx, dur, impact) = match &act.kind {
            Kind::Attack => {
                let fx = if self.units[a].enemy { "hit" } else { hero(&self.units[a].id).attack_fx };
                let melee = fx != "shot";
                (String::new(), melee, fx, if melee { 0.75 } else { 0.6 }, if melee { 0.38 } else { 0.35 })
            }
            Kind::Tech(t) => {
                let melee = matches!(t.effect, Effect::Phys(_)) && t.fx != "shot";
                let combo = t.partner.is_some();
                let triple = t.partner2.is_some();
                (t.name.to_string(), melee, t.fx, if triple { 2.2 } else if combo { 1.3 } else { 0.95 }, if triple { 1.5 } else if combo { 0.8 } else { 0.55 })
            }
            Kind::Item(id) => (item(id).name.to_string(), false, "heal", 0.7, 0.4),
            Kind::Skill(s) => {
                let s: &'static str = s;
                let (melee, fx) = match s {
                    "Attack" | "Dive" | "Sting" | "Tongue Lash" | "Crush" | "Venom Bite" | "Coral Slam" | "Pincer" | "Clamp" | "Ash Fang" | "Searing Dive"
                    | "Shadow Claw" | "Tong Pinch" | "Piston Punch" | "Grasp" | "Obsidian Smash" | "Glacier Slam" | "Cinder Maul" | "Molten Coil"
                    | "Piston Crush" | "Horn Ram" | "Piston Strike" | "Frost Bite" | "Echo Cleave" | "Devour Moment" | "Undertow" | "Glass Bite" => (true, "hit"),
                    "Shard Rain" => (false, "thorn"),
                    "Cold Lantern" => (false, "water"),
                    "Keeper's Grief" | "Lightless" => (false, "shade"),
                    "Crystal Mend" => (false, "heal"),
                    "Brine Hex" | "Drown" | "Tidal Surge" | "Chill Glow" | "Ice Toss" | "Whiteout" | "Frost Cannon" | "Freeze Ray" | "Frost Hex" => (false, "water"),
                    "Lure Glow" | "Hollow Toll" | "Abyssal Roar" | "Ash Hex" | "Dirge" | "Starfall" | "Silent Toll" | "Tide of Nothing" | "Hollow Lantern" | "Pull" | "Unwind" | "Erase" => (false, "shade"),
                    "Flicker Burn" | "Fire Spout" | "Fire Toss" | "Ember Breath" | "Magma Spit" | "Lava Wave" | "Eruption" | "Steam Vent" => (false, "fire"),
                    "Bramble Burst" | "Gear Volley" | "Avalanche" => (false, "thorn"),
                    "Maw Crush" => (false, "crush"),
                    "Shell Guard" | "Gape" | "Howl" | "Harden" | "Fade" | "Guard Stance" | "Gather Heat" | "Overheat" | "Gather Dark" | "Choir of Bells" => (false, "buff"),
                    "Coral Mend" | "Dark Tide" | "Regrow" | "Rekindle" | "Refreeze" | "Rekindle Vent" | "Reach" => (false, "heal"),
                    _ => (true, "hit"),
                };
                (if s == "Attack" { String::new() } else { s.to_string() }, melee, fx, if melee { 0.8 } else { 1.0 }, if melee { 0.42 } else { 0.6 })
            }
        };
        if !name.is_empty() {
            let who = match (act.partner, act.partner2) {
                (Some(p), Some(p2)) => format!("{}, {} & {}: {}", self.units[a].name, self.units[p].name, self.units[p2].name, name),
                (Some(p), None) => format!("{} & {}: {}", self.units[a].name, self.units[p].name, name),
                _ => name.clone(),
            };
            self.say(who, 1.4);
        }
        match name.as_str() {
            "Gape" => self.say("Gorrak opens its maw wide...!", 1.6),
            "Gather Heat" => self.say("Pyraxis draws the volcano's heat into itself...!", 1.8),
            "Overheat" => self.say("The Colossus's boiler shrieks...!", 1.6),
            "Gather Dark" => self.say("The Hollow Tide draws back like a wave...!", 1.8),
            _ => {}
        }
        if !melee {
            audio.sfx(match fx {
                "heal" => "heal",
                "buff" => "buff",
                _ => "magic",
            });
        }
        self.running = Some(Running { act, t: 0.0, dur, impact, hit_done: false, melee, fx });
    }

    fn animate(&mut self, r: &Running) {
        let a = r.act.actor;
        let t0 = r.act.targets.first().copied().unwrap_or(a);
        let (tx, ty) = (self.units[t0].hx, self.units[t0].hy);
        let me = &self.units[a];
        let (hx, hy) = (me.hx, me.hy);
        let dir = if me.enemy { 1.0 } else { -1.0 };
        let (gx, gy) = (tx + dir * 18.0, ty + 1.0);
        if r.melee {
            let p = r.t / r.dur;
            let (x, y, pose) = if p < 0.4 {
                let k = p / 0.4;
                (hx + (gx - hx) * k, hy + (gy - hy) * k, Pose::Walk)
            } else if p < 0.62 {
                (gx, gy, Pose::Swing)
            } else {
                let k = (p - 0.62) / 0.38;
                (gx + (hx - gx) * k, gy + (hy - gy) * k, Pose::Walk)
            };
            let u = &mut self.units[a];
            u.x = x;
            u.y = y;
            u.pose = pose;
            if !u.enemy {
                u.face_left = if p < 0.62 { gx < hx } else { hx < gx };
            }
        } else {
            let u = &mut self.units[a];
            u.pose = if r.t < r.impact { Pose::Cast } else { Pose::Idle };
            if u.enemy && r.t < 0.25 {
                u.hop = 0.05;
            }
        }
        for p in [r.act.partner, r.act.partner2].into_iter().flatten() {
            let pu = &mut self.units[p];
            pu.pose = if r.t < r.impact { Pose::Cast } else { Pose::Idle };
        }
        if r.fx == "triple" && r.t < r.impact {
            // three-colour vortex around the heroes
            let k = r.t / r.impact;
            for (n, col) in [(0.0, hex("#fff080")), (2.1, hex("#60c0ff")), (4.2, hex("#ff9a50"))] {
                let ang = self.t * 7.0 + n;
                let (cx, cy) = (self.units[a].x, self.units[a].y - 14.0);
                let rad = 26.0 * (1.0 - k) + 6.0;
                self.parts.push(Particle { x: cx + ang.cos() * rad, y: cy + ang.sin() * rad * 0.6, vx: 0.0, vy: -10.0, life: 0.35, max: 0.35, col, size: 2.0, grav: 0.0 });
            }
        }
        // casting sparkles
        if !r.melee && r.t < r.impact {
            let (x, y) = (self.units[a].x, self.units[a].y - 12.0);
            if self.rand() < 0.5 {
                let col = match r.fx {
                    "water" | "beacon" => hex("#60c0ff"),
                    "fire" | "steam" => hex("#ffa040"),
                    "spark" => hex("#fff080"),
                    "heal" => hex("#80ff90"),
                    "shade" | "crush" => hex("#a060ff"),
                    _ => hex("#ffffff"),
                };
                self.burst(x, y, 1, col, 20.0, 0.4, -30.0, 1.0);
            }
            if r.fx == "shot" || r.fx == "grapple" {
                // projectile
                let k = (r.t / r.impact).min(1.0);
                let px = self.units[a].x + (tx - self.units[a].x) * k;
                let py = self.units[a].y - 12.0 + (ty - 12.0 - (self.units[a].y - 12.0)) * k;
                self.parts.push(Particle { x: px, y: py, vx: 0.0, vy: 0.0, life: 0.06, max: 0.06, col: hex("#f0f0f0"), size: 2.0, grav: 0.0 });
            }
        }
    }

    fn damage(&mut self, i: usize, d: i32, audio: &Audio) {
        let u = &mut self.units[i];
        u.hp = (u.hp - d).max(0);
        u.flash = 0.3;
        if u.hp == 0 && u.alive {
            u.alive = false;
            u.atb = 0.0;
            u.poison = false;
            u.stun = 0.0;
            u.dead_turns = 0;
            if u.enemy {
                audio.sfx("enemy_die");
            }
            // a boss core takes its limbs/vents with it
            let parts = match u.id.as_str() {
                "gorrak_body" => "gorrak_claw",
                "echo_gorrak_body" => "echo_gorrak_claw",
                "pyraxis_body" => "pyraxis_vent",
                "rime_colossus" => "colossus_arm",
                "hollow_tide" => "hollow_hand",
                "vesper" => "bell_wraith",
                _ => "",
            };
            if !parts.is_empty() {
                for k in 0..self.units.len() {
                    if self.units[k].id == parts && self.units[k].alive {
                        let p = &mut self.units[k];
                        p.alive = false;
                        p.hp = 0;
                        p.atb = 0.0;
                        p.flash = 0.3;
                    }
                }
            }
        }
    }

    fn expand_targets(&self, act: &Action) -> Vec<usize> {
        let a = act.actor;
        match &act.kind {
            Kind::Tech(t) => match t.target {
                Target::Area => {
                    let c = act.targets[0];
                    let (cx, cy) = (self.units[c].hx, self.units[c].hy);
                    self.living_enemies().into_iter().filter(|&e| ((self.units[e].hx - cx).powi(2) + (self.units[e].hy - cy).powi(2)).sqrt() < 46.0).collect()
                }
                Target::Line => {
                    let c = act.targets[0];
                    let (ax, ay) = (self.units[a].hx, self.units[a].hy);
                    let (bx, by) = (self.units[c].hx, self.units[c].hy);
                    let (dx, dy) = (bx - ax, by - ay);
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    self.living_enemies()
                        .into_iter()
                        .filter(|&e| {
                            let (ex, ey) = (self.units[e].hx - ax, self.units[e].hy - ay);
                            let along = (ex * dx + ey * dy) / len;
                            let perp = (ex * dy - ey * dx).abs() / len;
                            along > 0.0 && perp < 18.0
                        })
                        .collect()
                }
                Target::AllEnemies => self.living_enemies(),
                Target::AllAllies => self.living_heroes(),
                _ => act.targets.clone(),
            },
            _ => act.targets.clone(),
        }
    }

    fn apply(&mut self, act: &Action, party: &mut Party, audio: &Audio) {
        let a = act.actor;
        let targets = self.expand_targets(act);
        match &act.kind {
            Kind::Attack => {
                let fx = if self.units[a].enemy { "hit" } else { hero(&self.units[a].id).attack_fx };
                for &t in &targets {
                    self.phys_hit(a, t, 1.0, false, fx, audio);
                }
            }
            Kind::Tech(tech) => {
                let tech = tech.clone();
                self.tech_fx(&tech, a, &targets);
                for &t in &targets {
                    match tech.effect {
                        Effect::Phys(m) => {
                            let mut mult = m;
                            if let Some(p) = act.partner {
                                mult *= 1.0 + self.units[p].pow as f32 / self.units[a].pow.max(1) as f32 * 0.3;
                            }
                            self.phys_hit_e(a, t, mult, tech.id == "bolt" || act.partner.is_some(), tech.fx, tech.elem, audio);
                        }
                        Effect::Magic(p) => {
                            let mag = match (act.partner, act.partner2) {
                                (Some(p1), Some(p2)) => (self.units[a].mag + self.units[p1].mag + self.units[p2].mag) as f32 * 0.6,
                                (Some(p1), None) => (self.units[a].mag + self.units[p1].mag) as f32 * 0.75,
                                _ => self.units[a].mag as f32,
                            };
                            self.magic_hit(t, p, mag, tech.elem, audio);
                            if let Some(Effect::Stun(ch)) = tech.extra {
                                if self.units[t].alive && self.rand() < ch {
                                    self.units[t].stun = 3.0;
                                    self.popup(t, "Stun".into(), hex("#ffe070"));
                                }
                            }
                        }
                        Effect::Heal(p) => {
                            let amt = (p + self.units[a].mag as f32 * 1.8) as i32;
                            self.heal(t, amt);
                        }
                        Effect::Revive(f) => {
                            if !self.units[t].alive {
                                let hp = (self.units[t].max_hp as f32 * f) as i32;
                                self.units[t].alive = true;
                                self.units[t].hp = hp.max(1);
                                self.units[t].atb = 0.0;
                                self.popup(t, hp.to_string(), ui::green());
                            }
                        }
                        Effect::GuardAll => {
                            self.units[t].guard = 25.0;
                            self.popup(t, "Guard".into(), ui::cyan());
                        }
                        Effect::SecondWind => {
                            let amt = self.units[t].max_hp * 3 / 10;
                            self.heal(t, amt);
                            self.units[t].atk_up = 25.0;
                        }
                        Effect::Stun(_) => {}
                        Effect::RallyAll => {
                            self.units[t].atk_up = 25.0;
                            self.popup(t, "Power Up".into(), ui::gold());
                        }
                        Effect::Haste => {
                            if self.units[t].alive && !self.units[t].enemy {
                                self.units[t].atb = 100.0;
                                self.units[t].stun = 0.0;
                                if !self.ready.contains(&t) {
                                    self.ready.push_back(t);
                                }
                                self.popup(t, "Haste".into(), ui::cyan());
                            }
                        }
                    }
                }
                audio.sfx(match tech.fx {
                    "spark" | "beacon" => "spark",
                    "water" => "water",
                    "fire" | "steam" => "fire",
                    "triple" => "bell",
                    "heal" => "heal",
                    "buff" => "buff",
                    "shot" | "grapple" => "shot",
                    _ => "slash",
                });
            }
            Kind::Item(id) => {
                party.add_item(id, -1);
                let fx = item(id).use_fx;
                if fx.all() {
                    for h in self.living_heroes() {
                        if let Use::HealAll(n) = fx {
                            self.heal(h, n);
                        }
                    }
                } else {
                    for &t in &targets {
                        match fx {
                            Use::Heal(n) => self.heal(t, n),
                            Use::Mp(n) => {
                                let u = &mut self.units[t];
                                u.mp = (u.mp + n).min(u.max_mp);
                                self.popup(t, format!("{} MP", n), ui::cyan());
                            }
                            Use::Cure => {
                                self.units[t].poison = false;
                                self.popup(t, "Cured".into(), ui::green());
                            }
                            Use::Revive(f) => {
                                if !self.units[t].alive {
                                    let hp = ((self.units[t].max_hp as f32 * f) as i32).max(1);
                                    self.units[t].alive = true;
                                    self.units[t].hp = hp;
                                    self.units[t].atb = 0.0;
                                    self.popup(t, hp.to_string(), ui::green());
                                }
                            }
                            Use::Full => {
                                if self.units[t].alive {
                                    let u = &mut self.units[t];
                                    u.hp = u.max_hp;
                                    u.mp = u.max_mp;
                                    self.popup(t, "Full".into(), ui::green());
                                }
                            }
                            _ => {}
                        }
                    }
                }
                audio.sfx("heal");
            }
            Kind::Skill(s) => {
                let s: &'static str = s;
                for &t in &targets {
                    match s {
                        "Attack" | "Pincer" => self.phys_hit(a, t, 1.0, false, "hit", audio),
                        "Dive" => self.phys_hit(a, t, 1.35, false, "hit", audio),
                        "Tongue Lash" => self.phys_hit(a, t, 1.25, false, "hit", audio),
                        "Crush" => self.phys_hit(a, t, 1.5, false, "hit", audio),
                        "Coral Slam" => self.phys_hit(a, t, 1.4, false, "hit", audio),
                        "Sting" | "Venom Bite" => {
                            self.phys_hit(a, t, if s == "Sting" { 0.8 } else { 1.1 }, false, "hit", audio);
                            if self.units[t].alive && self.rand() < 0.45 && !self.units[t].poison {
                                self.units[t].poison = true;
                                self.popup(t, "Poison".into(), hex("#c080ff"));
                                audio.sfx("poison");
                            }
                        }
                        "Clamp" => {
                            self.phys_hit(a, t, 0.9, false, "hit", audio);
                            if self.units[t].alive && self.rand() < 0.4 {
                                self.units[t].stun = 2.5;
                                self.popup(t, "Stun".into(), hex("#ffe070"));
                            }
                        }
                        "Bramble Burst" => self.phys_hit(a, t, 0.6, true, "hit", audio),
                        "Maw Crush" => {
                            self.phys_hit(a, t, 1.25, true, "hit", audio);
                            self.shake = 0.5;
                        }
                        "Brine Hex" => self.magic_hit(t, 12.0, self.units[a].mag as f32, Elem::Tide, audio),
                        "Drown" => self.magic_hit(t, 24.0, self.units[a].mag as f32, Elem::Tide, audio),
                        "Tidal Surge" => self.magic_hit(t, 12.0, self.units[a].mag as f32, Elem::Tide, audio),
                        "Lure Glow" => self.magic_hit(t, 4.0, self.units[a].mag as f32 * 0.7, Elem::Shade, audio),
                        "Hollow Toll" => self.magic_hit(t, 8.0, self.units[a].mag as f32 * 0.8, Elem::Shade, audio),
                        "Abyssal Roar" => {
                            self.magic_hit(t, 6.0, self.units[a].mag as f32 * 0.7, Elem::Shade, audio);
                            if self.units[t].alive && self.rand() < 0.25 {
                                self.units[t].stun = 2.0;
                                self.popup(t, "Stun".into(), hex("#ffe070"));
                            }
                        }
                        "Shell Guard" => {
                            self.units[t].guard = 12.0;
                            self.popup(t, "Guard".into(), ui::cyan());
                        }
                        "Gape" => {}
                        "Coral Mend" => {
                            let amt = self.units[t].max_hp / 4;
                            self.heal(t, amt);
                        }
                        "Dark Tide" => self.heal(t, 180),
                        "Regrow" => {
                            let u = &mut self.units[t];
                            u.alive = true;
                            u.hp = u.max_hp / 2;
                            u.fade = 1.0;
                            u.atb = 0.0;
                            u.dead_turns = 0;
                            self.say("Gorrak regrows a claw!", 1.5);
                            self.popup(t, (self.units[t].max_hp / 2).to_string(), ui::green());
                        }
                        // ---------------- physical
                        "Ash Fang" | "Searing Dive" | "Shadow Claw" => self.phys_hit(a, t, 1.3, false, "hit", audio),
                        "Tong Pinch" | "Piston Punch" | "Grasp" => {
                            self.phys_hit(a, t, 1.15, false, "hit", audio);
                            if s == "Grasp" && self.units[t].alive && self.rand() < 0.25 {
                                self.units[t].stun = 2.5;
                                self.popup_small(t, "Stun".into(), hex("#ffe070"));
                            }
                        }
                        "Obsidian Smash" | "Glacier Slam" | "Cinder Maul" | "Molten Coil" | "Piston Crush" | "Horn Ram" => {
                            let m = match s {
                                "Molten Coil" | "Piston Crush" => 1.7,
                                "Cinder Maul" => 1.6,
                                _ => 1.55,
                            };
                            self.phys_hit(a, t, m, false, "hit", audio);
                            self.shake = self.shake.max(0.15);
                        }
                        "Piston Strike" => self.phys_hit(a, t, 1.4, false, "hit", audio),
                        "Gear Volley" | "Avalanche" => self.phys_hit(a, t, if s == "Avalanche" { 0.85 } else { 0.6 }, true, "hit", audio),
                        "Frost Bite" => {
                            self.phys_hit(a, t, 1.2, false, "hit", audio);
                            if self.units[t].alive && self.rand() < 0.25 {
                                self.units[t].stun = 2.0;
                                self.popup_small(t, "Frozen".into(), hex("#a0e0ff"));
                            }
                        }
                        "Echo Cleave" => {
                            self.phys_hit(a, t, 0.85, false, "hit", audio);
                            self.phys_hit(a, t, 0.85, false, "hit", audio);
                        }
                        "Devour Moment" => {
                            self.phys_hit(a, t, 1.4, false, "hit", audio);
                            if self.units[t].alive {
                                self.units[t].atb = 0.0;
                                self.ready.retain(|&x| x != t);
                                self.popup_small(t, "Time lost".into(), hex("#c0a0ff"));
                            }
                        }
                        "Undertow" => self.phys_hit(a, t, 1.6, false, "hit", audio),
                        // ---------------- magic
                        "Flicker Burn" | "Fire Spout" => self.magic_hit(t, 14.0, self.units[a].mag as f32, Elem::Ember, audio),
                        "Fire Toss" | "Ember Breath" => self.magic_hit(t, if s == "Ember Breath" { 18.0 } else { 10.0 }, self.units[a].mag as f32 * 0.85, Elem::Ember, audio),
                        "Magma Spit" => {
                            self.magic_hit(t, 18.0, self.units[a].mag as f32, Elem::Ember, audio);
                            if self.units[t].alive && self.rand() < 0.35 && !self.units[t].poison {
                                self.units[t].poison = true;
                                self.popup_small(t, "Burn".into(), hex("#ff8040"));
                                audio.sfx("poison");
                            }
                        }
                        "Ash Hex" | "Frost Hex" => self.magic_hit(t, 22.0, self.units[a].mag as f32, if s == "Ash Hex" { Elem::Shade } else { Elem::Tide }, audio),
                        "Lava Wave" => self.magic_hit(t, 22.0, self.units[a].mag as f32 * 0.85, Elem::Ember, audio),
                        "Eruption" => {
                            self.magic_hit(t, 44.0, self.units[a].mag as f32, Elem::Ember, audio);
                            self.shake = 0.7;
                        }
                        "Chill Glow" | "Ice Toss" => self.magic_hit(t, 10.0, self.units[a].mag as f32 * 0.8, Elem::Tide, audio),
                        "Whiteout" | "Dirge" => {
                            let e = if s == "Dirge" { Elem::Shade } else { Elem::Tide };
                            self.magic_hit(t, 14.0, self.units[a].mag as f32 * 0.8, e, audio);
                            if self.units[t].alive && self.rand() < 0.15 {
                                self.units[t].stun = 2.0;
                                self.popup_small(t, "Stun".into(), hex("#ffe070"));
                            }
                        }
                        "Frost Cannon" | "Freeze Ray" => {
                            self.magic_hit(t, if s == "Frost Cannon" { 32.0 } else { 18.0 }, self.units[a].mag as f32, Elem::Tide, audio);
                            if self.units[t].alive && self.rand() < 0.3 {
                                self.units[t].stun = 2.2;
                                self.popup_small(t, "Frozen".into(), hex("#a0e0ff"));
                            }
                        }
                        "Steam Vent" => {
                            self.magic_hit(t, 36.0, self.units[a].mag as f32 * 0.9, Elem::Ember, audio);
                            self.shake = 0.5;
                        }
                        "Starfall" | "Silent Toll" | "Tide of Nothing" => {
                            let p = match s {
                                "Starfall" => 16.0,
                                "Silent Toll" => 30.0,
                                _ => 34.0,
                            };
                            self.magic_hit(t, p, self.units[a].mag as f32 * 0.85, Elem::Shade, audio);
                        }
                        "Hollow Lantern" | "Pull" => self.magic_hit(t, if s == "Pull" { 24.0 } else { 62.0 }, self.units[a].mag as f32, Elem::Shade, audio),
                        "Unwind" => {
                            for h in self.living_heroes() {
                                self.units[h].guard = 0.0;
                                self.units[h].atk_up = 0.0;
                            }
                            self.magic_hit(t, 30.0, self.units[a].mag as f32 * 0.8, Elem::Shade, audio);
                            if self.units[t].alive {
                                self.units[t].atb = 0.0;
                                self.ready.retain(|&x| x != t);
                                self.popup_small(t, "Unwound".into(), hex("#c0a0ff"));
                            }
                            self.say("The party's blessings unravel!", 1.4);
                        }
                        "Erase" => {
                            self.magic_hit(t, 24.0, self.units[a].mag as f32 * 0.8, Elem::Shade, audio);
                            if self.units[t].alive {
                                self.units[t].atb = 0.0;
                                self.units[t].guard = 0.0;
                                self.ready.retain(|&x| x != t);
                            }
                            self.shake = 0.6;
                        }
                        // ---------------- support
                        "Howl" => {
                            self.units[t].atk_up = 20.0;
                            self.popup_small(t, "Power Up".into(), hex("#ff8060"));
                        }
                        "Harden" | "Fade" | "Guard Stance" => {
                            self.units[t].guard = 12.0;
                            self.popup(t, "Guard".into(), ui::cyan());
                        }
                        "Gather Heat" | "Overheat" | "Gather Dark" => {}
                        "Rekindle" => {
                            let amt = self.units[t].max_hp / 4;
                            self.heal(t, amt);
                        }
                        "Refreeze" => {
                            let amt = self.units[t].max_hp / 4;
                            self.heal(t, amt);
                        }
                        "Rekindle Vent" | "Reach" => {
                            let u = &mut self.units[t];
                            u.alive = true;
                            u.hp = u.max_hp / 2;
                            u.fade = 1.0;
                            u.atb = 0.0;
                            u.dead_turns = 0;
                            let hp = self.units[t].hp;
                            self.say(if s == "Reach" { "A dark hand reaches out of the tide!" } else { "A magma vent flares back to life!" }, 1.5);
                            self.popup(t, hp.to_string(), ui::green());
                        }
                        "Shard Rain" => self.phys_hit(a, t, 0.8, true, "hit", audio),
                        "Glass Bite" => {
                            self.phys_hit(a, t, 1.7, false, "hit", audio);
                            if self.units[t].alive && self.rand() < 0.3 && !self.units[t].poison {
                                self.units[t].poison = true;
                                self.popup_small(t, "Bleed".into(), hex("#ff6070"));
                            }
                        }
                        "Crystal Mend" => {
                            let amt = self.units[t].max_hp / 4;
                            self.heal(t, amt);
                        }
                        "Cold Lantern" => self.magic_hit(t, 26.0, self.units[a].mag as f32 * 0.85, Elem::Tide, audio),
                        "Keeper's Grief" => {
                            self.magic_hit(t, 44.0, self.units[a].mag as f32, Elem::Shade, audio);
                            if self.units[t].alive && self.rand() < 0.3 {
                                self.units[t].stun = 2.0;
                                self.popup_small(t, "Stun".into(), hex("#ffe070"));
                            }
                        }
                        "Lightless" => {
                            for h in self.living_heroes() {
                                self.units[h].guard = 0.0;
                                self.units[h].atk_up = 0.0;
                            }
                            self.magic_hit(t, 20.0, self.units[a].mag as f32 * 0.7, Elem::Shade, audio);
                            if self.units[t].alive {
                                self.units[t].atb = 0.0;
                                self.ready.retain(|&x| x != t);
                            }
                            self.say("The lantern's cold light swallows every blessing!", 1.6);
                        }
                        "Choir of Bells" => {
                            self.spawn_enemy("bell_wraith", 196.0, 56.0);
                            self.spawn_enemy("bell_wraith", 198.0, 128.0);
                            self.say("Vesper rings her lantern... the Choir answers!", 1.8);
                        }
                        _ => self.phys_hit(a, t, 1.0, false, "hit", audio),
                    }
                    let (x, y) = (self.units[t].x, self.units[t].y - 12.0);
                    match s {
                        "Brine Hex" | "Drown" | "Tidal Surge" => {
                            self.burst(x, y, 16, hex("#60b0ff"), 50.0, 0.6, 80.0, 2.0);
                            audio.sfx("water");
                        }
                        "Lure Glow" | "Hollow Toll" | "Abyssal Roar" => {
                            self.burst(x, y, 14, hex("#a060ff"), 40.0, 0.7, -20.0, 2.0);
                            audio.sfx("magic");
                        }
                        "Bramble Burst" => self.burst(x, y, 10, hex("#60a040"), 60.0, 0.5, 60.0, 1.5),
                        "Flicker Burn" | "Fire Spout" | "Fire Toss" | "Ember Breath" | "Magma Spit" | "Lava Wave" | "Eruption" | "Steam Vent" => {
                            self.burst(x, y, 18, hex("#ff8030"), 55.0, 0.6, -50.0, 2.0);
                            self.burst(x, y, 6, hex("#ffe080"), 30.0, 0.4, -20.0, 1.0);
                            audio.sfx("fire");
                        }
                        "Chill Glow" | "Ice Toss" | "Whiteout" | "Frost Cannon" | "Freeze Ray" | "Frost Hex" => {
                            self.burst(x, y, 18, hex("#c0f0ff"), 50.0, 0.7, 30.0, 1.5);
                            audio.sfx("water");
                        }
                        "Ash Hex" | "Dirge" | "Starfall" | "Silent Toll" | "Tide of Nothing" | "Hollow Lantern" | "Pull" | "Unwind" | "Erase" => {
                            self.burst(x, y, 16, hex("#a060ff"), 45.0, 0.7, -20.0, 2.0);
                            self.burst(x, y, 6, hex("#e0f0ff"), 25.0, 0.5, 0.0, 1.0);
                            audio.sfx("magic");
                        }
                        _ => {}
                    }
                }
                if matches!(s, "Abyssal Roar" | "Maw Crush" | "Eruption" | "Tide of Nothing" | "Erase") {
                    audio.sfx("roar");
                    self.shake = 0.6;
                }
            }
        }
    }

    fn tech_fx(&mut self, tech: &Tech, a: usize, targets: &[usize]) {
        for &t in targets {
            let (x, y) = (self.units[t].x, self.units[t].y - 12.0);
            match tech.fx {
                "spark" | "beacon" => {
                    self.burst(x, y, 22, hex("#fff080"), 90.0, 0.4, 0.0, 1.0);
                    if tech.fx == "beacon" {
                        self.burst(x, y + 6.0, 20, hex("#60c0ff"), 60.0, 0.7, 60.0, 2.0);
                    }
                }
                "water" => self.burst(x, y, 20, hex("#60b0ff"), 55.0, 0.7, 90.0, 2.0),
                "fire" => self.burst(x, y, 24, hex("#ff8030"), 60.0, 0.6, -40.0, 2.0),
                "steam" => {
                    self.burst(x, y, 30, hex("#e0e8f0"), 50.0, 0.9, -50.0, 3.0);
                    self.burst(x, y, 12, hex("#ff8030"), 60.0, 0.5, -20.0, 2.0);
                }
                "heal" => self.burst(x, y + 8.0, 16, hex("#80ff90"), 25.0, 0.8, -60.0, 1.0),
                "buff" => self.burst(x, y, 16, hex("#80e0ff"), 40.0, 0.6, -30.0, 1.0),
                "grapple" => {
                    self.burst(x, y, 20, hex("#ffffff"), 80.0, 0.5, 100.0, 1.5);
                    self.shake = 0.3;
                }
                "triple" => {
                    self.burst(x, y, 26, hex("#fff080"), 110.0, 0.7, 0.0, 2.0);
                    self.burst(x, y, 22, hex("#60c0ff"), 80.0, 0.9, 70.0, 2.0);
                    self.burst(x, y, 18, hex("#ff9a50"), 90.0, 0.8, -50.0, 2.0);
                    self.shake = 0.6;
                    self.flash_t = 0.35;
                }
                _ => {}
            }
        }
        let _ = a;
    }

    fn phys_hit(&mut self, a: usize, t: usize, mult: f32, sure: bool, fx: &str, audio: &Audio) {
        self.phys_hit_e(a, t, mult, sure, fx, Elem::Phys, audio)
    }

    /// Damage multiplier from boss mechanics (shields / exposed cores).
    fn guard_mod(&self, t: usize) -> f32 {
        let any = |id: &str| self.units.iter().any(|u| u.alive && u.id == id);
        match self.units[t].id.as_str() {
            "pyraxis_body" if any("pyraxis_vent") => 0.5,
            "rime_colossus" if !any("colossus_arm") => 1.5,
            "hollow_tide" if any("hollow_hand") => 0.75,
            _ => 1.0,
        }
    }

    fn phys_hit_e(&mut self, a: usize, t: usize, mult: f32, sure: bool, fx: &str, elem: Elem, audio: &Audio) {
        if !self.units[t].alive {
            return;
        }
        let miss_ch = if self.units[a].enemy { 0.07 } else { 0.05 };
        if !sure && self.rand() < miss_ch {
            self.popup(t, "Miss".into(), ui::grey());
            audio.sfx("miss");
            return;
        }
        let atk = self.units[a].pow as f32 * if self.units[a].atk_up > 0.0 { 1.3 } else { 1.0 };
        let mut d = atk * mult * 1.6 - self.units[t].def as f32 * 0.8;
        d *= 0.9 + self.rand() * 0.2;
        let em = if elem == Elem::Phys { self.units[t].elem_mult(Elem::Phys) } else { self.units[t].elem_mult(elem) };
        d *= em * self.guard_mod(t);
        if self.units[t].guard > 0.0 {
            d *= 0.6;
        }
        let crit = self.rand() < 0.06;
        if crit {
            d *= 1.5;
        }
        let d = (d.max(1.0)) as i32;
        self.damage(t, d, audio);
        let (x, y) = (self.units[t].x, self.units[t].y - 12.0);
        self.popup(t, d.to_string(), if crit { ui::gold() } else if em > 1.1 { hex("#ffd060") } else if em < 0.9 { ui::grey() } else { WHITE });
        if em > 1.1 {
            self.popup_small(t, "Weak!".into(), hex("#ffb040"));
        }
        if crit {
            audio.sfx("crit");
            self.shake = 0.2;
        } else {
            audio.sfx(if fx == "slash" { "slash" } else if fx == "shot" { "shot" } else { "hit" });
        }
        self.burst(x, y, 8, WHITE, 70.0, 0.25, 0.0, 1.0);
    }

    fn magic_hit(&mut self, t: usize, power: f32, mag: f32, e: Elem, audio: &Audio) {
        if !self.units[t].alive {
            return;
        }
        let mut d = power + mag * 1.4 - self.units[t].mdef as f32 * 0.8;
        d *= 0.92 + self.rand() * 0.16;
        let m = self.units[t].elem_mult(e);
        d *= m * self.guard_mod(t);
        if self.units[t].guard > 0.0 {
            d *= 0.6;
        }
        let d = d.max(1.0) as i32;
        self.damage(t, d, audio);
        let col = if m > 1.1 { hex("#ffd060") } else if m < 0.9 { ui::grey() } else { WHITE };
        self.popup(t, d.to_string(), col);
        if m > 1.1 {
            self.popup_small(t, "Weak!".into(), hex("#ffb040"));
        } else if m <= 0.25 {
            self.popup_small(t, "Resist".into(), ui::grey());
        }
    }

    fn heal(&mut self, t: usize, amt: i32) {
        if !self.units[t].alive {
            return;
        }
        let u = &mut self.units[t];
        u.hp = (u.hp + amt).min(u.max_hp);
        self.popup(t, amt.to_string(), ui::green());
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
                    lines.push(crate::i18n::trf("Found {}!", &[&(item(id).name).to_string()]));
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

    // ------------------------------------------------------------------ menus

    fn usable_items(party: &Party) -> Vec<String> {
        party.inv.keys().filter(|k| item(k).slot == Slot::Consumable).cloned().collect()
    }

    fn hero_index(&self, id: &str) -> Option<usize> {
        (0..self.units.len()).find(|&k| !self.units[k].enemy && self.units[k].id == id)
    }

    /// Dual (and triple) techs hero `h` can take part in: (tech, other participant, third participant).
    fn dual_techs(&self, h: usize, party: &Party) -> Vec<(Tech, usize, Option<usize>)> {
        let mut out = vec![];
        let hid = self.units[h].id.clone();
        for t in techs() {
            let Some(p) = t.partner else { continue };
            let members: Vec<&str> = std::iter::once(t.user).chain(std::iter::once(p)).chain(t.partner2).collect();
            if !members.contains(&hid.as_str()) {
                continue;
            }
            let (req_a, req_b) = dual_requires(t.id);
            if t.partner2.is_some() {
                if !party.flag(TRIPLE_FLAG) {
                    continue;
                }
            } else {
                let (ma, mb) = (party.member(t.user), party.member(p));
                match (ma, mb) {
                    (Some(ma), Some(mb)) if ma.knows(req_a) && mb.knows(req_b) => {}
                    _ => continue,
                }
            }
            let others: Vec<usize> = members.iter().filter(|m| **m != hid).filter_map(|m| self.hero_index(m)).collect();
            if others.len() + 1 != members.len() {
                continue;
            }
            out.push((t.clone(), others[0], others.get(1).copied()));
        }
        out
    }

    fn tech_usable(&self, h: usize, t: &Tech, party: &Party) -> bool {
        if t.partner.is_some() {
            let Some((_, p1, p2)) = self.dual_techs(h, party).into_iter().find(|(d, _, _)| d.id == t.id) else { return false };
            let all: Vec<usize> = [Some(h), Some(p1), p2].into_iter().flatten().collect();
            if !all.iter().all(|&k| self.units[k].alive && (k == h || self.units[k].ready())) {
                return false;
            }
            let mp_of = |id: &str| -> i32 {
                if id == t.user {
                    t.mp
                } else if Some(id) == t.partner {
                    t.partner_mp
                } else {
                    t.partner2_mp
                }
            };
            all.iter().all(|&k| self.units[k].mp >= mp_of(&self.units[k].id))
        } else {
            self.units[h].mp >= t.mp
        }
    }

    /// For a combo tech chosen by hero `h`: (lead actor, partner, partner2) by role.
    fn combo_roles(&self, h: usize, t: &Tech, party: &Party) -> (usize, Option<usize>, Option<usize>) {
        if t.partner.is_none() {
            return (h, None, None);
        }
        let Some((_, p1, p2)) = self.dual_techs(h, party).into_iter().find(|(d, _, _)| d.id == t.id) else { return (h, None, None) };
        let all: Vec<usize> = [Some(h), Some(p1), p2].into_iter().flatten().collect();
        let find = |id: Option<&str>| id.and_then(|id| all.iter().copied().find(|&k| self.units[k].id == id));
        (find(Some(t.user)).unwrap_or(h), find(t.partner), find(t.partner2))
    }

    /// The button help shown during the first battles, for the current menu.
    fn help_for(&self, inp: &Input) -> Vec<(&'static str, String)> {
        if !matches!(self.phase, Phase::Main) {
            return vec![];
        }
        let (a, b) = (inp.button("A"), inp.button("B"));
        let learned = |bit: u8| self.help_learned & bit != 0;
        match &self.menu {
            None if self.running.is_none() && self.queue.is_empty() && !learned(HELP_WAIT) => vec![("", "Wait for a hero's TIME gauge to fill...".into())],
            Some((_, Menu::Root(_))) if learned(HELP_ROOT) => vec![],
            Some((_, Menu::Target { .. })) if learned(HELP_TARGET) => vec![],
            None => vec![],
            Some((_, Menu::Root(c))) => {
                let what = match c {
                    0 => "Attack: hit one enemy",
                    1 => "Tech: a skill that costs MP",
                    2 => "Item: heal or help",
                    _ => "Run away from this fight",
                };
                let mut v = vec![(a, what.to_string())];
                if self.ready.len() > 1 {
                    v.push((b, "Next hero".into()));
                }
                v
            }
            Some((_, Menu::Target { .. })) => vec![(a, "Strike this target".into()), (b, "Back".into())],
            Some((_, Menu::Techs(..))) | Some((_, Menu::Items(..))) => vec![(a, "Use".into()), (b, "Back".into())],
        }
    }

    #[allow(unused_assignments)]
    fn update_menu(&mut self, inp: &Input, party: &mut Party, audio: &Audio) {
        let Some((h, menu)) = self.menu.take() else { return };
        let mut next: Option<Menu> = Some(menu.clone());
        match menu {
            Menu::Root(c) => {
                let n = if self.boss { 3 } else { 4 };
                let mut c = c;
                if inp.up_p {
                    c = (c + n - 1) % n;
                    audio.sfx("cursor");
                }
                if inp.down_p {
                    c = (c + 1) % n;
                    audio.sfx("cursor");
                }
                next = Some(Menu::Root(c));
                if inp.cancel && self.ready.len() > 1 {
                    // cycle to next ready hero
                    self.ready.rotate_left(1);
                    audio.sfx("cursor");
                    self.menu = None;
                    return;
                }
                if inp.confirm {
                    audio.sfx("confirm");
                    match c {
                        0 => {
                            let cands = self.living_enemies();
                            next = Some(Menu::Target { kind: Kind::Attack, partner: None, partner2: None, cands, cur: 0, all: false, back: Box::new(Menu::Root(c)) });
                        }
                        1 => {
                            let mut list: Vec<Tech> = party.members[self.units[h].member.unwrap()].known_techs();
                            for (d, _, _) in self.dual_techs(h, party) {
                                list.push(d);
                            }
                            if list.is_empty() {
                                audio.sfx("buzz");
                                self.say("No techs learned yet.", 1.2);
                            } else {
                                next = Some(Menu::Techs(0, list));
                            }
                        }
                        2 => {
                            let list = Self::usable_items(party);
                            if list.is_empty() {
                                audio.sfx("buzz");
                                self.say("No items.", 1.0);
                            } else {
                                next = Some(Menu::Items(0, list));
                            }
                        }
                        _ => {
                            // flee
                            self.ready.clear();
                            self.write_back(party);
                            self.say("Got away!", 1.0);
                            self.phase = Phase::Fled(0.0);
                            next = None;
                        }
                    }
                }
            }
            Menu::Techs(c, list) => {
                let n = list.len();
                let mut c = c;
                if inp.up_p {
                    c = (c + n - 1) % n;
                    audio.sfx("cursor");
                }
                if inp.down_p {
                    c = (c + 1) % n;
                    audio.sfx("cursor");
                }
                next = Some(Menu::Techs(c, list.clone()));
                if inp.cancel {
                    audio.sfx("cancel");
                    next = Some(Menu::Root(1));
                } else if inp.confirm {
                    let t = list[c].clone();
                    if !self.tech_usable(h, &t, party) {
                        audio.sfx("buzz");
                    } else {
                        audio.sfx("confirm");
                        // the lead user of a combo tech performs it
                        let (actor, partner, partner2) = self.combo_roles(h, &t, party);
                        let back = Box::new(Menu::Techs(c, list.clone()));
                        let m = match t.target {
                            Target::Enemy | Target::Area | Target::Line => Menu::Target { kind: Kind::Tech(t), partner, partner2, cands: self.living_enemies(), cur: 0, all: false, back },
                            Target::AllEnemies => Menu::Target { kind: Kind::Tech(t), partner, partner2, cands: self.living_enemies(), cur: 0, all: true, back },
                            Target::Ally => Menu::Target { kind: Kind::Tech(t), partner, partner2, cands: self.living_heroes(), cur: 0, all: false, back },
                            Target::AllAllies => Menu::Target { kind: Kind::Tech(t), partner, partner2, cands: self.living_heroes(), cur: 0, all: true, back },
                            Target::AllyKO => {
                                let ko: Vec<usize> = self.heroes().into_iter().filter(|&k| !self.units[k].alive).collect();
                                if ko.is_empty() {
                                    audio.sfx("buzz");
                                    self.menu = Some((h, Menu::Techs(c, list.clone())));
                                    return;
                                }
                                Menu::Target { kind: Kind::Tech(t), partner, partner2, cands: ko, cur: 0, all: false, back }
                            }
                            Target::SelfOnly => {
                                self.queue.push_back(Action { actor, partner, partner2, kind: Kind::Tech(t), targets: vec![actor] });
                                self.ready.retain(|&x| x != actor && Some(x) != partner && Some(x) != partner2);
                                self.menu = None;
                                return;
                            }
                        };
                        self.menu = Some((actor, m));
                        return;
                    }
                }
            }
            Menu::Items(c, list) => {
                let n = list.len();
                let mut c = c;
                if inp.up_p {
                    c = (c + n - 1) % n;
                    audio.sfx("cursor");
                }
                if inp.down_p {
                    c = (c + 1) % n;
                    audio.sfx("cursor");
                }
                next = Some(Menu::Items(c, list.clone()));
                if inp.cancel {
                    audio.sfx("cancel");
                    next = Some(Menu::Root(2));
                } else if inp.confirm {
                    audio.sfx("confirm");
                    let id = list[c].clone();
                    let fx = item(&id).use_fx;
                    let cands = if fx.revives() { self.heroes().into_iter().filter(|&k| !self.units[k].alive).collect() } else { self.living_heroes() };
                    if cands.is_empty() {
                        audio.sfx("buzz");
                    } else {
                        let all = fx.all();
                        next = Some(Menu::Target { kind: Kind::Item(id), partner: None, partner2: None, cands, cur: 0, all, back: Box::new(Menu::Items(c, list.clone())) });
                    }
                }
            }
            Menu::Target { kind, partner, partner2, cands, cur, all, back } => {
                let cands: Vec<usize> = cands.into_iter().filter(|&k| self.units[k].alive || matches!(&kind, Kind::Item(i) if item(i).use_fx.revives()) || matches!(&kind, Kind::Tech(t) if t.target == Target::AllyKO)).collect();
                if cands.is_empty() {
                    next = Some(*back);
                } else {
                    let n = cands.len();
                    let mut cur = cur.min(n - 1);
                    if !all {
                        if inp.up_p || inp.left_p {
                            cur = (cur + n - 1) % n;
                            audio.sfx("cursor");
                        }
                        if inp.down_p || inp.right_p {
                            cur = (cur + 1) % n;
                            audio.sfx("cursor");
                        }
                    }
                    next = Some(Menu::Target { kind: kind.clone(), partner, partner2, cands: cands.clone(), cur, all, back: back.clone() });
                    if inp.cancel {
                        audio.sfx("cancel");
                        // return to the menu of the hero who opened it
                        let opener = self.ready.front().copied().unwrap_or(h);
                        self.menu = Some((opener, *back));
                        return;
                    } else if inp.confirm {
                        audio.sfx("confirm");
                        let targets = if all { cands.clone() } else { vec![cands[cur]] };
                        self.queue.push_back(Action { actor: h, partner, partner2, kind, targets });
                        self.ready.retain(|&x| x != h && Some(x) != partner && Some(x) != partner2);
                        self.menu = None;
                        return;
                    }
                }
            }
        }
        self.menu = next.map(|m| (h, m));
    }

    /// Simple competent AI used by the autoplay test harness.
    fn auto_decide(&mut self, party: &Party) {
        let Some((h, _)) = self.menu.take() else { return };
        let heroes = self.living_heroes();
        let enemies = self.living_enemies();
        if enemies.is_empty() {
            return;
        }
        let weakest = heroes.iter().copied().min_by(|&a, &b| {
            let fa = self.units[a].hp as f32 / self.units[a].max_hp as f32;
            let fb = self.units[b].hp as f32 / self.units[b].max_hp as f32;
            fa.partial_cmp(&fb).unwrap()
        });
        let low = weakest.filter(|&w| self.units[w].hp * 100 / self.units[w].max_hp.max(1) < 45);
        let ko: Vec<usize> = self.heroes().into_iter().filter(|&k| !self.units[k].alive).collect();
        let known = party.members[self.units[h].member.unwrap()].known_techs();
        let push = |b: &mut Battle, kind: Kind, partner: Option<usize>, targets: Vec<usize>| {
            b.queue.push_back(Action { actor: h, partner, partner2: None, kind, targets });
            b.ready.retain(|&x| x != h && Some(x) != partner);
        };
        if !ko.is_empty() {
            if let Some(t) = known.iter().find(|t| t.target == Target::AllyKO && self.units[h].mp >= t.mp) {
                return push(self, Kind::Tech(t.clone()), None, vec![ko[0]]);
            }
            for it in ["lifeember", "salt"] {
                if party.count(it) > 0 {
                    return push(self, Kind::Item(it.into()), None, vec![ko[0]]);
                }
            }
        }
        if let Some(w) = low {
            if let Some(t) = known.iter().find(|t| matches!(t.effect, Effect::Heal(_)) && self.units[h].mp >= t.mp) {
                return push(self, Kind::Tech(t.clone()), None, vec![w]);
            }
            for it in ["megatonic", "hitonic", "tonic"] {
                if party.count(it) > 0 {
                    return push(self, Kind::Item(it.into()), None, vec![w]);
                }
            }
        }
        // strongest boss/enemy first
        // focus shields/arms first when they protect a boss core, else the biggest threat
        let prio = |b: &Battle, e: usize| -> i32 {
            let id = b.units[e].id.as_str();
            let protector = matches!(id, "pyraxis_vent" | "colossus_arm");
            let core = matches!(id, "gorrak_body" | "echo_gorrak_body" | "glass_matriarch" | "lamp_specter" | "hask" | "cinderjaw" | "frostwarden" | "vesper" | "hollow_tide" | "rime_colossus" | "pyraxis_body");
            protector as i32 * 20000 + core as i32 * 10000 + b.units[e].hp
        };
        let target = *enemies.iter().max_by_key(|&&e| prio(self, e)).unwrap();
        let mut combos = self.dual_techs(h, party);
        combos.sort_by_key(|(d, _, _)| -(d.partner2.is_some() as i32)); // prefer the triple tech
        for (d, _, _) in combos {
            if self.tech_usable(h, &d, party) && self.units[h].id == d.user {
                let (_, p1, p2) = self.combo_roles(h, &d, party);
                let targets = if matches!(d.target, Target::AllEnemies) { enemies.clone() } else { vec![target] };
                self.queue.push_back(Action { actor: h, partner: p1, partner2: p2, kind: Kind::Tech(d), targets });
                self.ready.retain(|&x| x != h && Some(x) != p1 && Some(x) != p2);
                return;
            }
        }
        if let Some(t) = known.iter().filter(|t| matches!(t.effect, Effect::Phys(_) | Effect::Magic(_)) && self.units[h].mp >= t.mp + 3).last() {
            let targets = if t.target == Target::AllEnemies { enemies.clone() } else { vec![target] };
            return push(self, Kind::Tech(t.clone()), None, targets);
        }
        push(self, Kind::Attack, None, vec![target]);
    }

    // ------------------------------------------------------------------ drawing

    /// How strongly the field should be dimmed behind the battle (0..1).
    pub fn dim(&self) -> f32 {
        match self.phase {
            Phase::Intro(t) => (t / 0.5).min(1.0),
            Phase::Victory(t) => (1.0 - (t - 0.6) / 0.6).clamp(0.35, 1.0),
            Phase::Fled(t) => (1.0 - t / 0.8).max(0.0),
            _ => 1.0,
        }
    }

    fn target_set(&self) -> Vec<usize> {
        if let Some((_, Menu::Target { cands, cur, all, kind, .. })) = &self.menu {
            if *all {
                return cands.clone();
            }
            if let Some(&c) = cands.get(*cur) {
                // preview area / line spread for the chosen target
                if let Kind::Tech(t) = kind {
                    if matches!(t.target, Target::Area | Target::Line) {
                        let act = Action { actor: self.menu.as_ref().unwrap().0, partner: None, partner2: None, kind: kind.clone(), targets: vec![c] };
                        let mut v = self.expand_targets(&act);
                        if !v.contains(&c) {
                            v.push(c);
                        }
                        return v;
                    }
                }
                return vec![c];
            }
        }
        vec![]
    }

    /// Draw units and effects in world space (camera already applied).
    pub fn draw_world(&self, assets: &Assets) {
        let mut order: Vec<usize> = (0..self.units.len()).collect();
        order.sort_by(|&a, &b| self.units[a].y.partial_cmp(&self.units[b].y).unwrap());
        let highlight = self.target_set();
        let primary = if let Some((_, Menu::Target { cands, cur, all: false, .. })) = &self.menu { cands.get(*cur).copied() } else { None };
        let active = self.menu.as_ref().map(|m| m.0);
        let pulse = 0.5 + 0.5 * (self.t * 9.0).sin();
        for &i in &order {
            let u = &self.units[i];
            let hop = if u.hop > 0.0 { -((u.hop * 12.0).sin().abs() * 6.0) } else { 0.0 };
            let blink = u.flash > 0.0 && ((u.flash * 30.0) as i32) % 2 == 0;
            let lit = highlight.contains(&i);
            if u.enemy {
                if u.fade <= 0.0 {
                    continue;
                }
                let frames = assets.monster(&u.art);
                let f = ((self.t * 2.5 + i as f32 * 0.37) as usize) % frames.len().max(1);
                let tex = &frames[f];
                let (w, h) = (tex.width(), tex.height());
                let bob = if u.flying { (self.t * 3.0 + i as f32).sin() * 2.0 - 6.0 } else { 0.0 };
                draw_ellipse(u.x.round(), u.y.round(), w * 0.32, 3.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.35 * u.fade));
                if lit {
                    draw_ellipse(u.x.round(), u.y.round(), w * 0.36 + 2.0, 4.0, 0.0, Color::new(1.0, 0.9, 0.4, 0.25 + 0.2 * pulse));
                }
                // charging bosses glow red
                if u.charging && u.alive {
                    let r = w * 0.5 + 4.0 + pulse * 3.0;
                    draw_circle(u.x, u.y - h * 0.5 + bob, r, Color::new(1.0, 0.25, 0.15, 0.12 + 0.1 * pulse));
                }
                let alpha = if u.alive { 1.0 } else { u.fade };
                let mut tint = Color::new(u.tint.r, u.tint.g, u.tint.b, alpha);
                if blink {
                    tint = Color::new(1.0, 1.0, 1.0, 0.35);
                } else if !u.alive {
                    tint = Color::new(1.0, 0.5, 0.6, alpha);
                } else if lit {
                    let k = 0.25 * pulse;
                    tint = Color::new((tint.r + k).min(1.0), (tint.g + k).min(1.0), (tint.b + k * 0.6).min(1.0), alpha);
                }
                let shake_x = if u.flash > 0.0 { ((u.flash * 60.0).sin() * 2.0).round() } else { 0.0 };
                if self.rim > 0.0 && !blink {
                    let rims = assets.monster_rim(&u.art);
                    if let Some(rt) = rims.get(f) {
                        let a = self.rim * alpha * (0.85 + 0.15 * pulse);
                        draw_tex_tint(rt, (u.x - w / 2.0 + shake_x).round() - 1.0, (u.y - h + bob + hop).round() - 1.0, !u.face_left, Color::new(0.78, 0.82, 1.0, a));
                    }
                }
                draw_tex_tint(tex, (u.x - w / 2.0 + shake_x).round(), (u.y - h + bob + hop).round(), !u.face_left, tint);
                // death dissolve: sparks rising
                if !u.alive && u.fade > 0.0 && ((self.t * 40.0) as i32 + i as i32) % 3 == 0 {
                    let k = 1.0 - u.fade;
                    fill(u.x - w * 0.3 + (i as f32 * 7.3 + self.t * 37.0) % (w * 0.6), u.y - h * (0.2 + k * 0.8), 1.0, 1.0, Color::new(1.0, 0.8, 0.9, u.fade));
                }
                if u.guard > 0.0 && u.alive {
                    draw_circle_lines(u.x, u.y - h * 0.5 + bob, w * 0.5 + 3.0, 1.0, Color::new(0.5, 0.85, 1.0, 0.3 + pulse * 0.15));
                }
                if u.stun > 0.0 && u.alive {
                    assets.font.draw_sh("*", u.x - 2.0 + (self.t * 6.0).sin() * 5.0, u.y - h - 6.0 + bob, ui::gold());
                }
                if u.charging && u.alive {
                    assets.font.draw_sh("!", u.x + w * 0.35, u.y - h - 2.0 + bob - pulse * 2.0, hex("#ff6050"));
                }
            } else {
                let sheet = assets.sheet(&u.id);
                draw_ellipse(u.x.round(), u.y.round(), 7.0, 2.5, 0.0, Color::new(0.0, 0.0, 0.1, 0.35));
                if lit {
                    draw_ellipse(u.x.round(), u.y.round(), 9.0, 3.5, 0.0, Color::new(0.5, 1.0, 0.6, 0.25 + 0.2 * pulse));
                }
                if active == Some(i) {
                    // the hero whose turn it is stands on a soft glow
                    draw_ellipse(u.x.round(), u.y.round(), 10.0, 4.0, 0.0, Color::new(1.0, 0.9, 0.4, 0.18 + 0.12 * pulse));
                }
                if !u.alive {
                    sheet.draw_ko(u.x, u.y, WHITE);
                    continue;
                }
                let facing = if u.face_left { 2 } else { 3 };
                use crate::art::chars::*;
                let victory = matches!(self.phase, Phase::Victory(_));
                let frame = if u.flash > 0.0 && u.pose == Pose::Idle {
                    F_HURT
                } else if victory && u.pose == Pose::Idle {
                    F_VICTORY
                } else {
                    match u.pose {
                        Pose::Idle => F_STAND,
                        Pose::Walk => walk_frame(self.t),
                        Pose::Swing => F_ATTACK,
                        Pose::Cast => F_CAST,
                    }
                };
                let facing = if victory && u.pose == Pose::Idle { 0 } else { facing };
                let low_hp = u.hp * 4 < u.max_hp;
                let tint = if blink {
                    Color::new(1.0, 1.0, 1.0, 0.3)
                } else if u.poison {
                    Color::new(0.85, 0.7, 1.0, 1.0)
                } else if u.atk_up > 0.0 {
                    Color::new(1.0, 0.92 + 0.08 * pulse, 0.85, 1.0)
                } else {
                    WHITE
                };
                let kneel = if low_hp && u.pose == Pose::Idle { 2.0 } else { 0.0 };
                sheet.draw(u.x, u.y + 1.0 + hop + kneel, facing, frame, tint);
                if u.guard > 0.0 {
                    draw_circle_lines(u.x, u.y - 12.0, 13.0, 1.0, Color::new(0.5, 0.85, 1.0, 0.35 + (self.t * 4.0).sin() * 0.15));
                }
                if u.stun > 0.0 {
                    assets.font.draw_sh("*", u.x - 2.0 + (self.t * 6.0).sin() * 5.0, u.y - crate::art::chars::FH - 8.0, ui::gold());
                }
                if active == Some(i) && primary.is_none() {
                    ui::down_cursor(&assets.font, u.x - 2.0, u.y - crate::art::chars::FH - 12.0, self.t);
                }
            }
        }
        // target cursors
        for &h in &highlight {
            let u = &self.units[h];
            let top = if u.enemy { assets.monster(&u.art)[0].height() } else { crate::art::chars::FH + 2.0 };
            let bob = if u.enemy && u.flying { (self.t * 3.0 + h as f32).sin() * 2.0 - 6.0 } else { 0.0 };
            if Some(h) == primary || primary.is_none() {
                ui::down_cursor(&assets.font, u.x - 2.0, u.y - top - 10.0 + bob, self.t);
            }
        }
        for p in &self.parts {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            fill(p.x - p.size / 2.0, p.y - p.size / 2.0, p.size, p.size, with_alpha(p.col, a));
        }
        for p in &self.popups {
            let k = p.t;
            let a = if k > 0.8 { (1.0 - k) * 5.0 } else { 1.0 };
            if p.small {
                let rise = -(k * 6.0).min(6.0);
                outlined(&assets.font, &p.text, p.x, p.y + rise, with_alpha(p.col, a));
            } else {
                let bounce = if k < 0.2 { -(k / 0.2) * 12.0 } else if k < 0.35 { -12.0 + (k - 0.2) / 0.15 * 8.0 } else if k < 0.45 { -4.0 - ((k - 0.35) / 0.1 * 3.14).sin() * 2.0 } else { -4.0 };
                outlined(&assets.font, &p.text, p.x, p.y + bounce, with_alpha(p.col, a));
            }
        }
    }

    /// Draw the battle HUD in screen space.
    pub fn draw_ui(&self, assets: &Assets, party: &Party) {
        let f = &assets.font;
        let uh = ui_h();
        let y0 = vh() - uh;
        let lw = (vw() * 0.42).round();
        let active = self.menu.as_ref().map(|m| m.0);
        // --------------------------------------------------- right: party status
        ui::window(lw, y0, vw() - lw, uh);
        let heroes = self.heroes();
        let hx = lw + 6.0;
        let hp_r = lw + 70.0;
        let mp_r = lw + 92.0;
        let bx = vw() - 42.0;
        let head_y = y0 + 4.0;
        f.draw(" HP", hp_r - 20.0, head_y, ui::grey());
        f.draw("MP", mp_r - 12.0, head_y, ui::grey());
        f.draw("TIME", bx + 6.0, head_y, ui::grey());
        let row_h = ((uh - 14.0) / 3.0).floor();
        for (r, &i) in heroes.iter().enumerate() {
            let u = &self.units[i];
            let y = y0 + 13.0 + r as f32 * row_h;
            if active == Some(i) {
                fill(lw + 3.0, y - 1.0, vw() - lw - 6.0, row_h - 1.0, Color::new(1.0, 0.9, 0.5, 0.14 + 0.06 * (self.t * 6.0).sin()));
            }
            let frac = u.hp as f32 / u.max_hp.max(1) as f32;
            let col = if !u.alive { ui::red() } else if frac < 0.25 { hex("#ffb040") } else { WHITE };
            f.draw_sh(&u.name, hx, y, col);
            f.draw_right(&format!("{}", u.hp), hp_r, y, col);
            f.draw_right(&format!("{}", u.mp), mp_r, y, ui::cyan());
            // thin HP gauge under the numbers
            let gw = hp_r - (hx + 30.0);
            let gcol = if frac < 0.25 { hex("#ff6050") } else if frac < 0.5 { hex("#ffd040") } else { hex("#60e080") };
            fill(hx + 30.0, y + 8.0, gw, 1.0, Color::new(0.0, 0.0, 0.1, 0.6));
            fill(hx + 30.0, y + 8.0, (gw * frac).round(), 1.0, gcol);
            // ATB gauge: fills blue, glows gold when ready
            let ready = u.atb >= 100.0 && u.alive;
            let acol = if ready { mix(hex("#ffe060"), WHITE, 0.3 * (0.5 + 0.5 * (self.t * 8.0).sin())) } else if u.stun > 0.0 { hex("#a080c0") } else { hex("#60a0ff") };
            ui::bar(bx, y + 1.0, 36.0, 6.0, if u.alive { u.atb / 100.0 } else { 0.0 }, acol);
            if u.poison && u.alive {
                f.draw("\u{2022}", hx - 5.0, y, hex("#c080ff"));
            }
        }
        // --------------------------------------------------- left: commands / targets / enemy list
        ui::window(0.0, y0, lw, uh);
        let lines_y = y0 + 5.0;
        let rows = ((uh - 8.0) / 10.0) as usize;
        match &self.menu {
            Some((h, Menu::Root(c))) => {
                let opts: &[&str] = if self.boss { &["Attack", "Tech", "Item"] } else { &["Attack", "Tech", "Item", "Flee"] };
                f.draw_sh(&self.units[*h].name, 8.0, lines_y, ui::gold());
                // combo hint: a sparkle next to Tech when a dual/triple tech can be used right now
                let combo_ready = self.dual_techs(*h, party).iter().any(|(d, _, _)| self.tech_usable(*h, d, party));
                let no_items = Self::usable_items(party).is_empty();
                let step = if is_wide() { 9.0 } else { 10.0 };
                for (k, o) in opts.iter().enumerate() {
                    let yy = lines_y + 10.0 + k as f32 * step;
                    if yy > vh() - 9.0 {
                        break;
                    }
                    let col = if k == 2 && no_items { ui::grey() } else { WHITE };
                    f.draw_sh(o, 18.0, yy, col);
                    if k == 1 && combo_ready {
                        let tw = f.width(o);
                        f.draw_sh("\u{2726}", 21.0 + tw, yy, mix(ui::gold(), WHITE, 0.5 + 0.5 * (self.t * 7.0).sin()));
                    }
                    if k == *c {
                        ui::cursor(f, 8.0, yy, self.t);
                    }
                }
                if self.ready.len() > 1 {
                    f.draw_right(if crate::platform::MOBILE { "B:next" } else { "X:next" }, lw - 6.0, lines_y, ui::grey());
                }
            }
            Some((h, Menu::Techs(c, list))) => {
                let start = c.saturating_sub(rows - 1);
                for (k, t) in list.iter().enumerate().skip(start).take(rows) {
                    let yy = lines_y + (k - start) as f32 * 10.0;
                    let usable = self.tech_usable(*h, t, party);
                    let col = if !usable { ui::grey() } else if t.partner2.is_some() { mix(ui::gold(), WHITE, 0.4) } else if t.partner.is_some() { ui::cyan() } else { WHITE };
                    f.draw_sh(t.name, 16.0, yy, col);
                    let mp = if self.units[*h].id == t.user {
                        t.mp
                    } else if Some(self.units[*h].id.as_str()) == t.partner {
                        t.partner_mp
                    } else {
                        t.partner2_mp
                    };
                    f.draw_right(&format!("{}", mp), lw - 6.0, yy, if usable { ui::cyan() } else { ui::grey() });
                    if k == *c {
                        ui::cursor(f, 6.0, yy, self.t);
                    }
                }
                if list.len() > rows {
                    // scroll indicator
                    let sh = (uh - 10.0) * rows as f32 / list.len() as f32;
                    let sy = y0 + 5.0 + (uh - 10.0 - sh) * (*c as f32 / (list.len() - 1).max(1) as f32);
                    fill(lw - 3.0, sy, 1.0, sh, Color::new(1.0, 1.0, 1.0, 0.5));
                }
                if let Some(t) = list.get(*c) {
                    let who = match (t.partner, t.partner2) {
                        (Some(p), Some(p2)) => format!("{} + {} + {}: ", hero(t.user).name, hero(p).name, hero(p2).name),
                        (Some(p), None) => format!("{} + {}: ", hero(t.user).name, hero(p).name),
                        _ => String::new(),
                    };
                    self.draw_help(assets, &format!("{}{}", who, t.desc));
                }
            }
            Some((_, Menu::Items(c, list))) => {
                let start = c.saturating_sub(rows - 1);
                for (k, id) in list.iter().enumerate().skip(start).take(rows) {
                    let yy = lines_y + (k - start) as f32 * 10.0;
                    f.draw_sh(item(id).name, 16.0, yy, WHITE);
                    f.draw_right(&format!("x{}", party.count(id)), lw - 6.0, yy, ui::grey());
                    if k == *c {
                        ui::cursor(f, 6.0, yy, self.t);
                    }
                }
                if let Some(id) = list.get(*c) {
                    self.draw_help(assets, item(id).desc);
                }
            }
            Some((_, Menu::Target { cands, cur, all, kind, .. })) => {
                let what = match kind {
                    Kind::Attack => "Attack".to_string(),
                    Kind::Tech(t) => t.name.to_string(),
                    Kind::Item(id) => item(id).name.to_string(),
                    Kind::Skill(s) => s.to_string(),
                };
                f.draw_sh(&what, 8.0, lines_y, ui::gold());
                if *all {
                    let any_enemy = cands.first().map(|&k| self.units[k].enemy).unwrap_or(true);
                    f.draw_sh(if any_enemy { "All enemies" } else { "All allies" }, 10.0, lines_y + 11.0, WHITE);
                } else if let Some(&t) = cands.get(*cur) {
                    let u = &self.units[t];
                    f.draw_sh(&u.name, 10.0, lines_y + 11.0, WHITE);
                    let frac = u.hp as f32 / u.max_hp.max(1) as f32;
                    let gcol = if frac < 0.25 { hex("#ff6050") } else if frac < 0.5 { hex("#ffd040") } else { hex("#60e080") };
                    ui::bar(10.0, lines_y + 22.0, lw - 22.0, 5.0, frac, gcol);
                    if !u.enemy {
                        f.draw_sh(&format!("{}/{}", u.hp, u.max_hp), 10.0, lines_y + 29.0, ui::grey());
                    } else if cands.len() > 1 && uh > 60.0 {
                        f.draw_sh(&format!("{} of {}", cur + 1, cands.len()), 10.0, lines_y + 29.0, ui::grey());
                    }
                }
            }
            None => {
                let es = self.living_enemies();
                for (k, e) in es.iter().enumerate().take(rows) {
                    let u = &self.units[*e];
                    let yy = lines_y + k as f32 * 10.0;
                    f.draw_sh(&u.name, 8.0, yy, if u.charging { hex("#ff9080") } else { WHITE });
                }
                if es.len() > rows {
                    f.draw_right(&format!("+{}", es.len() - rows), lw - 6.0, lines_y + (rows - 1) as f32 * 10.0, ui::grey());
                }
            }
        }
        // --------------------------------------------------- button help (first battles)
        if self.help && !self.help_line.is_empty() && !matches!(&self.menu, Some((_, Menu::Techs(..))) | Some((_, Menu::Items(..)))) {
            let parts: Vec<(&str, &str)> = self.help_line.iter().map(|(k, l)| (*k, l.as_str())).collect();
            let y = if self.msg.is_some() { 24.0 } else { 5.0 };
            if parts.len() == 1 && parts[0].0.is_empty() {
                let w = f.width(parts[0].1) + 14.0;
                fill(((vw() - w) / 2.0).round(), y, w, 15.0, Color::new(0.03, 0.05, 0.15, 0.7));
                f.draw_center(parts[0].1, vw() / 2.0, y + 4.0, Color::new(1.0, 1.0, 1.0, 0.8));
            } else {
                ui::prompt(f, &parts, vw() / 2.0, y, 1.0);
            }
        }
        // --------------------------------------------------- banner message (skill names, tips)
        if let Some((m, _)) = &self.msg {
            if !matches!(&self.menu, Some((_, Menu::Techs(..))) | Some((_, Menu::Items(..)))) {
                let w = (f.width(m) + 18.0).min(vw() - 8.0);
                ui::window(((vw() - w) / 2.0).round(), 4.0, w, 17.0);
                f.draw_center(m, vw() / 2.0, 8.0, WHITE);
            }
        }
        // --------------------------------------------------- victory spoils
        match self.phase {
            Phase::Victory(t) if t > 0.4 => {
                let lines = &self.rewards;
                let shown = (((t - 0.4) / 0.25) as usize + 1).min(lines.len());
                let w = lines.iter().map(|l| f.width(l)).fold(120.0, f32::max) + 24.0;
                let w = w.min(vw() - 8.0);
                let h = 18.0 + lines.len() as f32 * 10.0;
                let x = ((vw() - w) / 2.0).round();
                let y = ((vh() - uh - h) / 2.0).max(4.0).round();
                ui::window(x, y, w, h);
                f.draw_center("VICTORY", vw() / 2.0, y + 5.0, ui::gold());
                for (k, line) in lines.iter().enumerate().take(shown) {
                    let col = if k == 0 {
                        WHITE
                    } else if line.contains("Lv") || line.contains("level") || line.contains("learned") {
                        ui::gold()
                    } else {
                        ui::cyan()
                    };
                    f.draw_center(line, vw() / 2.0, y + 15.0 + k as f32 * 10.0, col);
                }
                if shown == lines.len() {
                    ui::down_cursor(f, x + w - 12.0, y + h - 9.0, self.t);
                }
            }
            Phase::Defeat(t) => {
                fill(0.0, 0.0, vw(), vh(), Color::new(0.0, 0.0, 0.0, (t / 2.0).min(0.85)));
            }
            _ => {}
        }
        if self.flash_t > 0.0 {
            fill(0.0, 0.0, vw(), vh(), Color::new(1.0, 1.0, 1.0, (self.flash_t / 0.35).min(1.0) * 0.7));
        }
    }

    fn draw_help(&self, assets: &Assets, text: &str) {
        let f = &assets.font;
        let w = (f.width(text) + 14.0).min(vw() - 8.0);
        ui::window(((vw() - w) / 2.0).round(), 4.0, w, 17.0);
        f.draw_center(text, vw() / 2.0, 8.0, WHITE);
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
