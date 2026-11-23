//! Core game: field exploration, actors, event-script interpreter, dialogue,
//! plus the battle / menu / party submodules.
pub mod battle;
pub mod hints;
pub mod journal;
pub mod unlock;
pub mod menus;
pub mod party;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod playtest;

use crate::art::tiles::{is_object, render_map, solid, Grid, Theme};
use crate::art::assets::Assets;
use crate::engine::audio::Audio;
use crate::game::battle::{Battle, Outcome};
use crate::content::data::*;
use crate::engine::gfx::*;
use crate::engine::input::Input;
use crate::game::menus::*;
use crate::game::party::*;
use crate::engine::script::{Block, Cmd};
use crate::content::story::script;
use crate::engine::ui;
use crate::content::world::*;
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::rc::Rc;

pub const DIRS: [(f32, f32); 4] = [(0.0, 1.0), (0.0, -1.0), (-1.0, 0.0), (1.0, 0.0)];

#[derive(Clone, Debug)]
pub struct Actor {
    pub id: String,
    pub look: String,
    pub x: f32,
    pub y: f32,
    pub dir: usize,
    pub anim: f32,
    pub moving: bool,
    pub visible: bool,
    pub wander: bool,
    pub script: &'static str,
    pub home: (f32, f32),
    pub wtimer: f32,
    pub path: VecDeque<(f32, f32)>,
    pub hop: f32,
    pub emote: Option<(char, f32)>,
}

impl Actor {
    pub fn new(id: &str, look: &str, tx: i32, ty: i32, dir: usize) -> Self {
        let (x, y) = tile_center(tx, ty);
        Actor {
            id: id.to_string(),
            look: look.to_string(),
            x,
            y,
            dir,
            anim: 0.0,
            moving: false,
            visible: true,
            wander: false,
            script: "",
            home: (x, y),
            wtimer: 1.0,
            path: VecDeque::new(),
            hop: 0.0,
            emote: None,
        }
    }
    pub fn tile(&self) -> (i32, i32) {
        ((self.x / 16.0).floor() as i32, ((self.y - 2.0) / 16.0).floor() as i32)
    }
}

/// Feet position for a tile.
pub fn tile_center(tx: i32, ty: i32) -> (f32, f32) {
    (tx as f32 * 16.0 + 8.0, ty as f32 * 16.0 + 14.0)
}

pub struct FieldEnemy {
    pub formation: &'static str,
    pub sprite: String,
    pub x: f32,
    pub y: f32,
    pub home: (f32, f32),
    pub alive: bool,
    pub t: f32,
    pub tgt: (f32, f32),
    pub flip: bool,
}

pub struct Prop {
    pub id: &'static str,
    pub kind: &'static str,
    pub x: f32,
    pub y: f32,
    pub off: Vec2,
    pub from: Vec2,
    pub to: Vec2,
    pub mt: f32,
    pub mdur: f32,
    pub visible: bool,
    pub solid: bool,
}

/// Virtual pad state used by the desktop playtest bot.
#[derive(Clone, Copy, Default, Debug)]
pub struct BotPad {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub run: bool,
    pub confirm: bool,
}

pub struct World {
    pub def: MapDef,
    pub grid: Grid,
    pub tex: Vec<Texture2D>,
    pub npcs: Vec<Actor>,
    pub enemies: Vec<FieldEnemy>,
    pub props: Vec<Prop>,
    pub objects: Vec<(char, f32, f32, u32)>,
}

impl World {
    pub fn pw(&self) -> f32 {
        self.grid.w as f32 * 16.0
    }
    pub fn ph(&self) -> f32 {
        self.grid.h as f32 * 16.0
    }
}

pub struct Dialog {
    pub speaker: String,
    pub pages: Vec<Vec<String>>,
    pub page: usize,
    pub chars: f32,
    pub ask: Option<(usize, Block, Block)>,
}

#[derive(Clone)]
enum WaitOn {
    None,
    Time(f32),
    Dialog,
    Move(String),
    Fade,
    Battle,
    Ui,
    Card,
}

pub enum Mode {
    Title(TitleState),
    Field,
    Menu(MenuState),
    Shop(ShopState),
    SaveLoad(SaveState),
    GameOver(f32),
    Credits(f32),
    /// era travel menu (cursor)
    Travel(usize),
    /// buy the full game (Chapters 2-4)
    Unlock(unlock::UnlockState),
}

pub struct Settings {
    pub wide: bool,
    pub music: f32,
    pub sfx: f32,
    pub fullscreen: bool,
    /// gamepad button names: 0 auto-detect, 1 A/B (Xbox style), 2 PlayStation, 3 Nintendo
    pub pad_labels: u8,
    /// language code, or empty = follow the system language
    pub lang: String,
}

impl Settings {
    /// The language to show: the chosen one, or the system's while set to Auto.
    pub fn apply_language(&self) {
        let code = if self.lang.is_empty() { crate::i18n::system_language() } else { self.lang.as_str() };
        crate::i18n::set(code);
    }
}

pub struct Game {
    pub assets: Assets,
    pub audio: Audio,
    pub party: Party,
    pub inp: Input,
    pub touch: crate::engine::touch::TouchPad,
    pub pads: crate::engine::pad::Pads,
    pub bot: Option<BotPad>,
    pub mode: Mode,
    pub world: Option<World>,
    pub map_id: String,
    pub player: Actor,
    pub followers: Vec<Actor>,
    pub trail: VecDeque<(f32, f32, usize)>,
    pub party_visible: bool,
    pub cam: Vec2,
    pub cam_target: Option<Vec2>,
    stack: Vec<(Block, usize)>,
    queue: VecDeque<Vec<Cmd>>,
    wait: WaitOn,
    pub dialog: Option<Dialog>,
    pub battle: Option<Battle>,
    battle_enemy: Option<usize>,
    battle_scripted: bool,
    /// field monsters already beaten (map, index); they stay down until the party rests at an inn
    pub cleared: std::collections::HashSet<(String, usize)>,
    pub fade: f32,
    fade_target: f32,
    fade_speed: f32,
    pub fade_white: bool,
    pub shake: f32,
    pub flash: f32,
    pub banner: Option<(String, String, f32)>,
    pub card: Option<(String, String, f32, f32)>,
    pub tint: bool,
    pub rift: Option<(f32, f32, f32)>,
    pub t: f32,
    invuln: f32,
    last_tile: (i32, i32),
    in_trigger: Vec<usize>,
    pending_warp: Option<(String, i32, i32, usize)>,
    pub settings: Settings,
    pub quit: bool,
    pub can_save_here: bool,
    pub rebuild_rt: bool,
    pub auto: bool,
    pub frame: u64,
    pub amb: Option<crate::engine::fx::Ambient>,
    pub fxa: crate::engine::fx::FxAssets,
    pub hints: hints::Hints,
}

impl Game {
    pub fn new(assets: Assets, audio: Audio, settings: Settings) -> Self {
        settings.apply_language();
        Game {
            assets,
            audio,
            party: Party::new_game(),
            inp: Input::new(),
            pads: crate::engine::pad::Pads::new(),
            touch: crate::engine::touch::TouchPad::new(crate::platform::MOBILE),
            bot: None,
            mode: Mode::Title(TitleState::new()),
            world: None,
            map_id: String::new(),
            player: Actor::new("player", "wren", 0, 0, 0),
            followers: vec![],
            trail: VecDeque::new(),
            party_visible: true,
            cam: Vec2::ZERO,
            cam_target: None,
            stack: vec![],
            queue: VecDeque::new(),
            wait: WaitOn::None,
            dialog: None,
            battle: None,
            battle_enemy: None,
            battle_scripted: false,
            cleared: std::collections::HashSet::new(),
            fade: 0.0,
            fade_target: 0.0,
            fade_speed: 2.0,
            fade_white: false,
            shake: 0.0,
            flash: 0.0,
            banner: None,
            card: None,
            tint: false,
            rift: None,
            t: 0.0,
            invuln: 0.0,
            last_tile: (-1, -1),
            in_trigger: vec![],
            pending_warp: None,
            settings,
            quit: false,
            can_save_here: false,
            rebuild_rt: false,
            auto: false,
            frame: 0,
            amb: None,
            fxa: crate::engine::fx::FxAssets::new(),
            hints: hints::Hints::default(),
        }
    }

    // ------------------------------------------------------------------ game start / load

    pub fn start_new_game(&mut self) {
        self.party = Party::new_game();
        self.followers.clear();
        self.trail.clear();
        self.stack.clear();
        self.queue.clear();
        self.tint = false;
        self.fade = 1.0;
        self.fade_target = 1.0;
        self.fade_white = false;
        self.mode = Mode::Field;
        self.load_map("lighthouse_in", 11, 3, 0, true);
        self.queue.push_front(script("new_game"));
    }

    pub fn load_game(&mut self, slot: usize) -> bool {
        let Some(txt) = read_save(slot) else { return false };
        let Some((p, map, x, y)) = Party::deserialize(&txt) else { return false };
        self.party = p;
        self.stack.clear();
        self.queue.clear();
        self.tint = false;
        self.fade_white = false;
        self.mode = Mode::Field;
        self.rebuild_followers();
        let tx = (x / 16.0).floor() as i32;
        let ty = ((y - 2.0) / 16.0).floor() as i32;
        self.load_map(&map, tx, ty, 0, true);
        self.fade = 1.0;
        self.fade_to(0.0, 2.0);
        // a save past Chapter 1 on a build where Chapters 2-4 aren't bought (yet / any more):
        // offer the unlock first (the flooded harbor's own entry script already does this)
        if self.party.flag("chapter1_clear") && map != "ruin_docks" && !crate::store::unlocked() {
            self.queue.push_front(vec![Cmd::Unlock(
                crate::engine::script::b(vec![]),
                crate::engine::script::b(vec![Cmd::ToTitle]),
            )]);
        }
        true
    }

