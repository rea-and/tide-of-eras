//! First-playthrough guidance on the field: small button prompts that name the right button for
//! the device in use (keyboard, gamepad or touch) and retire once the player has got the idea.
//!
//! - facing someone or something: `[Z] Talk` / `Open` / `Examine` / `Rest` (until used 6 times)
//! - walking for a while without running: how to run (until the player has run)
//! - after a little exploring: `[C] Menu: the Journal shows your next goal` (until the menu is opened)
use super::*;
use crate::engine::input::Device;

#[derive(Default)]
pub struct Hints {
    /// field time with the player in control
    control_t: f32,
    walk_t: f32,
    run_t: f32,
    uses: u32,
    /// (which prompt, fade 0..1)
    pub shown: Option<(Prompt, f32)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prompt {
    Act(&'static str),
    Run,
    Menu,
}

impl Game {
    /// What pressing confirm would do right now on the field, if anything.
    pub(crate) fn facing(&self) -> Option<&'static str> {
        let w = self.world.as_ref()?;
        let (dx, dy) = DIRS[self.player.dir];
        let (fx, fy) = (self.player.x + dx * 12.0, self.player.y - 4.0 + dy * 12.0);
        for reach in [1.0f32, 2.0] {
            let (px, py) = (self.player.x + dx * 13.0 * reach, self.player.y + dy * 13.0 * reach);
            if reach > 1.0 && !matches!(w.grid.at((fx / 16.0).floor() as i32, (fy / 16.0).floor() as i32), 'M' | 'x' | 'X') {
                break;
            }
            if w.npcs.iter().any(|n| n.visible && (n.x - px).abs() < 10.0 && (n.y - py).abs() < 10.0 && !n.script.is_empty()) {
                return Some("Talk");
            }
        }
        let (ptx, pty) = self.player.tile();
        let front = (ptx + dx as i32, pty + dy as i32);
        let probe = ((fx / 16.0).floor() as i32, (fy / 16.0).floor() as i32);
        let has_thing = |(x, y): (i32, i32)| w.def.chests.iter().any(|c| c.x == x && c.y == y) || w.def.saves.iter().any(|s| s.0 == x && s.1 == y) || w.def.inspects.iter().any(|i| i.0 == x && i.1 == y);
        let (tx, ty) = if has_thing(front) || !has_thing(probe) { front } else { probe };
        if let Some(c) = w.def.chests.iter().find(|c| c.x == tx && c.y == ty) {
            return (!self.party.flag(&format!("chest_{}", c.id))).then_some("Open");
        }
        if w.def.saves.iter().any(|s| s.0 == tx && s.1 == ty) {
            return Some("Rest");
        }
        if w.def.inspects.iter().any(|i| i.0 == tx && i.1 == ty) {
            return Some("Examine");
        }
        None
    }

    /// Called every field frame. `control` = the player can move right now.
    pub(crate) fn update_hints(&mut self, dt: f32, control: bool) {
        let mut want = None;
        if control && self.party.flag("intro_done") && self.bot.is_none() && !self.auto {
            let h = &mut self.hints;
            h.control_t += dt;
            if self.player.moving {
                if self.inp.run {
                    h.run_t += dt;
                } else {
                    h.walk_t += dt;
                }
            }
            if h.run_t > 1.2 {
                self.party.flags.insert("hint_run".into());
            }
            let act = self.facing();
            if act.is_some() {
                if self.inp.confirm {
                    self.hints.uses += 1;
                    if self.hints.uses >= 6 {
                        self.party.flags.insert("hint_talk".into());
                    }
                }
            }
            let h = &self.hints;
            if let (Some(a), false) = (act, self.party.flag("hint_talk")) {
                want = Some(Prompt::Act(a));
            } else if !self.party.flag("hint_run") && (h.walk_t % 40.0) > 5.0 && (h.walk_t % 40.0) < 12.0 {
                want = Some(Prompt::Run);
            } else if !self.party.flag("hint_menu") && h.control_t > 25.0 && (h.control_t % 60.0) > 25.0 && (h.control_t % 60.0) < 35.0 {
                want = Some(Prompt::Menu);
            }
        }
        let h = &mut self.hints;
        match (&mut h.shown, want) {
            (Some((p, a)), Some(w)) if *p == w => *a = (*a + dt * 6.0).min(1.0),
            (Some((_, a)), _) => {
                *a -= dt * 6.0;
                if *a <= 0.0 {
                    h.shown = want.map(|w| (w, 0.0));
                }
            }
            (None, w) => h.shown = w.map(|w| (w, 0.0)),
        }
    }

    pub(crate) fn draw_hints(&self) {
        let Some((p, a)) = self.hints.shown else { return };
        if !matches!(self.mode, Mode::Field) || self.battle.is_some() || self.dialog.is_some() || self.fade > 0.0 {
            return;
        }
        let f = &self.assets.font;
        let i = &self.inp;
        let parts: Vec<(&str, &str)> = match p {
            Prompt::Act(what) => vec![(i.button("A"), what)],
            Prompt::Run => match i.device {
                Device::Keyboard => vec![("Shift", "Hold while walking to run")],
                // touch: holding B while moving runs too (as on a gamepad); pushing the pad far also works
                Device::Touch | Device::Pad(_) => vec![(i.button("B"), "Hold while walking to run")],
            },
            Prompt::Menu => vec![(i.button("M"), "Menu - Journal: your next goal")],
        };
        // keep clear of the player: sit at the bottom unless the player is down there
        let y = if self.player.y - self.cam.y > vh() - 44.0 { 6.0 } else { vh() - 21.0 };
        ui::prompt(f, &parts, vw() / 2.0, y, a);
    }
}
