//! Who does what: enemy move selection, and the simple hero AI used by the test bots.
use super::*;

impl Battle {
    pub(super) fn enemy_ai(&mut self, i: usize) -> Option<Action> {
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

    /// Simple competent AI used by the autoplay test harness.
    pub(super) fn auto_decide(&mut self, party: &Party) {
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
        if let Some(t) = known.iter().rfind(|t| matches!(t.effect, Effect::Phys(_) | Effect::Magic(_)) && self.units[h].mp >= t.mp + 3) {
            let targets = if t.target == Target::AllEnemies { enemies.clone() } else { vec![target] };
            return push(self, Kind::Tech(t.clone()), None, targets);
        }
        push(self, Kind::Attack, None, vec![target]);
    }
}