    fn rebuild_followers(&mut self) {
        self.followers = self.party.members.iter().skip(1).map(|m| Actor::new(&m.id, &m.id, 0, 0, 0)).collect();
    }

    pub fn load_map(&mut self, id: &str, tx: i32, ty: i32, dir: usize, run_enter: bool) {
        let def = map_def(id);
        let mut grid = Grid::from_rows(map_rows(id));
        for (f, x, y, c) in &def.mods {
            if self.party.flag(f) {
                grid.set(*x, *y, *c);
            }
        }
        let tex = render_map(&grid, def.theme);
        let mut objects = vec![];
        for y in 0..grid.h {
            for x in 0..grid.w {
                let c = grid.at(x, y);
                if is_object(c) {
                    let jitter = if matches!(c, 'T' | 'K' | 'P') { ((hash2(x, y, 78) - 0.5) * 6.0).round() } else { 0.0 };
                    let jy = if matches!(c, 'T' | 'K' | 'P') { ((hash2(x, y, 79) - 0.5) * 4.0).round() } else { 0.0 };
                    objects.push((c, x as f32 * 16.0 + 8.0 + jitter, y as f32 * 16.0 + 16.0 + jy, (hash2(x, y, 77) * 3.0) as u32));
                }
            }
        }
        let npcs = def
            .npcs
            .iter()
            .filter(|n| n.show_if.map(|f| self.party.flag(f)).unwrap_or(true) && !n.hide_if.map(|f| self.party.flag(f)).unwrap_or(false))
            .filter(|n| !self.party.has(n.id))
            .map(|n| {
                let mut a = Actor::new(n.id, n.look, n.x, n.y, n.dir);
                a.wander = n.wander;
                a.script = n.script;
                a
            })
            .collect();
        let enemies = def
            .encounters
            .iter()
            .enumerate()
            .map(|(k, e)| {
                let (x, y) = tile_center(e.x, e.y);
                let alive = !self.cleared.contains(&(id.to_string(), k));
                FieldEnemy { formation: e.formation, sprite: formation(e.formation)[0].0.to_string(), x, y, home: (x, y), alive, t: hash2(e.x, e.y, 3) * 5.0, tgt: (x, y), flip: false }
            })
            .collect();
        let props = def
            .props
            .iter()
            .map(|p| Prop {
                id: p.id,
                kind: p.kind,
                x: p.px,
                y: p.py,
                off: if p.kind == "bell" && id == "saltmere" { vec2(0.0, 40.0) } else { Vec2::ZERO },
                from: Vec2::ZERO,
                to: Vec2::ZERO,
                mt: 0.0,
                mdur: 0.0,
                visible: p.show_if.map(|f| self.party.flag(f)).unwrap_or(true) && !p.hide_if.map(|f| self.party.flag(f)).unwrap_or(false),
                solid: p.solid,
            })
            .collect();
        self.tint = def.tint;
        self.amb = Some(crate::engine::fx::Ambient::new(id, def.theme, &grid, &def.saves));
        let music = def.music;
        let on_enter = def.on_enter;
        self.world = Some(World { def, grid, tex, npcs, enemies, props, objects });
        self.map_id = id.to_string();
        let (x, y) = tile_center(tx, ty);
        self.player.x = x;
        self.player.y = y;
        self.player.dir = dir;
        self.player.look = self.party.members[0].id.clone();
        self.player.path.clear();
        self.player.visible = true;
        self.party_visible = true;
        self.trail.clear();
        for f in &mut self.followers {
            f.x = x;
            f.y = y;
            f.dir = dir;
            f.visible = true;
        }
        self.cam_target = None;
        self.snap_camera();
        self.last_tile = self.player.tile();
        self.in_trigger = self.triggers_at(self.last_tile);
        self.invuln = 1.0;
        self.rift = None;
        if self.battle.is_none() {
            self.audio.play_music(music);
        }
        if run_enter && !on_enter.is_empty() {
            self.queue.push_back(script(on_enter));
        }
    }

    // ------------------------------------------------------------------ camera

    fn cam_goal(&self) -> Vec2 {
        let Some(w) = &self.world else { return Vec2::ZERO };
        let focus = self.cam_target.unwrap_or(vec2(self.player.x, self.player.y - 10.0));
        let mut c = focus - vec2(vw() / 2.0, vh() / 2.0);
        if w.pw() <= vw() {
            c.x = (w.pw() - vw()) / 2.0;
        } else {
            c.x = c.x.clamp(0.0, w.pw() - vw());
        }
        if w.ph() <= vh() {
            c.y = (w.ph() - vh()) / 2.0;
        } else {
            c.y = c.y.clamp(0.0, w.ph() - vh());
        }
        c
    }

    pub fn snap_camera(&mut self) {
        self.cam = self.cam_goal();
    }

    // ------------------------------------------------------------------ collision

    fn blocked(&self, x: f32, y: f32, ignore: &str) -> bool {
        self.blocked_ex(x, y, ignore, true)
    }

    /// True when a visible NPC overlaps the body at (x, y).
    fn npc_overlap(&self, x: f32, y: f32) -> bool {
        self.world.as_ref().map(|w| w.npcs.iter().any(|n| n.visible && (n.x - x).abs() < 11.0 && (n.y - y).abs() < 8.0)).unwrap_or(false)
    }

    fn blocked_ex(&self, x: f32, y: f32, ignore: &str, npcs: bool) -> bool {
        let Some(w) = &self.world else { return true };
        let (hw, top, bot) = (4.5, 5.0, 1.0);
        for (px, py) in [(x - hw, y - top), (x + hw, y - top), (x - hw, y + bot), (x + hw, y + bot)] {
            if px < 0.0 || py < 0.0 || px >= w.pw() || py >= w.ph() {
                return true;
            }
            let tx = (px / 16.0).floor() as i32;
            let ty = (py / 16.0).floor() as i32;
            let c = w.grid.at(tx, ty);
            if c == 'D' {
                if !w.def.warps.iter().any(|wp| wp.x == tx && wp.y == ty) {
                    return true;
                }
            } else if solid(c) {
                return true;
            }
            if w.def.chests.iter().any(|ch| ch.x == tx && ch.y == ty) {
                return true;
            }
            if w.def.saves.iter().any(|s| s.0 == tx && s.1 == ty) {
                return true;
            }
        }
        for n in w.npcs.iter().filter(|_| npcs) {
            if n.visible && n.id != ignore && (n.x - x).abs() < 11.0 && (n.y - y).abs() < 8.0 {
                return true;
            }
        }
        for p in &w.props {
            if p.visible && p.solid {
                let (tx, ty) = ((p.x / 16.0).floor(), ((p.y - 1.0) / 16.0).floor());
                if (x - (tx * 16.0 + 8.0)).abs() < 13.0 && (y - (ty * 16.0 + 10.0)).abs() < 10.0 {
                    return true;
                }
            }
        }
        if ignore != "player" && (self.player.x - x).abs() < 11.0 && (self.player.y - y).abs() < 8.0 {
            return true;
        }
        false
    }

    fn triggers_at(&self, t: (i32, i32)) -> Vec<usize> {
        let Some(w) = &self.world else { return vec![] };
        w.def.triggers.iter().enumerate().filter(|(_, tr)| t.0 >= tr.x && t.0 < tr.x + tr.w && t.1 >= tr.y && t.1 < tr.y + tr.h).map(|(i, _)| i).collect()
    }

    // ------------------------------------------------------------------ main update

    pub fn busy(&self) -> bool {
        !self.stack.is_empty() || !self.queue.is_empty() || self.dialog.is_some() || self.card.is_some()
    }

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        self.touch.update(dt);
        self.pads.force = crate::engine::pad::PadKind::from_setting(self.settings.pad_labels);
        // "Auto" language follows the system, including a change made while the game runs
        // (Android 13+ per-app language, or the OS language)
        if self.settings.lang.is_empty() && self.frame % 180 == 90 {
            self.settings.apply_language();
        }
        // keep the store connection warm and the offline unlock cache current
        if crate::store::locked_build() && self.frame % 180 == 0 {
            crate::store::poll();
        }
        self.pads.update();
        if self.pads.state.active {
            self.touch.hide();
        }
        self.inp.poll(dt, &self.touch.state, &self.pads.state);
        self.frame += 1;
        if self.auto {
            self.inp.clear();
            self.inp.confirm = self.frame % 4 == 0;
        }
        if let Some(b) = self.bot {
            // playtest bot drives the pad like a player would
            self.inp.clear();
            self.inp.up = b.up;
            self.inp.down = b.down;
            self.inp.left = b.left;
            self.inp.right = b.right;
            self.inp.run = b.run;
            self.inp.confirm = b.confirm && self.frame % 4 == 0;
        }
        if is_key_pressed(KeyCode::F11) || ((is_key_down(KeyCode::LeftSuper) || is_key_down(KeyCode::RightSuper)) && is_key_pressed(KeyCode::F)) {
            self.settings.fullscreen = !self.settings.fullscreen;
            set_fullscreen(self.settings.fullscreen);
            save_settings(&self.settings);
        }
        if is_key_pressed(KeyCode::F2) {
            self.toggle_wide();
        }
        // timers
        self.shake = (self.shake - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        if let Some((_, _, t)) = &mut self.banner {
            *t -= dt;
            if *t <= 0.0 {
                self.banner = None;
            }
        }
        if self.fade != self.fade_target {
            let d = self.fade_speed * dt;
            if (self.fade_target - self.fade).abs() <= d {
                self.fade = self.fade_target;
            } else {
                self.fade += d * (self.fade_target - self.fade).signum();
            }
        }
        if let Some(r) = &mut self.rift {
            r.2 += dt;
        }
        if matches!(self.mode, Mode::Field) {
            self.party.playtime += dt as f64;
        }

        // mode dispatch
        let mode = std::mem::replace(&mut self.mode, Mode::Field);
        self.mode = match mode {
            Mode::Title(s) => title_update(self, s, dt),
            Mode::Menu(s) => menu_update(self, s, dt),
            Mode::Shop(s) => shop_update(self, s, dt),
            Mode::SaveLoad(s) => saveload_update(self, s, dt),
            Mode::GameOver(t) => gameover_update(self, t + dt),
            Mode::Credits(t) => credits_update(self, t + dt),
            Mode::Travel(c) => travel_update(self, c),
            Mode::Unlock(s) => unlock::unlock_update(self, s, dt),
            Mode::Field => {
                self.update_field(dt);
                return;
            }
        };
    }

