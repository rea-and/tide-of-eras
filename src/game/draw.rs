//! Drawing the field: map, actors, props, dialogue and full-screen overlays.
use super::*;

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

impl Game {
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
            // already translated; a half-typed line must not be looked up again
            f.draw_sh_untranslated(&shown, tx, y + 6.0 + i as f32 * lh, WHITE);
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
