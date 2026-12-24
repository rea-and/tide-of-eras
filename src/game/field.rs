//! Walking around a map: camera, collision, followers, wandering NPCs and roaming monsters.
use super::*;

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

impl Game {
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

    pub(super) fn blocked(&self, x: f32, y: f32, ignore: &str) -> bool {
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

    pub(super) fn triggers_at(&self, t: (i32, i32)) -> Vec<usize> {
        let Some(w) = &self.world else { return vec![] };
        w.def.triggers.iter().enumerate().filter(|(_, tr)| t.0 >= tr.x && t.0 < tr.x + tr.w && t.1 >= tr.y && t.1 < tr.y + tr.h).map(|(i, _)| i).collect()
    }

    pub(super) fn update_camera(&mut self, dt: f32) {
        let goal = self.cam_goal();
        let k = if self.cam_target.is_some() { 1.0 - (-dt * 3.0).exp() } else { 1.0 };
        self.cam += (goal - self.cam) * k;
        if self.cam_target.is_none() {
            self.cam = goal;
        }
    }

    pub(super) fn player_control(&mut self, dt: f32) {
        self.invuln = (self.invuln - dt).max(0.0);
        if self.inp.menu {
            self.party.flags.insert("hint_menu".into());
            self.audio.sfx("confirm");
            self.can_save_here = self.near_save().is_some() || self.world.as_ref().is_some_and(|w| w.def.theme.is_world_map());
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
                    let msg = if c.n > 1 { crate::i18n::trf("Found {} x{}!", &[item(c.item).name, &(c.n).to_string()]) } else { crate::i18n::trf("Found {}!", &[item(c.item).name]) };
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

    pub(super) fn update_actors(&mut self, dt: f32) {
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
}
