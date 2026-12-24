//! Carrying out an action: costs, animation, hits, healing and special effects.
use super::*;

impl Battle {
    pub(super) fn start(&mut self, act: Action, audio: &Audio) {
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
            self.waiting.retain(|&x| x != p);
        }
        self.ready.retain(|&x| x != a);
        self.waiting.retain(|&x| x != a);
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
            let tr = crate::i18n::tr;
            let who = match (act.partner, act.partner2) {
                (Some(p), Some(p2)) => format!("{}, {} & {}: {}", tr(&self.units[a].name), tr(&self.units[p].name), tr(&self.units[p2].name), tr(&name)),
                (Some(p), None) => format!("{} & {}: {}", tr(&self.units[a].name), tr(&self.units[p].name), tr(&name)),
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

    pub(super) fn animate(&mut self, r: &Running) {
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

    pub(super) fn damage(&mut self, i: usize, d: i32, audio: &Audio) {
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

    pub(super) fn expand_targets(&self, act: &Action) -> Vec<usize> {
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

    pub(super) fn apply(&mut self, act: &Action, party: &mut Party, audio: &Audio) {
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

    pub(super) fn heal(&mut self, t: usize, amt: i32) {
        if !self.units[t].alive {
            return;
        }
        let u = &mut self.units[t];
        u.hp = (u.hp + amt).min(u.max_hp);
        self.popup(t, amt.to_string(), ui::green());
    }
}
