//! The "full game" screen: shown when Chapter 1 ends (or a later save is loaded) on a build that
//! sells Chapters 2-4 and the player hasn't bought them yet.
use super::*;
use crate::engine::script::Block;
use crate::store;

pub struct UnlockState {
    /// script to run once unlocked / when the player declines
    yes: Block,
    no: Block,
    cur: usize,
    t: f32,
    msg: String,
    msg_t: f32,
    /// time since the unlock arrived (thank-you screen)
    thanks: Option<f32>,
    st: store::Status,
}

impl UnlockState {
    pub fn new(yes: Block, no: Block) -> Self {
        UnlockState { yes, no, cur: 0, t: 0.0, msg: String::new(), msg_t: 0.0, thanks: None, st: store::poll() }
    }
}

fn rows(st: &store::Status) -> Vec<&'static str> {
    if st.unavailable { vec!["Try again", "Not now"] } else { vec!["Unlock", "Restore purchase", "Not now"] }
}

pub fn unlock_update(g: &mut Game, mut s: UnlockState, dt: f32) -> Mode {
    s.t += dt;
    s.msg_t = (s.msg_t - dt).max(0.0);
    s.st = store::poll();
    if !s.st.message.is_empty() {
        s.msg = s.st.message.clone();
        s.msg_t = 4.0;
    }
    if let Some(t) = &mut s.thanks {
        *t += dt;
        if *t > 2.5 || (*t > 0.8 && g.inp.confirm) {
            g.audio.sfx("confirm");
            g.stack.push((s.yes.clone(), 0));
            return Mode::Field;
        }
        return Mode::Unlock(s);
    }
    if s.st.owned {
        g.audio.sfx("item");
        s.thanks = Some(0.0);
        return Mode::Unlock(s);
    }
    let r = rows(&s.st);
    s.cur = s.cur.min(r.len() - 1);
    if s.t < 0.6 {
        return Mode::Unlock(s);
    }
    if g.inp.up_p {
        s.cur = (s.cur + r.len() - 1) % r.len();
        g.audio.sfx("cursor");
    }
    if g.inp.down_p {
        s.cur = (s.cur + 1) % r.len();
        g.audio.sfx("cursor");
    }
    let decline = g.inp.cancel || (g.inp.confirm && r[s.cur] == "Not now");
    if decline {
        g.audio.sfx("cancel");
        g.stack.push((s.no.clone(), 0));
        return Mode::Field;
    }
    if g.inp.confirm {
        match r[s.cur] {
            "Unlock" => {
                if s.st.pending {
                    g.audio.sfx("buzz");
                    s.msg = "Your purchase is still waiting for payment.".into();
                    s.msg_t = 4.0;
                } else {
                    g.audio.sfx("confirm");
                    store::buy();
                }
            }
            _ => {
                g.audio.sfx("confirm");
                store::restore();
                s.msg = "Checking your purchases...".into();
                s.msg_t = 2.0;
            }
        }
    }
    Mode::Unlock(s)
}

pub fn unlock_draw(g: &Game, s: &UnlockState) {
    let f = &g.assets.font;
    let (w, h) = (vw(), vh());
    // deep sea backdrop with slow light bands
    for i in 0..(h as i32) {
        let k = i as f32 / h;
        fill(0.0, i as f32, w, 1.0, mix(hex("#0c1640"), hex("#03050f"), k));
    }
    for b in 0..5 {
        let x = ((b as f32 * 71.0 + s.t * 6.0) % (w + 60.0)) - 30.0;
        fill(x, 0.0, 10.0 + b as f32 * 3.0, h, Color::new(0.5, 0.7, 1.0, 0.035));
    }
    let a = (s.t * 2.0).min(1.0);
    let cx = w / 2.0;
    if let Some(t) = s.thanks {
        let k = (t * 2.0).min(1.0);
        f.draw_center("Thank you!", cx, h * 0.36, with_alpha(ui::gold(), k));
        f.draw_center("Chapters 2, 3 and 4 are unlocked.", cx, h * 0.36 + 16.0, with_alpha(WHITE, k));
        f.draw_center("The tide carries you on...", cx, h * 0.36 + 30.0, with_alpha(ui::cyan(), k * 0.8));
        return;
    }
    let mut y = if is_wide() { 10.0 } else { 16.0 };
    f.draw_center("THE ADVENTURE CONTINUES", cx, y, with_alpha(ui::gold(), a));
    y += 16.0;
    for line in f.wrap("Chapter 1 was free. One purchase unlocks the rest of the story:", w - 40.0) {
        f.draw_center(&line, cx, y, with_alpha(WHITE, a));
        y += 10.0;
    }
    y += 4.0;
    let chapters = [("Chapter 2", "The Ember Bell", "#ff9a50"), ("Chapter 3", "The Frost Bell", "#90e0ff"), ("Chapter 4", "The Hollow Tide", "#c8a0ff")];
    for (c, name, col) in chapters {
        let tw = f.width(c) + 8.0 + f.width(name);
        let x0 = (cx - tw / 2.0).round();
        f.draw_sh(c, x0, y, with_alpha(ui::grey(), a));
        f.draw_sh(name, x0 + f.width(c) + 8.0, y, with_alpha(hex(col), a));
        y += 10.0;
    }
    y += 3.0;
    f.draw_center("One-time purchase. No ads, no subscriptions.", cx, y, with_alpha(ui::grey(), a));
    y += 9.0;
    f.draw_center("Your saves carry over.", cx, y, with_alpha(ui::grey(), a));
    y += 13.0;

    // choices
    let r = rows(&s.st);
    let label = |row: &str| -> String {
        match row {
            "Unlock" if !s.st.price.is_empty() => crate::i18n::trf("Unlock the full game  {}", &[&(store::display_price(&s.st.price, |c| f.has_glyph(c))).to_string()]),
            "Unlock" => "Unlock the full game".to_string(),
            other => other.to_string(),
        }
    };
    let bw = r.iter().map(|x| f.width(&label(x))).fold(0.0, f32::max) + 34.0;
    let bh = 8.0 + r.len() as f32 * 11.0;
    let bx = (cx - bw / 2.0).round();
    let by = y.min(h - bh - 18.0).round();
    ui::window(bx, by, bw, bh);
    for (i, row) in r.iter().enumerate() {
        let yy = by + 5.0 + i as f32 * 11.0;
        let col = if *row == "Unlock" && s.st.price.is_empty() && !s.st.ready { ui::grey() } else { WHITE };
        f.draw_sh(&label(row), bx + 18.0, yy, col);
        if i == s.cur {
            ui::cursor(f, bx + 7.0, yy, s.t);
        }
    }
    // status line
    let status = if s.msg_t > 0.0 && !s.msg.is_empty() {
        s.msg.clone()
    } else if s.st.unavailable {
        "Google Play isn't available. Install the game from Google Play to unlock.".into()
    } else if s.st.pending {
        "Purchase pending: the chapters unlock as soon as payment completes.".into()
    } else if !s.st.ready {
        "Connecting to Google Play...".into()
    } else {
        String::new()
    };
    if !status.is_empty() {
        let lines = f.wrap(&status, w - 24.0);
        let mut yy = h - 4.0 - lines.len() as f32 * 9.0;
        for l in lines {
            f.draw_center(&l, cx, yy, Color::new(1.0, 1.0, 1.0, 0.75));
            yy += 9.0;
        }
    }
}
