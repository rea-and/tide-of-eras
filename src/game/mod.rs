//! Core game state and the per-frame update; the submodules implement each part of it.
pub mod battle;
mod draw;
mod encounter;
mod events;
mod field;
pub mod hints;
pub mod journal;
pub mod unlock;
pub mod menus;
pub mod party;
pub mod save;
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
use crate::game::save::*;
use crate::engine::script::{Block, Cmd};
use crate::content::story::script;
use crate::engine::ui;
use crate::content::world::*;
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::rc::Rc;

/// Seconds of free walking between autosaves.
const AUTOSAVE_SECS: f32 = 60.0;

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
    /// write the autosave slot (only the real game does; bots and screenshot tools must not)
    pub autosave: bool,
    autosave_due: bool,
    autosave_t: f32,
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
            autosave: false,
            autosave_due: false,
            autosave_t: 0.0,
        }
    }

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
        let Some((p, map, x, y)) = read_save(slot) else { return false };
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
        // don't replace a newer autosave until the player has actually moved on from this save
        self.autosave_due = false;
        self.autosave_t = 0.0;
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
                let alive = !self.party.cleared.contains(&(id.to_string(), k));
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
        self.audio.prefetch(std::iter::once(music).chain(def.warps.iter().map(|w| map_def(w.to).music)));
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
        self.autosave_due = true;
        self.invuln = 1.0;
        self.rift = None;
        if self.battle.is_none() {
            self.audio.play_music(music);
        }
        if run_enter && !on_enter.is_empty() {
            self.queue.push_back(script(on_enter));
        }
    }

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
                            self.party.cleared.insert((self.map_id.clone(), e));
                        }
                        self.autosave_due = true;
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
                self.autosave_t += dt;
                if self.autosave_due || self.autosave_t > AUTOSAVE_SECS {
                    self.autosave_now();
                }
            }
        }
        if self.pending_warp.is_some() && self.fade >= 1.0 && !self.busy() {
            let (m, x, y, d) = self.pending_warp.take().unwrap();
            self.load_map(&m, x, y, d, true);
            self.fade_to(0.0, 4.0);
        }
        self.update_camera(dt);
    }

    fn fade_to(&mut self, target: f32, speed: f32) {
        self.fade_target = target;
        self.fade_speed = speed;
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

    /// Write the autosave slot if the party is standing freely on a map. Called after entering a map,
    /// after a won battle, every minute of walking, and when the app goes to the background.
    pub fn autosave_now(&mut self) {
        let free = self.world.is_some() && !self.busy() && self.battle.is_none() && self.pending_warp.is_none() && matches!(self.mode, Mode::Field | Mode::Menu(_));
        if self.autosave && free {
            self.save_to(AUTOSAVE);
            self.autosave_due = false;
            self.autosave_t = 0.0;
        }
    }

    pub fn save_to(&self, slot: usize) -> bool {
        let data = self.party.serialize(&self.map_id, self.player.x, self.player.y);
        write_save(slot, &data)
    }
}
