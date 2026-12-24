//! Drawing a battle: fighters and effects in the world, the HUD on screen.
use super::*;

/// Text with a 1px dark outline (damage numbers).
fn outlined(f: &crate::engine::font::Font, text: &str, x: f32, y: f32, col: Color) {
    let k = Color::new(0.04, 0.04, 0.1, col.a);
    let (x, y) = (x.round(), y.round());
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0)] {
        f.draw_center(text, x + dx, y + dy, k);
    }
    f.draw_center(text, x, y, col);
}

impl Battle {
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
                let bounce = if k < 0.2 { -(k / 0.2) * 12.0 } else if k < 0.35 { -12.0 + (k - 0.2) / 0.15 * 8.0 } else if k < 0.45 { -4.0 - ((k - 0.35) / 0.1 * std::f32::consts::PI).sin() * 2.0 } else { -4.0 };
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
                // the 16:9 HUD is too short for a heading above five commands: the name goes to the right
                let wide = is_wide();
                let first = if wide {
                    f.draw_right(&self.units[*h].name, lw - 6.0, lines_y, ui::gold());
                    // CJK glyphs fill the whole 10 px row, so five rows need every pixel inside the frame
                    if crate::i18n::is_cjk() { y0 + 2.0 } else { y0 + 4.0 }
                } else {
                    f.draw_sh(&self.units[*h].name, 8.0, lines_y, ui::gold());
                    lines_y + 10.0
                };
                let can_wait = self.can_wait(*h);
                // combo hint: a sparkle next to Tech when a dual/triple tech can be used right now
                let combo_ready = self.dual_techs(*h, party).iter().any(|(d, _, _)| self.tech_usable(*h, d, party));
                let no_items = Self::usable_items(party).is_empty();
                for (k, o) in self.commands().iter().enumerate() {
                    let yy = first + k as f32 * 10.0;
                    let off = (k == CMD_ITEM && no_items) || (k == CMD_WAIT && !can_wait);
                    f.draw_sh(o, 18.0, yy, if off { ui::grey() } else { WHITE });
                    if k == CMD_TECH && combo_ready {
                        let tw = f.width(o);
                        f.draw_sh("\u{2726}", 21.0 + tw, yy, mix(ui::gold(), WHITE, 0.5 + 0.5 * (self.t * 7.0).sin()));
                    }
                    if k == *c {
                        ui::cursor(f, 8.0, yy, self.t);
                    }
                }
                if self.ready.len() > 1 {
                    f.draw_right(if crate::platform::MOBILE { "B:next" } else { "X:next" }, lw - 6.0, if wide { lines_y + 10.0 } else { lines_y }, ui::grey());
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
                    let tr = crate::i18n::tr;
                    let name = |id: &str| tr(hero(id).name);
                    let who = match (t.partner, t.partner2) {
                        (Some(p), Some(p2)) => format!("{} + {} + {}: ", name(t.user), name(p), name(p2)),
                        (Some(p), None) => format!("{} + {}: ", name(t.user), name(p)),
                        _ => String::new(),
                    };
                    self.draw_help(assets, &format!("{}{}", who, tr(t.desc)));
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
                        f.draw_sh(&crate::i18n::trf("{} of {}", &[&(cur + 1).to_string(), &cands.len().to_string()]), 10.0, lines_y + 29.0, ui::grey());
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
}
