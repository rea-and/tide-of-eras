//! From the field into a battle: starting the fight and placing everyone on open ground.
use super::*;

impl Game {
    pub(super) fn start_encounter(&mut self, i: usize) {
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
}