    pub fn toggle_wide(&mut self) {
        SCREEN_CHOSEN.store(true, std::sync::atomic::Ordering::Relaxed);
        self.settings.wide = !self.settings.wide;
        set_wide(self.settings.wide);
        self.rebuild_rt = true;
        save_settings(&self.settings);
        // battles lay out against the frame; re-home units
        self.snap_camera();
    }

    fn update_field(&mut self, dt: f32) {
        let cam = self.cam;
        if let Some(a) = &mut self.amb {
            a.update(dt, cam);
        }
        // card overlay
        if let Some((_, _, t, dur)) = &mut self.card {
            *t += dt;
            let done = *t >= *dur || (*t > 0.6 && self.inp.confirm);
            if done {
                self.card = None;
                if matches!(self.wait, WaitOn::Card) {
                    self.wait = WaitOn::None;
                }
            }
            self.inp.clear();
        }
        // battle
        if let Some(mut b) = self.battle.take() {
            b.update(dt, &self.inp, &mut self.party, &self.audio);
            if b.victory_started() && self.audio.current.as_deref() != Some("victory") {
                self.audio.play_music("victory");
            }
            self.shake = self.shake.max(b.shake);
            match b.outcome {
                Outcome::Running => {
                    self.battle = Some(b);
                }
                Outcome::Won | Outcome::Fled => {
                    if b.outcome == Outcome::Won {
                        if let Some(e) = self.battle_enemy {
                            if let Some(w) = &mut self.world {
                                w.enemies[e].alive = false;
                            }
                            self.cleared.insert((self.map_id.clone(), e));
                        }
                    }
                    // regroup the party where the leader stood in battle
                    if let Some(u) = b.units.iter().find(|u| u.member == Some(0)) {
                        if !self.blocked(u.hx, u.hy, "player") {
                            self.player.x = u.hx;
                            self.player.y = u.hy;
                        }
                    }
                    for f in &mut self.followers {
                        f.x = self.player.x;
                        f.y = self.player.y;
                    }
                    self.trail.clear();
                    self.invuln = 2.0;
                    self.battle_enemy = None;
                    let music = self.world.as_ref().map(|w| w.def.music).unwrap_or("field");
                    if !self.battle_scripted {
                        self.audio.play_music(music);
                    } else {
                        self.audio.stop_music();
                        self.audio.current = None;
                    }
                    if matches!(self.wait, WaitOn::Battle) {
                        self.wait = WaitOn::None;
                    }
                }
                Outcome::Lost => {
                    self.battle_enemy = None;
                    self.stack.clear();
                    self.queue.clear();
                    self.wait = WaitOn::None;
                    self.audio.play_music("gameover");
                    self.mode = Mode::GameOver(0.0);
                    return;
                }
            }
            self.update_camera(dt);
            return;
        }

        self.update_actors(dt);
        self.run_scripts(dt);
        if matches!(self.mode, Mode::Field) && self.dialog.is_some() {
            self.update_dialog(dt);
        }
        let control = !self.busy() && self.fade_target == 0.0 && self.battle.is_none() && matches!(self.mode, Mode::Field) && self.pending_warp.is_none();
        self.update_hints(dt, control);
        if !self.busy() && self.fade_target == 0.0 && self.battle.is_none() && matches!(self.mode, Mode::Field) {
            if let Some((m, x, y, d)) = self.pending_warp.take() {
                self.load_map(&m, x, y, d, true);
                self.fade_to(0.0, 4.0);
            } else {
                self.player_control(dt);
            }
        }
        if self.pending_warp.is_some() && self.fade >= 1.0 && !self.busy() {
            let (m, x, y, d) = self.pending_warp.take().unwrap();
            self.load_map(&m, x, y, d, true);
            self.fade_to(0.0, 4.0);
        }
        self.update_camera(dt);
    }

    fn update_camera(&mut self, dt: f32) {
        let goal = self.cam_goal();
        let k = if self.cam_target.is_some() { 1.0 - (-dt * 3.0).exp() } else { 1.0 };
        self.cam += (goal - self.cam) * k;
        if self.cam_target.is_none() {
            self.cam = goal;
        }
    }

    fn fade_to(&mut self, target: f32, speed: f32) {
        self.fade_target = target;
        self.fade_speed = speed;
    }

    fn player_control(&mut self, dt: f32) {
        self.invuln = (self.invuln - dt).max(0.0);
        if self.inp.menu {
            self.party.flags.insert("hint_menu".into());
            self.audio.sfx("confirm");
            self.can_save_here = self.near_save().is_some() || self.map_id == "overworld_past";
            let mut m = MenuState::new();
            if !self.party.flag("hint_journal") {
                m.cur = 3; // first visit: point at the Journal
            }
            self.mode = Mode::Menu(m);
            return;
        }
        let mut dx = 0.0;
        let mut dy = 0.0;
        if self.inp.left {
            dx -= 1.0;
        }
        if self.inp.right {
            dx += 1.0;
        }
        if self.inp.up {
            dy -= 1.0;
        }
        if self.inp.down {
            dy += 1.0;
        }
        let moving = dx != 0.0 || dy != 0.0;
        if moving {
            // facing: prefer the axis just pressed / dominant
            self.player.dir = if dx != 0.0 && dy == 0.0 {
                if dx < 0.0 { 2 } else { 3 }
            } else if dy != 0.0 && dx == 0.0 {
                if dy < 0.0 { 1 } else { 0 }
            } else if self.player.dir == 2 || self.player.dir == 3 {
                if dx < 0.0 { 2 } else { 3 }
            } else if dy < 0.0 {
                1
            } else {
                0
            };
            let len = (dx * dx + dy * dy as f32).sqrt();
            let speed = if self.inp.run { 125.0 } else { 78.0 };
            let (mx, my) = (dx / len * speed * dt, dy / len * speed * dt);
            let (ox, oy) = (self.player.x, self.player.y);
            let free_npc = self.npc_overlap(ox, oy);
            let blocked = |g: &Self, x: f32, y: f32| g.blocked_ex(x, y, "player", !free_npc);
            if !blocked(self, self.player.x + mx, self.player.y) {
                self.player.x += mx;
            } else if dy == 0.0 {
                // slide around corners
                for nudge in [-1.0f32, 1.0] {
                    if !blocked(self, self.player.x + mx, self.player.y + nudge * 3.0) {
                        self.player.y += nudge * speed * dt * 0.7;
                        break;
                    }
                }
            }
            if !blocked(self, self.player.x, self.player.y + my) {
                self.player.y += my;
            } else if dx == 0.0 {
                for nudge in [-1.0f32, 1.0] {
                    if !blocked(self, self.player.x + nudge * 3.0, self.player.y + my) {
                        self.player.x += nudge * speed * dt * 0.7;
                        break;
                    }
                }
            }
            let moved = (self.player.x - ox).abs() + (self.player.y - oy).abs();
            self.player.moving = moved > 0.01;
            if self.player.moving {
                self.player.anim += dt * if self.inp.run { 1.6 } else { 1.0 };
                self.trail.push_front((self.player.x, self.player.y, self.player.dir));
                self.trail.truncate(64);
            }
        } else {
            self.player.moving = false;
        }
        self.update_followers();

        // tile events
        let tile = self.player.tile();
        if tile != self.last_tile {
            self.last_tile = tile;
            // warps
            let warp = self.world.as_ref().and_then(|w| w.def.warps.iter().find(|wp| wp.x == tile.0 && wp.y == tile.1).cloned());
            if let Some(wp) = warp {
                if let Some(need) = wp.need {
                    if !self.party.flag(need) {
                        self.queue.push_back(script(wp.deny));
                        // step back
                        let (bx, by) = DIRS[self.player.dir];
                        self.player.x -= bx * 10.0;
                        self.player.y -= by * 10.0;
                        self.last_tile = self.player.tile();
                        return;
                    }
                }
                self.audio.sfx(if self.world.as_ref().map(|w| w.grid.at(tile.0, tile.1) == 'D').unwrap_or(false) { "door" } else { "step" });
                self.pending_warp = Some((wp.to.to_string(), wp.tx, wp.ty, wp.dir));
                self.fade_to(1.0, 5.0);
                return;
            }
            let now = self.triggers_at(tile);
            for i in &now {
                if !self.in_trigger.contains(i) {
                    let s = self.world.as_ref().unwrap().def.triggers[*i].script;
                    self.queue.push_back(script(s));
                }
            }
            self.in_trigger = now;
        }

        // enemy contact
        if self.invuln <= 0.0 {
            let hit = self.world.as_ref().and_then(|w| w.enemies.iter().position(|e| e.alive && (e.x - self.player.x).abs() < 12.0 && (e.y - self.player.y).abs() < 10.0));
            if let Some(i) = hit {
                self.start_encounter(i);
                return;
            }
        }

        if self.inp.confirm {
            self.interact();
        }
    }

