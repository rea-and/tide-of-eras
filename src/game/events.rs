//! Dialogue boxes and the event-script interpreter.
use super::*;

impl Game {
    pub(super) fn queue_dialog_wait(&mut self) {
        // a dialog opened outside scripts: run a no-op script so the field waits for it
        self.stack.push((Rc::new(vec![]), 0));
        self.wait = WaitOn::Dialog;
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

    pub fn open_dialog(&mut self, speaker: &str, text: &str, ask: Option<(Block, Block)>) {
        // control placeholders ({A}, {MOVE}...) name the buttons of the device in use
        let text = &self.inp.sub(crate::i18n::tr(text));
        let box_w = vw() - 28.0 - if self.assets.portrait(speaker).is_some() { 44.0 } else { 0.0 };
        let lines = self.assets.font.wrap(text, box_w);
        let per = if is_wide() { 3 } else { 4 };
        let pages: Vec<Vec<String>> = lines.chunks(per).map(|c| c.to_vec()).collect();
        self.dialog = Some(Dialog { speaker: speaker.to_string(), pages, page: 0, chars: 0.0, ask: ask.map(|(y, n)| (0, y, n)) });
    }

    pub(super) fn update_dialog(&mut self, dt: f32) {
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

    pub(super) fn run_scripts(&mut self, dt: f32) {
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
                let msg = if n > 1 { crate::i18n::trf("Received {} x{}.", &[item(id).name, &(n).to_string()]) } else { crate::i18n::trf("Received {}.", &[item(id).name]) };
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
                let msg: &'static str = Box::leak(crate::i18n::trf("{} joined the party!", &[name]).into_boxed_str());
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
                    self.party.cleared.clear();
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
}
