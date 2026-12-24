//! The command menu: Attack / Tech / Item / Wait / Flee, targets, and which combo techs are available.
use super::*;

impl Battle {
    /// The command list: there is no running from a boss.
    pub(super) fn commands(&self) -> &'static [&'static str] {
        if self.boss { &COMMANDS[..4] } else { &COMMANDS }
    }

    pub(super) fn usable_items(party: &Party) -> Vec<String> {
        party.inv.keys().filter(|k| item(k).slot == Slot::Consumable).cloned().collect()
    }

    fn hero_index(&self, id: &str) -> Option<usize> {
        (0..self.units.len()).find(|&k| !self.units[k].enemy && self.units[k].id == id)
    }

    /// Dual (and triple) techs hero `h` can take part in: (tech, other participant, third participant).
    pub(super) fn dual_techs(&self, h: usize, party: &Party) -> Vec<(Tech, usize, Option<usize>)> {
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

    pub(super) fn tech_usable(&self, h: usize, t: &Tech, party: &Party) -> bool {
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
    pub(super) fn combo_roles(&self, h: usize, t: &Tech, party: &Party) -> (usize, Option<usize>, Option<usize>) {
        if t.partner.is_none() {
            return (h, None, None);
        }
        let Some((_, p1, p2)) = self.dual_techs(h, party).into_iter().find(|(d, _, _)| d.id == t.id) else { return (h, None, None) };
        let all: Vec<usize> = [Some(h), Some(p1), p2].into_iter().flatten().collect();
        let find = |id: Option<&str>| id.and_then(|id| all.iter().copied().find(|&k| self.units[k].id == id));
        (find(Some(t.user)).unwrap_or(h), find(t.partner), find(t.partner2))
    }

    /// The button help shown during the first battles, for the current menu.
    pub(super) fn help_for(&self, inp: &Input) -> Vec<(&'static str, String)> {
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
                    3 => "Wait for another hero",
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
    pub(super) fn update_menu(&mut self, inp: &Input, party: &mut Party, audio: &Audio) {
        let Some((h, menu)) = self.menu.take() else { return };
        let mut next: Option<Menu> = Some(menu.clone());
        match menu {
            Menu::Root(c) => {
                let n = self.commands().len();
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
                        CMD_TECH => {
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
                        CMD_ITEM => {
                            let list = Self::usable_items(party);
                            if list.is_empty() {
                                audio.sfx("buzz");
                                self.say("No items.", 1.0);
                            } else {
                                next = Some(Menu::Items(0, list));
                            }
                        }
                        CMD_WAIT => {
                            if self.can_wait(h) {
                                self.ready.retain(|&x| x != h);
                                self.waiting.push(h);
                                self.menu = None;
                                return;
                            }
                            audio.sfx("buzz");
                            self.say("There's no one to wait for.", 1.2);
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
                    next = Some(Menu::Root(CMD_TECH));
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
                    next = Some(Menu::Root(CMD_ITEM));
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
}