    fn update_followers(&mut self) {
        let npcs: Vec<(f32, f32)> = self.world.as_ref().map(|w| w.npcs.iter().filter(|n| n.visible).map(|n| (n.x, n.y)).collect()).unwrap_or_default();
        let clear = |x: f32, y: f32| npcs.iter().all(|&(nx, ny)| (nx - x).abs() > 11.0 || (ny - y).abs() > 9.0);
        for (i, f) in self.followers.iter_mut().enumerate() {
            let mut idx = (i + 1) * 9;
            // if that spot on the trail is occupied by someone we're talking to, hang further back
            while idx + 1 < self.trail.len() && idx < (i + 1) * 9 + 24 {
                let (x, y, _) = self.trail[idx];
                if clear(x, y) {
                    break;
                }
                idx += 2;
            }
            if let Some(&(x, y, d)) = self.trail.get(idx.min(self.trail.len().saturating_sub(1))) {
                if self.trail.len() > idx {
                    f.moving = (f.x - x).abs() + (f.y - y).abs() > 0.05;
                    f.x = x;
                    f.y = y;
                    f.dir = d;
                    if f.moving {
                        f.anim = self.player.anim - 0.15 * (i + 1) as f32;
                    }
                } else {
                    f.moving = false;
                }
            }
            if !self.player.moving {
                f.moving = false;
            }
        }
    }

    fn near_save(&self) -> Option<(i32, i32)> {
        let w = self.world.as_ref()?;
        let (tx, ty) = self.player.tile();
        w.def.saves.iter().find(|s| (s.0 - tx).abs() <= 1 && (s.1 - ty).abs() <= 1).copied()
    }

    fn interact(&mut self) {
        let Some(w) = &self.world else { return };
        let (dx, dy) = DIRS[self.player.dir];
        let (fx, fy) = (self.player.x + dx * 12.0, self.player.y - 4.0 + dy * 12.0);
        // NPCs (including across counters)
        for reach in [1.0f32, 2.0] {
            let (px, py) = (self.player.x + dx * 13.0 * reach, self.player.y + dy * 13.0 * reach);
            if reach > 1.0 {
                let t = w.grid.at((fx / 16.0).floor() as i32, (fy / 16.0).floor() as i32);
                if !matches!(t, 'M' | 'x' | 'X') {
                    break;
                }
            }
            if let Some(i) = w.npcs.iter().position(|n| n.visible && (n.x - px).abs() < 10.0 && (n.y - py).abs() < 10.0 && !n.script.is_empty()) {
                let s = w.npcs[i].script;
                let back = match self.player.dir {
                    0 => 1,
                    1 => 0,
                    2 => 3,
                    _ => 2,
                };
                let wm = self.world.as_mut().unwrap();
                if !wm.npcs[i].id.starts_with("merchant") && wm.npcs[i].id != "innkeep" {
                    wm.npcs[i].dir = back;
                }
                wm.npcs[i].path.clear();
                self.queue.push_back(script(s));
                return;
            }
        }
        // the tile in front of the player (grid-exact), falling back to the pixel probe for off-centre stances
        let (ptx, pty) = self.player.tile();
        let front = (ptx + dx as i32, pty + dy as i32);
        let probe = ((fx / 16.0).floor() as i32, (fy / 16.0).floor() as i32);
        let has_thing = |(x, y): (i32, i32)| {
            w.def.chests.iter().any(|c| c.x == x && c.y == y) || w.def.saves.iter().any(|s| s.0 == x && s.1 == y) || w.def.inspects.iter().any(|i| i.0 == x && i.1 == y)
        };
        let (tx, ty) = if has_thing(front) || !has_thing(probe) { front } else { probe };
        // chests
        if let Some(c) = w.def.chests.iter().find(|c| c.x == tx && c.y == ty).cloned() {
            let key = format!("chest_{}", c.id);
            if !self.party.flag(&key) {
                self.party.flags.insert(key);
                self.audio.sfx("chest");
                if c.item == "gold" {
                    self.party.gold += c.n;
                    self.open_dialog("", &crate::i18n::trf("Found {} Marks!", &[&(c.n).to_string()]), None);
                } else {
                    self.party.add_item(c.item, c.n);
                    let msg = if c.n > 1 { crate::i18n::trf("Found {} x{}!", &[&(item(c.item).name).to_string(), &(c.n).to_string()]) } else { crate::i18n::trf("Found {}!", &[&(item(c.item).name).to_string()]) };
                    self.open_dialog("", &msg, None);
                }
                self.queue_dialog_wait();
            } else {
                self.open_dialog("", "It's empty.", None);
                self.queue_dialog_wait();
            }
            return;
        }
        // save lanterns
        if w.def.saves.iter().any(|s| s.0 == tx && s.1 == ty) {
            self.party.heal_all();
            self.audio.sfx("save");
            self.queue.push_back(vec![
                Cmd::Say("", "The blue flame flickers warmly. Your party is fully restored."),
                crate::engine::script::ask("", "Record your journey?", vec![Cmd::SavePrompt], vec![]),
            ]);
            if crate::game::menus::travel_targets(&self.party).len() >= 2 {
                self.queue.push_back(vec![crate::engine::script::ask("", "The flame hums with the Echo. Ride it to another age?", vec![Cmd::Travel], vec![])]);
            }
            return;
        }
        if let Some(&(_, _, s)) = w.def.inspects.iter().find(|i| i.0 == tx && i.1 == ty) {
            self.queue.push_back(script(s));
        }
    }

    fn queue_dialog_wait(&mut self) {
        // a dialog opened outside scripts: run a no-op script so the field waits for it
        self.stack.push((Rc::new(vec![]), 0));
        self.wait = WaitOn::Dialog;
    }

    fn start_encounter(&mut self, i: usize) {
        let (ex, ey, form) = {
            let w = self.world.as_ref().unwrap();
            (w.enemies[i].x, w.enemies[i].y, w.enemies[i].formation)
        };
        self.battle_enemy = Some(i);
        self.battle_scripted = false;
        let tut = !self.party.flag("tut_battle");
        // button help in the first two battles only (each hint also retires once used)
        let help = !self.party.flag("tut_battle2");
        if let Some(k) = ["tut_battle", "tut_battle2"].into_iter().find(|k| !self.party.flag(k)) {
            self.party.flags.insert(k.into());
        }
        self.begin_battle(form, (ex, ey), false, tut);
        if let Some(b) = &mut self.battle {
            b.help = help && self.bot.is_none() && !self.auto;
        }
    }

    pub(crate) fn begin_battle(&mut self, form: &str, origin: (f32, f32), boss: bool, tut: bool) {
        let mut pos = vec![(self.player.x, self.player.y)];
        for f in &self.followers {
            pos.push((f.x, f.y));
        }
        self.cam_target = None;
        self.update_camera(1.0);
        let mut b = Battle::new(form, &self.party, self.cam, &pos, origin, boss, tut);
        b.auto = self.auto;
        b.rim = match self.world.as_ref().map(|w| w.def.theme) {
            Some(Theme::Hollow | Theme::HollowWorld) => 0.55,
            Some(Theme::Cave | Theme::EmberCave | Theme::FrostCave) => 0.4,
            _ => 0.0,
        };
        self.place_combatants(&mut b);
        self.audio.sfx("confirm");
        self.flash = 0.22;
        self.audio.play_music(b.music());
        self.battle = Some(b);
        self.player.moving = false;
    }

    /// Nudge battle positions off solid ground (cliffs, trees, walls, water, lava) onto the nearest
    /// open tile in view, so nobody fights from inside a tree.
    fn place_combatants(&self, b: &mut Battle) {
        let Some(w) = &self.world else { return };
        let mut taken: Vec<(i32, i32)> = vec![];
        // standable ground: walkable tile with no chest, lantern, solid prop or bystander on it
        let ground = |x: i32, y: i32| -> bool {
            let c = w.grid.at(x, y);
            if solid(c) || c == 'D' || crate::art::tiles::is_water(c) {
                return false;
            }
            if w.def.chests.iter().any(|ch| ch.x == x && ch.y == y) || w.def.saves.iter().any(|sv| sv.0 == x && sv.1 == y) {
                return false;
            }
            let on = |px: f32, py: f32| (px / 16.0).floor() as i32 == x && ((py - 2.0) / 16.0).floor() as i32 == y;
            !w.npcs.iter().any(|n| n.visible && on(n.x, n.y)) && !w.props.iter().any(|pr| pr.visible && pr.solid && on(pr.x, pr.y))
        };
        let in_view = |x: i32, y: i32| -> bool {
            let px = x as f32 * 16.0 + 8.0 - self.cam.x;
            let py = y as f32 * 16.0 + 14.0 - self.cam.y;
            px > 12.0 && px < vw() - 12.0 && py > 30.0 && py < vh() - crate::game::battle::ui_h() - 2.0
        };
        // only ground connected to where the party stands (no stranded fighters on separate ledges)
        let mut linked: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        {
            let start = self.player.tile();
            let (x0, y0) = ((self.cam.x / 16.0).floor() as i32 - 3, (self.cam.y / 16.0).floor() as i32 - 3);
            let (x1, y1) = (x0 + (vw() / 16.0) as i32 + 6, y0 + (vh() / 16.0) as i32 + 6);
            let mut q = std::collections::VecDeque::from([start]);
            linked.insert(start);
            while let Some((x, y)) = q.pop_front() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (x + dx, y + dy);
                    if n.0 >= x0 && n.0 <= x1 && n.1 >= y0 && n.1 <= y1 && !linked.contains(&n) && ground(n.0, n.1) {
                        linked.insert(n);
                        q.push_back(n);
                    }
                }
            }
        }
        for k in 0..b.units.len() {
            let u = &b.units[k];
            if u.enemy && u.flying {
                continue;
            }
            let (tx, ty) = ((u.hx / 16.0).floor() as i32, ((u.hy - 2.0) / 16.0).floor() as i32);
            let free = |x: i32, y: i32| -> bool { in_view(x, y) && ground(x, y) && (linked.len() < 6 || linked.contains(&(x, y))) };
            if free(tx, ty) && !taken.contains(&(tx, ty)) {
                taken.push((tx, ty));
                continue;
            }
            let mut best: Option<(i32, i32, i32)> = None;
            for r in 1i32..=8 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx.abs().max(dy.abs()) != r {
                            continue;
                        }
                        let (nx, ny) = (tx + dx, ty + dy);
                        // stay on our side of the field: heroes don't drift right, enemies don't drift left
                        let side_ok = if u.enemy { dx >= -1 - r / 3 } else { dx <= 1 + r / 3 };
                        if side_ok && free(nx, ny) && !taken.contains(&(nx, ny)) {
                            let d = dx * dx + dy * dy;
                            if best.map(|b| d < b.2).unwrap_or(true) {
                                best = Some((nx, ny, d));
                            }
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            if let Some((nx, ny, _)) = best {
                taken.push((nx, ny));
                let u = &mut b.units[k];
                u.hx = nx as f32 * 16.0 + 8.0;
                u.hy = ny as f32 * 16.0 + 14.0;
            }
        }
    }

    // ------------------------------------------------------------------ actors

    fn update_actors(&mut self, dt: f32) {
        let t = self.t;
        // npc wandering + scripted paths
        let n = self.world.as_ref().map(|w| w.npcs.len()).unwrap_or(0);
        for i in 0..n {
            let (has_path, wander, visible) = {
                let a = &self.world.as_ref().unwrap().npcs[i];
                (!a.path.is_empty(), a.wander, a.visible)
            };
            if has_path {
                self.step_actor_npc(i, dt);
            } else if wander && visible && !self.busy() {
                let mut a = self.world.as_ref().unwrap().npcs[i].clone();
                a.wtimer -= dt;
                if a.wtimer <= 0.0 {
                    a.wtimer = 1.5 + hash2(i as i32, (t * 10.0) as i32, 9) * 2.5;
                    let d = (hash2(i as i32, (t * 7.0) as i32, 11) * 4.0) as usize % 4;
                    let (dx, dy) = DIRS[d];
                    let (nx, ny) = (a.x + dx * 16.0, a.y + dy * 16.0);
                    if (nx - a.home.0).abs() <= 32.0 && (ny - a.home.1).abs() <= 32.0 && !self.blocked(nx, ny, &a.id) {
                        a.path.push_back((nx, ny));
                    }
                    a.dir = d;
                }
                self.world.as_mut().unwrap().npcs[i] = a;
            } else {
                self.world.as_mut().unwrap().npcs[i].moving = false;
            }
        }
        if let Some(w) = &mut self.world {
            for a in &mut w.npcs {
                a.hop = (a.hop - dt).max(0.0);
                if let Some((_, et)) = &mut a.emote {
                    *et -= dt;
                    if *et <= 0.0 {
                        a.emote = None;
                    }
                }
            }
            // field enemies
            let (px, py) = (self.player.x, self.player.y);
            let frozen = self.battle.is_some() || !self.stack.is_empty();
            for e in &mut w.enemies {
                if !e.alive || frozen {
                    continue;
                }
                e.t += dt;
                let d = ((px - e.x).powi(2) + (py - e.y).powi(2)).sqrt();
                if d < 56.0 {
                    e.tgt = (px, py);
                } else if (e.tgt.0 - e.x).abs() + (e.tgt.1 - e.y).abs() < 2.0 || e.t > 3.0 {
                    e.t = 0.0;
                    let a = hash2(e.x as i32, (self.t * 3.0) as i32, 5) * std::f32::consts::TAU;
                    e.tgt = (e.home.0 + a.cos() * 22.0, e.home.1 + a.sin() * 14.0);
                }
                let (vx, vy) = (e.tgt.0 - e.x, e.tgt.1 - e.y);
                let l = (vx * vx + vy * vy).sqrt().max(0.001);
                let sp = if d < 56.0 { 34.0 } else { 18.0 };
                let (nx, ny) = (e.x + vx / l * sp * dt, e.y + vy / l * sp * dt);
                let tx = (nx / 16.0).floor() as i32;
                let ty = ((ny - 2.0) / 16.0).floor() as i32;
                let c = w.grid.at(tx, ty);
                let flying = enemy(&e.sprite).flying;
                if (!solid(c) || flying && !matches!(c, 'H' | 'R' | 'r' | 'h' | 'C' | 'S' | 'B')) && c != '\0' && ((nx - e.home.0).abs() < 70.0 && (ny - e.home.1).abs() < 60.0) {
                    e.x = nx;
                    e.y = ny;
                }
                if vx.abs() > 0.5 {
                    e.flip = vx > 0.0;
                }
            }
            for p in &mut w.props {
                if p.mdur > 0.0 {
                    p.mt += dt;
                    let k = (p.mt / p.mdur).min(1.0);
                    let k = k * k * (3.0 - 2.0 * k);
                    p.off = p.from + (p.to - p.from) * k;
                    if p.mt >= p.mdur {
                        p.mdur = 0.0;
                    }
                }
            }
        }
        // scripted player / follower movement
        if !self.player.path.is_empty() {
            let mut a = self.player.clone();
            step_actor(&mut a, dt);
            self.player = a;
            self.trail.push_front((self.player.x, self.player.y, self.player.dir));
            self.trail.truncate(64);
            self.update_followers();
        }
        for f in &mut self.followers {
            if !f.path.is_empty() {
                step_actor(f, dt);
            }
            f.hop = (f.hop - dt).max(0.0);
            if let Some((_, et)) = &mut f.emote {
                *et -= dt;
                if *et <= 0.0 {
                    f.emote = None;
                }
            }
        }
        self.player.hop = (self.player.hop - dt).max(0.0);
        if let Some((_, et)) = &mut self.player.emote {
            *et -= dt;
            if *et <= 0.0 {
                self.player.emote = None;
            }
        }
    }

    fn step_actor_npc(&mut self, i: usize, dt: f32) {
        let w = self.world.as_mut().unwrap();
        step_actor(&mut w.npcs[i], dt);
    }

    fn actor_mut(&mut self, id: &str) -> Option<&mut Actor> {
        if id == "player" || id == "wren" {
            return Some(&mut self.player);
        }
        if let Some(w) = &mut self.world {
            if let Some(i) = w.npcs.iter().position(|n| n.id == id) {
                return Some(&mut w.npcs[i]);
            }
        }
        self.followers.iter_mut().find(|f| f.id == id)
    }

    // ------------------------------------------------------------------ dialogue

    pub fn open_dialog(&mut self, speaker: &str, text: &str, ask: Option<(Block, Block)>) {
        // control placeholders ({A}, {MOVE}...) name the buttons of the device in use
        let text = &self.inp.sub(crate::i18n::tr(text));
        let box_w = vw() - 28.0 - if self.assets.portrait(speaker).is_some() { 44.0 } else { 0.0 };
        let lines = self.assets.font.wrap(text, box_w);
        let per = if is_wide() { 3 } else { 4 };
        let pages: Vec<Vec<String>> = lines.chunks(per).map(|c| c.to_vec()).collect();
        self.dialog = Some(Dialog { speaker: speaker.to_string(), pages, page: 0, chars: 0.0, ask: ask.map(|(y, n)| (0, y, n)) });
    }

    fn update_dialog(&mut self, dt: f32) {
        let Some(d) = &mut self.dialog else { return };
        let total: usize = d.pages[d.page].iter().map(|l| l.chars().count()).sum();
        let before = d.chars as usize;
        d.chars += dt * 60.0;
        if (d.chars as usize) / 3 != before / 3 && (d.chars as usize) < total {
            self.audio.sfx("talk");
        }
        let full = d.chars as usize >= total;
        let last = d.page + 1 >= d.pages.len();
        if full && last {
            if let Some((c, _, _)) = &mut d.ask {
                if self.inp.up_p || self.inp.down_p {
                    *c = 1 - *c;
                    self.audio.sfx("cursor");
                }
            }
        }
        if self.inp.confirm || (self.inp.cancel && d.ask.is_none()) {
            if !full {
                d.chars = total as f32;
            } else if !last {
                d.page += 1;
                d.chars = 0.0;
                self.audio.sfx("cursor");
            } else {
                let d = self.dialog.take().unwrap();
                if let Some((c, yes, no)) = d.ask {
                    self.audio.sfx("confirm");
                    self.stack.push((if c == 0 { yes } else { no }, 0));
                }
                if matches!(self.wait, WaitOn::Dialog) {
                    self.wait = WaitOn::None;
                }
            }
            self.inp.clear();
        } else if self.inp.cancel {
            if let Some((c, _, _)) = &mut d.ask {
                *c = 1;
            }
        }
    }

    // ------------------------------------------------------------------ scripts

    fn run_scripts(&mut self, dt: f32) {
        for _ in 0..200 {
            // check wait
            match &mut self.wait {
                WaitOn::None => {}
                WaitOn::Time(t) => {
                    *t -= dt;
                    if *t > 0.0 {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Dialog => {
                    if self.dialog.is_some() {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Move(id) => {
                    let id = id.clone();
                    let done = self.actor_mut(&id).map(|a| a.path.is_empty()).unwrap_or(true);
                    if !done {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Fade => {
                    if self.fade != self.fade_target {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Battle => {
                    if self.battle.is_some() {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Ui => {
                    if !matches!(self.mode, Mode::Field) {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
                WaitOn::Card => {
                    if self.card.is_some() {
                        return;
                    }
                    self.wait = WaitOn::None;
                }
            }
            if !matches!(self.mode, Mode::Field) {
                return;
            }
            // fetch next command
            let cmd = loop {
                let Some((blk, pc)) = self.stack.last_mut() else { break None };
                if *pc < blk.len() {
                    let c = blk[*pc].clone();
                    *pc += 1;
                    break Some(c);
                }
                self.stack.pop();
            };
            let Some(cmd) = cmd else {
                if let Some(next) = self.queue.pop_front() {
                    self.stack.push((Rc::new(next), 0));
                    continue;
                }
                return;
            };
            self.exec(cmd);
        }
    }

    fn exec(&mut self, cmd: Cmd) {
        use Cmd::*;
        match cmd {
            Say(who, text) => {
                self.open_dialog(who, text, None);
                self.wait = WaitOn::Dialog;
            }
            Ask(who, q, y, n) => {
                self.open_dialog(who, q, Some((y, n)));
                self.wait = WaitOn::Dialog;
            }
            MoveTo(id, tx, ty) => {
                if let Some(a) = self.actor_mut(id) {
                    let (gx, gy) = tile_center(tx, ty);
                    a.path.clear();
                    a.path.push_back((gx, a.y));
                    a.path.push_back((gx, gy));
                    self.wait = WaitOn::Move(id.to_string());
                }
            }
            Step(id, dx, dy) => {
                if let Some(a) = self.actor_mut(id) {
                    let (gx, gy) = (a.x + dx as f32 * 16.0, a.y + dy as f32 * 16.0);
                    a.path.push_back((gx, a.y));
                    a.path.push_back((gx, gy));
                    self.wait = WaitOn::Move(id.to_string());
                }
            }
            Face(id, d) => {
                if let Some(a) = self.actor_mut(id) {
                    a.dir = d;
                }
            }
            Jump(id) => {
                if let Some(a) = self.actor_mut(id) {
                    a.hop = 0.4;
                }
                self.audio.sfx("jump");
            }
            Emote(id, c) => {
                if let Some(a) = self.actor_mut(id) {
                    a.emote = Some((c, 1.2));
                }
                self.audio.sfx("cursor");
            }
            Wait(t) => self.wait = WaitOn::Time(t),
            FadeOut(t) => {
                self.fade_white = false;
                self.fade_to(1.0, 1.0 / t.max(0.01));
                self.wait = WaitOn::Fade;
            }
            FadeWhite(t) => {
                self.fade_white = true;
                self.fade_to(1.0, 1.0 / t.max(0.01));
                self.wait = WaitOn::Fade;
            }
            FadeIn(t) => {
                self.fade_to(0.0, 1.0 / t.max(0.01));
                self.wait = WaitOn::Fade;
            }
            Music(m) => self.audio.play_music(m),
            StopMusic => {
                self.audio.stop_music();
            }
            Sfx(s) => self.audio.sfx(s),
            Flag(f) => {
                self.party.flags.insert(f.to_string());
                self.refresh_props();
            }
            Unflag(f) => {
                self.party.flags.remove(f);
            }
            If(f, y, n) => {
                let b = if self.party.flag(f) { y } else { n };
                self.stack.push((b, 0));
            }
            Unlock(y, n) => {
                if crate::store::unlocked() || self.auto || self.bot.is_some() {
                    self.stack.push((y, 0));
                } else {
                    self.mode = Mode::Unlock(unlock::UnlockState::new(y, n));
                    self.wait = WaitOn::Ui;
                }
            }
            ToTitle => {
                self.stack.clear();
                self.queue.clear();
                self.wait = WaitOn::None;
                self.battle = None;
                self.dialog = None;
                self.card = None;
                self.tint = false;
                self.audio.stop_music();
                self.mode = Mode::Title(TitleState::new());
            }
            IfMember(m, y, n) => {
                let b = if self.party.has(m) { y } else { n };
                self.stack.push((b, 0));
            }
            IfItem(it, y, n) => {
                let b = if self.party.count(it) > 0 { y } else { n };
                self.stack.push((b, 0));
            }
            Warp(m, x, y, d) => {
                self.load_map(m, x, y, d, true);
            }
            Give(id, n) => {
                self.party.add_item(id, n);
                self.audio.sfx("item");
                let msg = if n > 1 { crate::i18n::trf("Received {} x{}.", &[&(item(id).name).to_string(), &(n).to_string()]) } else { crate::i18n::trf("Received {}.", &[&(item(id).name).to_string()]) };
                self.open_dialog("", &msg, None);
                self.wait = WaitOn::Dialog;
            }
            Take(id, n) => self.party.add_item(id, -n),
            Gold(n) => self.party.gold += n,
            Join(id) => {
                self.party.join(id);
                let mut a = Actor::new(id, id, 0, 0, 0);
                let pos = self.world.as_ref().and_then(|w| w.npcs.iter().find(|n| n.id == id)).map(|n| (n.x, n.y, n.dir));
                let (x, y, d) = pos.unwrap_or((self.player.x, self.player.y, self.player.dir));
                a.x = x;
                a.y = y;
                a.dir = d;
                if let Some(w) = &mut self.world {
                    w.npcs.retain(|n| n.id != id);
                }
                self.followers.push(a);
                self.trail.clear();
                self.audio.sfx("levelup");
                let name = hero(id).name;
                let msg: &'static str = Box::leak(crate::i18n::trf("{} joined the party!", &[&(name).to_string()]).into_boxed_str());
                self.open_dialog("", msg, None);
                self.wait = WaitOn::Dialog;
            }
            Battle(form, boss) => {
                let origin = (self.cam.x + vw() * 0.75, self.cam.y + vh() * 0.25);
                self.battle_scripted = true;
                self.battle_enemy = None;
                self.begin_battle(form, origin, boss, false);
                self.wait = WaitOn::Battle;
            }
            Shake(t) => self.shake = t,
            Flash(t) => self.flash = t,
            Show(id) | Hide(id) => {
                let vis = matches!(cmd, Show(_));
                if let Some(w) = &mut self.world {
                    for n in w.npcs.iter_mut().filter(|n| n.id == id) {
                        n.visible = vis;
                    }
                    for p in w.props.iter_mut().filter(|p| p.id == id) {
                        p.visible = vis;
                    }
                }
            }
            PropMove(id, dx, dy, secs) => {
                if let Some(w) = &mut self.world {
                    for p in w.props.iter_mut().filter(|p| p.id == id) {
                        p.from = p.off;
                        p.to = p.off + vec2(dx, dy);
                        p.mt = 0.0;
                        p.mdur = secs.max(0.01);
                    }
                }
            }
            HealAll => self.party.heal_all(),
            Shop(id) => {
                self.mode = Mode::Shop(ShopState::new(id));
                self.wait = WaitOn::Ui;
            }
            Inn(cost) => {
                // a night's rest lets the wilds fill up again
                if self.party.gold >= cost {
                    self.cleared.clear();
                }
                if self.party.gold < cost {
                    self.stack.push((crate::engine::script::b(vec![Say("", "You don't have enough Marks.")]), 0));
                } else {
                    self.party.gold -= cost;
                    let music = self.world.as_ref().map(|w| w.def.music).unwrap_or("field");
                    self.stack.push((
                        crate::engine::script::b(vec![StopMusic, FadeOut(0.7), Sfx("inn"), Wait(2.2), HealAll, Music(music), FadeIn(0.7), Say("", "Everyone feels rested and restored!")]),
                        0,
                    ));
                }
            }
            SavePrompt => {
                // the autoplay test bot must never overwrite the player's real save slots
                if !self.auto {
                    self.mode = Mode::SaveLoad(SaveState::new(true));
                    self.wait = WaitOn::Ui;
                }
            }
            Banner(a, b) => self.banner = Some((a.to_string(), b.to_string(), 3.5)),
            Cam(x, y) => {
                let (cx, cy) = tile_center(x, y);
                self.cam_target = Some(vec2(cx, cy));
            }
            CamReset => self.cam_target = None,
            Tint(on) => self.tint = on,
            Card(a, b, secs) => {
                self.card = Some((a.to_string(), b.to_string(), 0.0, secs));
                self.wait = WaitOn::Card;
            }
            Gather => {
                for f in &mut self.followers {
                    f.x = self.player.x;
                    f.y = self.player.y;
                }
                self.trail.clear();
            }
            Spread => {}
            PartyVisible(v) => self.party_visible = v,
            PlaceMember(id, x, y, d) => {
                let (px, py) = tile_center(x, y);
                if let Some(f) = self.followers.iter_mut().find(|f| f.id == id) {
                    f.x = px;
                    f.y = py;
                    f.dir = d;
                }
            }
            Travel => {
                self.mode = Mode::Travel(0);
                self.wait = WaitOn::Ui;
            }
            ChapterEnd => {
                self.party.flags.insert("game_clear".into());
                self.audio.play_music("finale");
                self.mode = Mode::Credits(0.0);
                self.stack.clear();
                self.queue.clear();
            }
            Rift(x, y, on) => {
                self.rift = if on {
                    let (px, py) = tile_center(x, y);
                    Some((px, py - 8.0, 0.0))
                } else {
                    None
                };
            }
            SetTile(x, y, c) => {
                if let Some(w) = &mut self.world {
                    w.grid.set(x, y, c);
                    w.tex = render_map(&w.grid, w.def.theme);
                }
            }
        }
    }

    fn refresh_props(&mut self) {
        let flags = self.party.flags.clone();
        if let Some(w) = &mut self.world {
            for (p, d) in w.props.iter_mut().zip(w.def.props.iter()) {
                if let Some(f) = d.show_if {
                    if flags.contains(f) {
                        p.visible = true;
                    }
                }
            }
            // mods applied live
            let mods: Vec<_> = w.def.mods.iter().filter(|m| flags.contains(m.0) && w.grid.at(m.1, m.2) != m.3).cloned().collect();
            if !mods.is_empty() {
                for (_, x, y, c) in mods {
                    w.grid.set(x, y, c);
                }
                w.tex = render_map(&w.grid, w.def.theme);
            }
        }
    }

    pub fn queue_script(&mut self, id: &str) {
        self.queue.push_back(script(id));
    }

    pub fn debug_state(&self) -> String {
        format!(
            "mode={} stack={} queue={} wait={} dialog={} card={} fade={:.2}->{:.2} flags={:?}",
            match self.mode { Mode::Title(_) => "title", Mode::Field => "field", Mode::Menu(_) => "menu", Mode::Shop(_) => "shop", Mode::SaveLoad(_) => "saveload", Mode::GameOver(_) => "gameover", Mode::Credits(_) => "credits", Mode::Travel(_) => "travel", Mode::Unlock(_) => "unlock" },
            self.stack.len(),
            self.queue.len(),
            match &self.wait { WaitOn::None => "none".to_string(), WaitOn::Time(t) => format!("time {:.1}", t), WaitOn::Dialog => "dialog".into(), WaitOn::Move(a) => format!("move {}", a), WaitOn::Fade => "fade".into(), WaitOn::Battle => "battle".into(), WaitOn::Ui => "ui".into(), WaitOn::Card => "card".into() },
            self.dialog.as_ref().map(|d| d.pages.first().and_then(|p| p.first()).cloned().unwrap_or_default()).unwrap_or_default(),
            self.card.is_some(),
            self.fade,
            self.fade_target,
            self.party.flags
        )
    }

    pub fn save_to(&self, slot: usize) -> bool {
        let data = self.party.serialize(&self.map_id, self.player.x, self.player.y);
        write_save(slot, &data)
    }

    // ------------------------------------------------------------------ drawing

    pub fn draw_world(&self) {
        let Some(w) = &self.world else { return };
        let frame = ((self.t * 2.5) as usize) % 4;
        draw_texture(&w.tex[frame], 0.0, 0.0, WHITE);
        // y-sorted drawables
        enum D<'a> {
            Obj(char, f32, f32, u32),
            Actor(&'a Actor),
            Enemy(&'a FieldEnemy),
            Chest(f32, f32, bool),
            Lantern(f32, f32),
            Prop(&'a Prop),
        }
        let mut list: Vec<(f32, D)> = vec![];
        let (cx0, cy0, cx1, cy1) = (self.cam.x - 32.0, self.cam.y - 16.0, self.cam.x + vw() + 32.0, self.cam.y + vh() + 48.0);
        for &(c, x, y, v) in &w.objects {
            if x > cx0 && x < cx1 && y > cy0 && y < cy1 {
                list.push((y, D::Obj(c, x, y, v)));
            }
        }
        for n in &w.npcs {
            if n.visible {
                list.push((n.y, D::Actor(n)));
            }
        }
        let in_battle = self.battle.is_some();
        if !in_battle {
            if self.party_visible {
                for f in self.followers.iter().rev() {
                    if f.visible {
                        list.push((f.y - 0.01, D::Actor(f)));
                    }
                }
            }
            if self.player.visible {
                list.push((self.player.y, D::Actor(&self.player)));
            }
        }
        for e in w.enemies.iter() {
            if e.alive && !in_battle {
                list.push((e.y, D::Enemy(e)));
            }
        }
        for c in &w.def.chests {
            let (x, y) = tile_center(c.x, c.y);
            list.push((y, D::Chest(x, y, self.party.flag(&format!("chest_{}", c.id)))));
        }
        for s in &w.def.saves {
            let (x, y) = tile_center(s.0, s.1);
            list.push((y, D::Lantern(x, y)));
        }
        for p in &w.props {
            if p.visible {
                list.push((p.y + if p.kind == "bell" { 40.0 } else { 0.0 }, D::Prop(p)));
            }
        }
        list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, d) in &list {
            match d {
                D::Obj(c, x, y, v) => {
                    let tex = self.assets.object(*c, w.def.theme, *v);
                    draw_texture(tex, (x - tex.width() / 2.0).round(), (y - tex.height()).round(), WHITE);
                }
                D::Actor(a) => self.draw_actor(a),
                D::Enemy(e) => {
                    let frames = self.assets.monster(&e.sprite);
                    let tex = &frames[((self.t * 2.0 + e.home.0) as usize) % frames.len()];
                    let fly = if enemy(&e.sprite).flying { (self.t * 3.0).sin() * 2.0 - 5.0 } else { 0.0 };
                    draw_ellipse(e.x.round(), e.y.round(), tex.width() * 0.3, 2.5, 0.0, Color::new(0.0, 0.0, 0.1, 0.3));
                    draw_tex(tex, e.x - tex.width() / 2.0, e.y - tex.height() + fly, e.flip);
                }
                D::Chest(x, y, open) => {
                    draw_tex(&self.assets.chest[*open as usize], x - 8.0, y - 14.0, false);
                }
                D::Lantern(x, y) => {
                    let f = ((self.t * 6.0) as usize) % 4;
                    let glow = 0.18 + (self.t * 3.0).sin() * 0.05;
                    draw_circle(*x, y - 12.0, 12.0, Color::new(0.3, 0.6, 1.0, glow));
                    draw_tex(&self.assets.lantern[f], x - 8.0, y - 22.0, false);
                }
                D::Prop(p) => self.draw_prop(p, w),
            }
        }
        // emotes
        for a in w.npcs.iter().chain(std::iter::once(&self.player)).chain(self.followers.iter()) {
            if let Some((c, _)) = a.emote {
                let s = c.to_string();
                let top = a.y - crate::art::chars::FH - 15.0;
                ui::window(a.x - 6.0, top, 12.0, 13.0);
                self.assets.font.draw_center(&s, a.x + 0.5, top + 2.0, if c == '!' { ui::gold() } else { WHITE });
            }
        }
        if let Some(a) = &self.amb {
            a.draw_world(&self.fxa, self.cam);
        }
        if let Some((rx, ry, rt)) = self.rift {
            draw_rift(rx, ry, rt);
        }
        if let Some(b) = &self.battle {
            // dim the field so the combatants stand out
            fill(self.cam.x - 2.0, self.cam.y - 2.0, vw() + 4.0, vh() + 4.0, Color::new(0.02, 0.03, 0.09, 0.32 * b.dim()));
            b.draw_world(&self.assets);
        }
    }

    fn draw_actor(&self, a: &Actor) {
        let sheet = self.assets.sheet(&a.look);
        let frame = if a.moving { crate::art::chars::walk_frame(a.anim) } else { crate::art::chars::F_STAND };
        let hop = if a.hop > 0.0 { -((a.hop / 0.4 * std::f32::consts::PI).sin() * 10.0) } else { 0.0 };
        draw_texture(&self.assets.shadow, (a.x - 8.0).round(), (a.y - 3.0).round(), WHITE);
        sheet.draw(a.x, a.y + 1.0 + hop, a.dir, frame, WHITE);
    }

    fn draw_prop(&self, p: &Prop, w: &World) {
        if let Some(mid) = p.kind.strip_prefix("mon:") {
            // a boss waiting on the field; hidden while its battle is on screen
            if self.battle.is_some() {
                return;
            }
            let frames = self.assets.monster(mid);
            let tex = &frames[((self.t * 2.0) as usize) % frames.len().max(1)];
            draw_ellipse(p.x.round(), p.y.round(), tex.width() * 0.3, 3.0, 0.0, Color::new(0.0, 0.0, 0.1, 0.3));
            draw_tex(tex, (p.x - tex.width() / 2.0).round(), (p.y - tex.height()).round(), false);
            return;
        }
        let Some(tex) = self.assets.props.get(p.kind) else { return };
        let x = (p.x + p.off.x - tex.width() / 2.0).round();
        let y = (p.y + p.off.y - tex.height()).round();
        if p.kind == "bell" && w.def.id == "saltmere" {
            // submerged part hidden below the waterline
            let water = p.y;
            let vis_h = (water - y).clamp(0.0, tex.height());
            if vis_h > 0.0 {
                draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { source: Some(Rect::new(0.0, 0.0, tex.width(), vis_h)), ..Default::default() });
                fill(x + 2.0, water - 1.0, tex.width() - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            return;
        }
        if p.kind == "bell" {
            let sway = (self.t * 1.2).sin() * 1.0;
            draw_tex(tex, x + sway, y, false);
            return;
        }
        if p.kind == "ow_village" || p.kind == "ow_cave" || p.kind == "ow_shrine" || p.kind == "ow_maw" {
            draw_tex(tex, x, y + 4.0, false);
            return;
        }
        draw_tex(tex, x, y, false);
    }

    /// Screen-space overlays (dialog, banners, fades).
    pub fn draw_overlay(&self) {
        let f = &self.assets.font;
        if let Some(a) = &self.amb {
            let focus = if self.battle.is_some() { vec2(vw() * 0.4, vh() * 0.42) } else { vec2(self.player.x - self.cam.x, self.player.y - 12.0 - self.cam.y) };
            let mut extra = vec![];
            if let Some((rx, ry, rt)) = self.rift {
                extra.push((rx, ry, Color::new(0.5, 0.8, 1.0, 0.7), 40.0 * (rt * 1.5).min(1.0)));
            }
            a.draw_lighting(&self.fxa, self.cam, focus, &extra);
        }
        if self.tint {
            fill(0.0, 0.0, vw(), vh(), Color::new(0.55, 0.05, 0.12, 0.28));
        }
        if let Some(b) = &self.battle {
            b.draw_ui(&self.assets, &self.party);
        }
        if let Some((a, b, t)) = &self.banner {
            let alpha = (t.min(1.0)).min((3.5 - t) * 4.0).clamp(0.0, 1.0);
            let w = f.width(a).max(f.width(b)) + 24.0;
            let h = if b.is_empty() { 18.0 } else { 28.0 };
            let x = (vw() - w) / 2.0;
            // keep clear of the party: drop to the bottom when the player stands near the top of the screen
            let top = if self.player.y - self.cam.y < 76.0 { vh() - h - 22.0 } else { 16.0 };
            fill(x, top, w, h, Color::new(0.03, 0.05, 0.15, 0.88 * alpha));
            fill(x, top, w, 1.0, Color::new(1.0, 0.85, 0.4, alpha));
            fill(x, top + h - 1.0, w, 1.0, Color::new(1.0, 0.85, 0.4, alpha));
            f.draw_center(a, vw() / 2.0, top + 4.0, with_alpha(ui::gold(), alpha));
            if !b.is_empty() {
                f.draw_center(b, vw() / 2.0, top + 14.0, with_alpha(WHITE, alpha));
            }
        }
        self.draw_hints();
        if let Some(d) = &self.dialog {
            self.draw_dialog(d);
        }
        if self.flash > 0.0 {
            fill(0.0, 0.0, vw(), vh(), Color::new(1.0, 1.0, 1.0, (self.flash * 2.0).min(0.9)));
        }
        if self.fade > 0.0 {
            let c = if self.fade_white { Color::new(1.0, 1.0, 1.0, self.fade) } else { Color::new(0.0, 0.0, 0.0, self.fade) };
            fill(0.0, 0.0, vw(), vh(), c);
        }
        if let Some((a, b, t, dur)) = &self.card {
            fill(0.0, 0.0, vw(), vh(), if self.fade_white && self.fade >= 1.0 { WHITE } else { BLACK });
            let col = if self.fade_white && self.fade >= 1.0 { hex("#203060") } else { WHITE };
            let alpha = (t * 1.5).min(1.0).min((dur - t) * 1.5).clamp(0.0, 1.0);
            let lines = f.wrap(b, vw() - 40.0);
            let mut y = vh() / 2.0 - lines.len() as f32 * 6.0;
            if !a.is_empty() {
                f.draw(a, ((vw() - f.width(a)) / 2.0).round(), y - 16.0, with_alpha(ui::gold(), alpha));
            }
            for l in &lines {
                f.draw(l, ((vw() - f.width(l)) / 2.0).round(), y, with_alpha(col, alpha));
                y += 12.0;
            }
        }
    }

    fn draw_dialog(&self, d: &Dialog) {
        let f = &self.assets.font;
        let lines = d.pages[d.page].len().max(if is_wide() { 3 } else { 4 });
        let lh = f.line_h();
        let h = (10.0 + lines as f32 * lh).max(if self.assets.portrait(&d.speaker).is_some() { 46.0 } else { 0.0 });
        let top_side = self.player.y - self.cam.y > vh() * 0.62;
        let y = if top_side { 6.0 } else { vh() - h - 6.0 };
        ui::window(6.0, y, vw() - 12.0, h);
        if !d.speaker.is_empty() {
            let w = f.width(&d.speaker) + 12.0;
            let ny = if top_side { y + h - 2.0 } else { y - 12.0 };
            ui::window(10.0, ny, w, 14.0);
            f.draw_sh(&d.speaker, 16.0, ny + 2.0, ui::gold());
        }
        let mut tx = 14.0;
        if let Some(p) = self.assets.portrait(&d.speaker) {
            let py = y + (h - 40.0) / 2.0;
            fill(11.0, py - 1.0, 42.0, 42.0, Color::new(0.0, 0.0, 0.1, 0.5));
            draw_texture(p, 12.0, py.round(), WHITE);
            tx = 58.0;
        }
        let mut left = d.chars as usize;
        for (i, l) in d.pages[d.page].iter().enumerate() {
            let n = l.chars().count();
            let shown: String = l.chars().take(left).collect();
            left = left.saturating_sub(n);
            f.draw_sh(&shown, tx, y + 6.0 + i as f32 * lh, WHITE);
        }
        let total: usize = d.pages[d.page].iter().map(|l| l.chars().count()).sum();
        let done = d.chars as usize >= total;
        if done {
            if let Some((c, _, _)) = &d.ask {
                if d.page + 1 >= d.pages.len() {
                    let bx = vw() - 60.0;
                    let by = y - 28.0;
                    ui::window(bx, by.max(2.0), 48.0, 26.0);
                    f.draw_sh("Yes", bx + 16.0, by.max(2.0) + 4.0, WHITE);
                    f.draw_sh("No", bx + 16.0, by.max(2.0) + 13.0, WHITE);
                    ui::cursor(f, bx + 6.0, by.max(2.0) + 4.0 + *c as f32 * 9.0, self.t);
                    return;
                }
            }
            ui::down_cursor(f, vw() - 22.0, y + h - 9.0, self.t);
        }
    }
}

fn step_actor(a: &mut Actor, dt: f32) {
    let Some(&(gx, gy)) = a.path.front() else {
        a.moving = false;
        return;
    };
    let speed = 64.0;
    let (dx, dy) = (gx - a.x, gy - a.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 0.5 {
        a.x = gx;
        a.y = gy;
        a.path.pop_front();
        if a.path.is_empty() {
            a.moving = false;
        }
        return;
    }
    let s = (speed * dt).min(d);
    a.x += dx / d * s;
    a.y += dy / d * s;
    a.moving = true;
    a.anim += dt;
    a.dir = if dx.abs() > dy.abs() {
        if dx < 0.0 { 2 } else { 3 }
    } else if dy < 0.0 {
        1
    } else {
        0
    };
}

pub fn draw_rift(x: f32, y: f32, t: f32) {
    let grow = (t * 1.5).min(1.0);
    for i in 0..5 {
        let r = (26.0 - i as f32 * 4.5) * grow;
        let a = 0.25 + i as f32 * 0.12;
        let col = if i % 2 == 0 { Color::new(0.4, 0.8, 1.0, a) } else { Color::new(0.7, 0.5, 1.0, a) };
        draw_ellipse(x, y, r * 1.2, r * 0.8, t * 60.0 * if i % 2 == 0 { 1.0 } else { -1.0 }, col);
    }
    draw_ellipse(x, y, 5.0 * grow, 3.5 * grow, 0.0, WHITE);
    for k in 0..12 {
        let ang = t * 2.5 + k as f32 * 0.52;
        let rr = 30.0 * grow * (1.0 - ((t * 0.8 + k as f32 * 0.13) % 1.0));
        fill(x + ang.cos() * rr * 1.2, y + ang.sin() * rr * 0.8, 2.0, 2.0, Color::new(0.8, 0.95, 1.0, 0.9));
    }
}

pub fn settings_path() -> std::path::PathBuf {
    save_dir().join("settings.txt")
}

/// Set once the player has picked a screen format themselves (Options / F2).
/// Until then phones default to 16:9, which fills a phone screen far better than 4:3.
static SCREEN_CHOSEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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
                ["screen_chosen", v] => SCREEN_CHOSEN.store(*v == "1", std::sync::atomic::Ordering::Relaxed),
                _ => {}
            }
        }
    }
    if crate::platform::MOBILE && !SCREEN_CHOSEN.load(std::sync::atomic::Ordering::Relaxed) {
        s.wide = true;
    }
    s
}

pub fn save_settings(s: &Settings) {
    let chosen = SCREEN_CHOSEN.load(std::sync::atomic::Ordering::Relaxed) as i32;
    let lang = if s.lang.is_empty() { "auto" } else { s.lang.as_str() };
    let txt = format!("wide {}\nmusic {}\nsfx {}\nfullscreen {}\nscreen_chosen {}\npad_labels {}\nlang {}\n", s.wide as i32, s.music, s.sfx, s.fullscreen as i32, chosen, s.pad_labels, lang);
    let _ = std::fs::write(settings_path(), txt);
}

#[allow(dead_code)]
pub fn theme_name(t: Theme) -> &'static str {
    match t {
        Theme::Present => "present",
        _ => "other",
    }
}
