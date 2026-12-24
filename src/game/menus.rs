//! Title, pause menu, shops, save/load, options, game over, credits.
use crate::content::data::*;
use crate::game::*;
use crate::engine::gfx::*;
use crate::game::party::*;
use crate::game::save::*;
use crate::engine::ui;
use macroquad::prelude::*;

// ======================================================================= title

pub struct TitleState {
    pub cur: usize,
    pub t: f32,
    pub opts: bool,
    pub ocur: usize,
}

impl TitleState {
    pub fn new() -> Self {
        TitleState { cur: 0, t: 0.0, opts: false, ocur: 0 }
    }
}

pub fn title_update(g: &mut Game, mut s: TitleState, dt: f32) -> Mode {
    s.t += dt;
    if g.audio.current.as_deref() != Some("title") {
        g.audio.play_music("title");
    }
    if s.t < 0.5 {
        return Mode::Title(s);
    }
    if s.opts {
        if let Some(m) = options_input(g, &mut s.ocur) {
            if m {
                s.opts = false;
            }
        }
        return Mode::Title(s);
    }
    let n = 4;
    if g.inp.up_p {
        s.cur = (s.cur + n - 1) % n;
        g.audio.sfx("cursor");
    }
    if g.inp.down_p {
        s.cur = (s.cur + 1) % n;
        g.audio.sfx("cursor");
    }
    if g.inp.confirm {
        match s.cur {
            0 => {
                g.audio.sfx("confirm");
                g.start_new_game();
                return Mode::Field;
            }
            1 => {
                if any_save() {
                    g.audio.sfx("confirm");
                    return Mode::SaveLoad(SaveState::new(false));
                }
                g.audio.sfx("buzz");
            }
            2 => {
                g.audio.sfx("confirm");
                s.opts = true;
                s.ocur = 0;
            }
            _ => g.quit = true,
        }
    }
    Mode::Title(s)
}

pub fn title_draw(g: &Game, s: &TitleState) {
    title_scene(g, s.t);
    title_menu(g, s);
}

/// Title backdrop + logo (also used for store art).
pub fn title_scene(g: &Game, t: f32) {
    let (w, h) = (vw(), vh());
    // dusk sky gradient
    for y in 0..(h as i32) {
        let k = y as f32 / h;
        let c = if k < 0.55 { mix(hex("#1a1442"), hex("#d0607a"), (k / 0.55).powf(1.6)) } else { mix(hex("#1f3a78"), hex("#0a1430"), (k - 0.55) / 0.45) };
        fill(0.0, y as f32, w, 1.0, c);
    }
    // stars
    for i in 0..40 {
        let x = hash2(i, 1, 900) * w;
        let y = hash2(i, 2, 900) * h * 0.4;
        let tw = ((t * 2.0 + i as f32).sin() * 0.5 + 0.5) * 0.8;
        fill(x, y, 1.0, 1.0, Color::new(1.0, 1.0, 0.9, tw));
    }
    // sun on horizon
    let hor = (h * 0.55).round();
    draw_circle(w * 0.68, hor, 22.0, hex("#f8b070"));
    draw_circle(w * 0.68, hor, 17.0, hex("#ffd890"));
    // sea with shimmering lines
    for i in 0..24 {
        let y = hor + 3.0 + i as f32 * (h - hor) / 24.0;
        let off = ((t * 0.8 + i as f32 * 0.7).sin() * 6.0).round();
        let len = 10.0 + hash2(i, 3, 901) * 30.0;
        let x = (hash2(i, 4, 901) * w + off) % w;
        fill(x, y, len, 1.0, Color::new(0.9, 0.7, 0.7, 0.25));
        if y < hor + 30.0 {
            fill(w * 0.68 - 12.0 + off, y, 24.0 - i as f32, 1.0, Color::new(1.0, 0.85, 0.6, 0.45));
        }
    }
    // headland + lighthouse silhouette
    let lx = w * 0.18;
    for x in 0..(w * 0.42) as i32 {
        let hh = 30.0 - (x as f32 - w * 0.12).abs() * 0.18 + (hash2(x / 4, 0, 902) * 3.0);
        fill(x as f32, hor - hh.max(0.0) + 6.0, 1.0, hh.max(0.0) + h, hex("#120c24"));
    }
    fill(lx - 6.0, hor - 70.0, 12.0, 50.0, hex("#120c24"));
    fill(lx - 8.0, hor - 76.0, 16.0, 7.0, hex("#120c24"));
    fill(lx - 4.0, hor - 84.0, 8.0, 8.0, hex("#120c24"));
    let beam = (t * 0.9).sin();
    let lamp = vec2(lx, hor - 80.0);
    draw_triangle(lamp, vec2(lamp.x + 160.0 * beam.signum(), lamp.y - 20.0 + beam.abs() * 10.0), vec2(lamp.x + 160.0 * beam.signum(), lamp.y + 18.0), Color::new(1.0, 0.95, 0.6, 0.12 * beam.abs()));
    draw_circle(lamp.x, lamp.y, 3.0, hex("#fff0a0"));
    // bell silhouette under the sea
    let bell = g.assets.props.get("bell").unwrap();
    draw_texture_ex(bell, (w * 0.72).round(), (h * 0.74).round(), Color::new(0.2, 0.5, 0.6, 0.35 + (t * 1.3).sin() * 0.08), DrawTextureParams::default());
    // logo
    let f = &g.assets.font;
    // the logo is the brand name in every language; the tagline below is translated
    let title = "TIDE OF ERAS";
    let scale = 3.0;
    let tw = f.width_untranslated(title) * scale;
    let tx = ((w - tw) / 2.0).round();
    let ty = (h * 0.16).round();
    f.draw_scaled_untranslated(title, tx + 2.0, ty + 2.0, scale, hex("#0a0820"));
    f.draw_scaled_untranslated(title, tx, ty, scale, hex("#ffe8a0"));
    f.draw_center("Five Bells. Five Ages. One Tide.", w / 2.0, ty + 26.0, hex("#a8e0ff"));
}

fn title_menu(g: &Game, s: &TitleState) {
    let (w, h) = (vw(), vh());
    let t = s.t;
    let f = &g.assets.font;
    if s.opts {
        options_draw(g, s.ocur, s.t);
        return;
    }
    let items = ["New Game", "Continue", "Options", "Quit"];
    // sized to the (translated) labels; CJK rows get a little more height
    let row = if crate::i18n::is_cjk() { 10.5 } else { 9.0 };
    let bw = items.iter().map(|it| f.width(it)).fold(0.0, f32::max).max(56.0) + 28.0;
    let mx = (w / 2.0 - bw / 2.0 + 8.0).round();
    let my = h * 0.62;
    ui::window(mx - 8.0, my - 6.0, bw, 10.0 + row * 4.0);
    for (i, it) in items.iter().enumerate() {
        let col = if i == 1 && !any_save() { ui::grey() } else { WHITE };
        f.draw_sh(it, mx + 10.0, my + i as f32 * row, col);
        if i == s.cur {
            ui::cursor(f, mx, my + i as f32 * row, t);
        }
    }
    let hint = match g.inp.device {
        crate::engine::input::Device::Keyboard => "Z/Enter: select   F2: 4:3 / 16:9   F11: fullscreen".to_string(),
        _ => g.inp.sub(crate::i18n::tr("{A}: select   {B}: back   Controls in Options")),
    };
    let hint = hint.as_str();
    f.draw_center(hint, w / 2.0, h - 12.0, Color::new(1.0, 1.0, 1.0, 0.55));
}

// ======================================================================= options

#[derive(Clone, Copy, PartialEq)]
enum Opt {
    Screen,
    Language,
    Music,
    Sfx,
    Fullscreen,
    Buttons,
    Controls,
    Back,
}

/// The Options rows on this platform (phones have no Fullscreen or gamepad rows).
fn option_rows() -> Vec<Opt> {
    if crate::platform::MOBILE {
        vec![Opt::Screen, Opt::Language, Opt::Music, Opt::Sfx, Opt::Controls, Opt::Back]
    } else {
        vec![Opt::Screen, Opt::Language, Opt::Music, Opt::Sfx, Opt::Fullscreen, Opt::Buttons, Opt::Controls, Opt::Back]
    }
}

const PAD_LABELS: [&str; 4] = ["Auto", "A B X Y", "PlayStation", "Nintendo"];

/// returns Some(true) when closed
pub fn options_input(g: &mut Game, cur: &mut usize) -> Option<bool> {
    // the Controls card is open (cursor + 100)
    if *cur >= 100 {
        if g.inp.confirm || g.inp.cancel || g.inp.menu {
            g.audio.sfx("cancel");
            *cur -= 100;
        }
        return Some(false);
    }
    let rows = option_rows();
    let n = rows.len();
    *cur = (*cur).min(n - 1);
    if g.inp.up_p {
        *cur = (*cur + n - 1) % n;
        g.audio.sfx("cursor");
    }
    if g.inp.down_p {
        *cur = (*cur + 1) % n;
        g.audio.sfx("cursor");
    }
    let lr = if g.inp.left_p { -1.0 } else if g.inp.right_p { 1.0 } else { 0.0 };
    let row = rows[*cur];
    if g.inp.cancel || (g.inp.confirm && row == Opt::Back) {
        g.audio.sfx("cancel");
        save_settings(&g.settings);
        return Some(true);
    }
    match row {
        Opt::Screen if g.inp.confirm || lr != 0.0 => {
            g.toggle_wide();
            g.audio.sfx("confirm");
        }
        Opt::Language if g.inp.confirm || lr != 0.0 => {
            // cycle Auto -> each language -> Auto
            let mut codes: Vec<&str> = vec![""];
            codes.extend(crate::i18n::available().iter().map(|l| l.0));
            let i = codes.iter().position(|c| *c == g.settings.lang).unwrap_or(0);
            let n = codes.len();
            let j = if lr < 0.0 { (i + n - 1) % n } else { (i + 1) % n };
            g.settings.lang = codes[j].to_string();
            g.settings.apply_language();
            g.audio.sfx("cursor");
        }
        Opt::Music if lr != 0.0 => {
            let v = (g.settings.music + lr * 0.1).clamp(0.0, 1.0);
            g.settings.music = v;
            g.audio.set_music_volume(v);
            g.audio.sfx("cursor");
        }
        Opt::Sfx if lr != 0.0 => {
            g.settings.sfx = (g.settings.sfx + lr * 0.1).clamp(0.0, 1.0);
            g.audio.sfx_vol = g.settings.sfx;
            g.audio.sfx("cursor");
        }
        Opt::Fullscreen if g.inp.confirm || lr != 0.0 => {
            g.settings.fullscreen = !g.settings.fullscreen;
            set_fullscreen(g.settings.fullscreen);
            g.audio.sfx("confirm");
        }
        Opt::Buttons if g.inp.confirm || lr != 0.0 => {
            let step = if lr < 0.0 { 3 } else { 1 };
            g.settings.pad_labels = (g.settings.pad_labels + step) % 4;
            // relabel right away if a pad is in use (Nintendo also swaps confirm / cancel)
            if let crate::engine::input::Device::Pad(_) = g.inp.device {
                let detected = g.pads.state.kind;
                g.inp.device = crate::engine::input::Device::Pad(crate::engine::pad::PadKind::from_setting(g.settings.pad_labels).unwrap_or(detected));
            }
            g.audio.sfx("cursor");
        }
        Opt::Controls if g.inp.confirm => {
            g.audio.sfx("confirm");
            *cur += 100;
        }
        _ => {}
    }
    Some(false)
}

pub fn options_draw(g: &Game, cur: usize, t: f32) {
    if cur >= 100 {
        controls_draw(g, t);
        return;
    }
    let f = &g.assets.font;
    let w = 200.0;
    let x = ((vw() - w) / 2.0).round();
    let opts = option_rows();
    let h = 12.0 + opts.len() as f32 * 10.0;
    let y = ((vh() * 0.42).min(vh() - h - 4.0)).round();
    ui::window(x, y, w, h);
    let vol = |v: f32| format!("{}%", (v * 100.0).round() as i32);
    for (i, o) in opts.iter().enumerate() {
        let (k, v) = match o {
            Opt::Screen => ("Screen", if g.settings.wide { "16:9  320x180".to_string() } else { "4:3  256x224".to_string() }),
            Opt::Language => {
                let name = |code: &str| crate::i18n::available().iter().find(|l| l.0 == code).map(|l| l.1).unwrap_or("English");
                let v = if g.settings.lang.is_empty() {
                    format!("{} ({})", crate::i18n::tr("Auto"), name(crate::i18n::current()))
                } else {
                    name(&g.settings.lang).to_string()
                };
                ("Language", v)
            }
            Opt::Music => ("Music", vol(g.settings.music)),
            Opt::Sfx => ("Sound FX", vol(g.settings.sfx)),
            Opt::Fullscreen => ("Fullscreen", if g.settings.fullscreen { "On".into() } else { "Off".into() }),
            Opt::Buttons => ("Pad buttons", PAD_LABELS[g.settings.pad_labels as usize % 4].to_string()),
            Opt::Controls => ("Controls", String::new()),
            Opt::Back => ("Back", String::new()),
        };
        let yy = y + 6.0 + i as f32 * 10.0;
        f.draw_sh(k, x + 18.0, yy, WHITE);
        f.draw_right(&v, x + w - 10.0, yy, ui::cyan());
        if i == cur {
            ui::cursor(f, x + 8.0, yy, t);
        }
    }
}

/// The Controls card: every action and its button(s) for the device in use.
fn controls_draw(g: &Game, t: f32) {
    use crate::engine::input::Device;
    use crate::engine::pad::PadKind;
    let f = &g.assets.font;
    let i = &g.inp;
    let (title, rows): (&str, Vec<(&str, String)>) = match i.device {
        Device::Keyboard => (
            "Keyboard",
            vec![
                ("Move", "Arrow keys / WASD".into()),
                ("Run", "Hold Shift".into()),
                ("Talk / OK", "Z, Enter or Space".into()),
                ("Back / Skip", "X, Esc or Backspace".into()),
                ("Menu", "C or Tab".into()),
                ("4:3 / 16:9", "F2".into()),
                ("Fullscreen", "F11".into()),
            ],
        ),
        Device::Touch => (
            "Touch",
            vec![
                ("Move", "Slide on the pad".into()),
                ("Run", "Push the pad to its edge".into()),
                ("Talk / OK", "A".into()),
                ("Back / Skip", "B or the Back gesture".into()),
                ("Menu", "Top-right button".into()),
            ],
        ),
        Device::Pad(k) => {
            let other = match k {
                PadKind::Xbox => "X",
                PadKind::PlayStation => "Square",
                PadKind::Nintendo => "Y",
            };
            (
                "Gamepad",
                vec![
                    ("Move", "D-pad or left stick".into()),
                    ("Run", crate::i18n::trf("Hold {}, {} or a shoulder", &[i.button("B"), other])),
                    ("Talk / OK", i.button("A").into()),
                    ("Back / Skip", i.button("B").into()),
                    ("Menu", crate::i18n::trf("{} or Start", &[i.button("M")])),
                ],
            )
        }
    };
    let w = 216.0f32.min(vw() - 8.0);
    let h = 30.0 + rows.len() as f32 * 10.0;
    let x = ((vw() - w) / 2.0).round();
    let y = ((vh() - h) / 2.0).round();
    ui::window(x, y, w, h);
    f.draw_center(&crate::i18n::tr("Controls - {title}").replace("{title}", crate::i18n::tr(title)), vw() / 2.0, y + 6.0, ui::gold());
    for (k, (a, b)) in rows.iter().enumerate() {
        let yy = y + 19.0 + k as f32 * 10.0;
        f.draw_sh(a, x + 10.0, yy, WHITE);
        f.draw_right(b, x + w - 10.0, yy, ui::cyan());
    }
    let note = if crate::platform::MOBILE {
        ""
    } else if matches!(i.device, Device::Pad(_)) {
        "Wrong button names? Options > Pad buttons"
    } else {
        "Keyboard and gamepad both work."
    };
    if !note.is_empty() && h + 12.0 < vh() {
        f.draw_center(note, vw() / 2.0, y + h + 3.0, Color::new(1.0, 1.0, 1.0, 0.6 + 0.1 * (t * 3.0).sin()));
    }
}

// ======================================================================= pause menu

#[derive(Clone)]
pub enum Sub {
    Root,
    Items(usize, Option<usize>),
    Techs(usize, Option<usize>),
    EquipWho(usize),
    EquipSlot(usize, usize),
    EquipPick(usize, usize, usize),
    Options(usize),
    Journal(usize),
    QuitConfirm(usize),
}

pub struct MenuState {
    pub cur: usize,
    pub sub: Sub,
    pub t: f32,
    pub msg: Option<(String, f32)>,
}

impl MenuState {
    pub fn new() -> Self {
        MenuState { cur: 0, sub: Sub::Root, t: 0.0, msg: None }
    }
}

const ROOT: [&str; 7] = ["Items", "Techs", "Equip", "Journal", "Options", "Save", "Quit"];
const SAVE_ROW: usize = 5;

fn consumables(p: &Party) -> Vec<String> {
    p.inv.keys().filter(|k| matches!(item(k).slot, Slot::Consumable | Slot::Key)).cloned().collect()
}

fn equip_candidates(p: &Party, m: usize, slot: usize) -> Vec<String> {
    let id = &p.members[m].id;
    let mut v: Vec<String> = p
        .inv
        .keys()
        .filter(|k| {
            let it = item(k);
            match slot {
                0 => it.slot == Slot::Weapon && it.who == id,
                1 => it.slot == Slot::Armor,
                _ => it.slot == Slot::Accessory,
            }
        })
        .cloned()
        .collect();
    if slot == 2 {
        v.push(String::new());
    }
    v
}

fn nav(g: &mut Game, cur: &mut usize, n: usize) {
    if n == 0 {
        return;
    }
    if g.inp.up_p {
        *cur = (*cur + n - 1) % n;
        g.audio.sfx("cursor");
    }
    if g.inp.down_p {
        *cur = (*cur + 1) % n;
        g.audio.sfx("cursor");
    }
}

fn use_item_field(g: &mut Game, id: &str, m: usize) -> Result<String, String> {
    let s = g.party.members[m].stats();
    let mem = &mut g.party.members[m];
    let name = hero(&mem.id).name;
    match item(id).use_fx {
        Use::Heal(n) => {
            if mem.hp <= 0 {
                return Err(crate::i18n::trf("{} is down.", &[name]));
            }
            if mem.hp >= s.max_hp {
                return Err("HP is already full.".into());
            }
            mem.hp = (mem.hp + n).min(s.max_hp);
        }
        Use::Mp(n) => {
            if mem.mp >= s.max_mp {
                return Err("MP is already full.".into());
            }
            mem.mp = (mem.mp + n).min(s.max_mp);
        }
        Use::Revive(f) => {
            if mem.hp > 0 {
                return Err(crate::i18n::trf("{} doesn't need that.", &[name]));
            }
            mem.hp = ((s.max_hp as f32 * f) as i32).max(1);
        }
        Use::Full => {
            if mem.hp <= 0 {
                return Err(crate::i18n::trf("{} is down.", &[name]));
            }
            mem.hp = s.max_hp;
            mem.mp = s.max_mp;
        }
        Use::HealAll(n) => {
            for mm in g.party.members.iter_mut() {
                if mm.hp > 0 {
                    let ms = mm.stats();
                    mm.hp = (mm.hp + n).min(ms.max_hp);
                }
            }
        }
        Use::Cure => return Err("No one is poisoned out here.".into()),
        Use::None => return Err("That can't be used now.".into()),
    }
    g.party.add_item(id, -1);
    g.audio.sfx("heal");
    Ok(crate::i18n::trf("Used {}.", &[item(id).name]))
}

pub fn menu_update(g: &mut Game, mut s: MenuState, dt: f32) -> Mode {
    s.t += dt;
    if let Some((_, t)) = &mut s.msg {
        *t -= dt;
        if *t <= 0.0 {
            s.msg = None;
        }
    }
    let nm = g.party.members.len();
    match s.sub.clone() {
        Sub::Root => {
            nav(g, &mut s.cur, ROOT.len());
            if g.inp.cancel || g.inp.menu {
                g.audio.sfx("cancel");
                return Mode::Field;
            }
            if g.inp.confirm {
                g.audio.sfx("confirm");
                s.sub = match s.cur {
                    0 => Sub::Items(0, None),
                    1 => Sub::Techs(0, None),
                    2 => Sub::EquipWho(0),
                    3 => {
                        g.party.flags.insert("hint_journal".into());
                        Sub::Journal(0)
                    }
                    4 => Sub::Options(0),
                    5 => {
                        if g.can_save_here {
                            return Mode::SaveLoad(SaveState::new(true));
                        }
                        g.audio.sfx("buzz");
                        s.msg = Some(("You can only save at a save lantern.".into(), 2.0));
                        Sub::Root
                    }
                    _ => Sub::QuitConfirm(1),
                };
            }
        }
        Sub::Items(mut c, who) => {
            let list = consumables(&g.party);
            match who {
                None => {
                    nav(g, &mut c, list.len());
                    s.sub = Sub::Items(c, None);
                    if g.inp.cancel {
                        g.audio.sfx("cancel");
                        s.sub = Sub::Root;
                    } else if g.inp.confirm && !list.is_empty() {
                        if item(&list[c]).slot == Slot::Key {
                            g.audio.sfx("buzz");
                        } else {
                            g.audio.sfx("confirm");
                            s.sub = Sub::Items(c, Some(0));
                        }
                    }
                }
                Some(mut m) => {
                    nav(g, &mut m, nm);
                    s.sub = Sub::Items(c, Some(m));
                    if g.inp.cancel {
                        g.audio.sfx("cancel");
                        s.sub = Sub::Items(c, None);
                    } else if g.inp.confirm {
                        let id = list[c.min(list.len().saturating_sub(1))].clone();
                        match use_item_field(g, &id, m) {
                            Ok(msg) => s.msg = Some((msg, 1.5)),
                            Err(msg) => {
                                g.audio.sfx("buzz");
                                s.msg = Some((msg, 1.5));
                            }
                        }
                        let n = consumables(&g.party).len();
                        if n == 0 {
                            s.sub = Sub::Root;
                        } else if g.party.count(&id) == 0 {
                            s.sub = Sub::Items(c.min(n - 1), None);
                        }
                    }
                }
            }
        }
        Sub::Journal(mut top) => {
            let (lines, rows) = journal_lines(g);
            let max_top = lines.len().saturating_sub(rows);
            if g.inp.up_p && top > 0 {
                top -= 1;
                g.audio.sfx("cursor");
            }
            if g.inp.down_p && top < max_top {
                top += 1;
                g.audio.sfx("cursor");
            }
            s.sub = Sub::Journal(top.min(max_top));
            if g.inp.cancel || g.inp.confirm || g.inp.menu {
                g.audio.sfx("cancel");
                s.sub = Sub::Root;
            }
        }
        Sub::Techs(mut m, _) => {
            nav(g, &mut m, nm);
            s.sub = Sub::Techs(m, None);
            if g.inp.cancel || g.inp.confirm {
                g.audio.sfx("cancel");
                s.sub = Sub::Root;
            }
        }
        Sub::EquipWho(mut m) => {
            nav(g, &mut m, nm);
            s.sub = Sub::EquipWho(m);
            if g.inp.cancel {
                g.audio.sfx("cancel");
                s.sub = Sub::Root;
            } else if g.inp.confirm {
                g.audio.sfx("confirm");
                s.sub = Sub::EquipSlot(m, 0);
            }
        }
        Sub::EquipSlot(m, mut sl) => {
            nav(g, &mut sl, 3);
            s.sub = Sub::EquipSlot(m, sl);
            if g.inp.cancel {
                g.audio.sfx("cancel");
                s.sub = Sub::EquipWho(m);
            } else if g.inp.confirm {
                if equip_candidates(&g.party, m, sl).is_empty() {
                    g.audio.sfx("buzz");
                } else {
                    g.audio.sfx("confirm");
                    s.sub = Sub::EquipPick(m, sl, 0);
                }
            }
        }
        Sub::EquipPick(m, sl, mut c) => {
            let list = equip_candidates(&g.party, m, sl);
            nav(g, &mut c, list.len());
            s.sub = Sub::EquipPick(m, sl, c);
            if g.inp.cancel {
                g.audio.sfx("cancel");
                s.sub = Sub::EquipSlot(m, sl);
            } else if g.inp.confirm && !list.is_empty() {
                let new = list[c].clone();
                let mem = &mut g.party.members[m];
                let old = match sl {
                    0 => std::mem::replace(&mut mem.weapon, new.clone()),
                    1 => std::mem::replace(&mut mem.armor, new.clone()),
                    _ => std::mem::replace(&mut mem.acc, new.clone()),
                };
                let st = mem.stats();
                mem.hp = mem.hp.min(st.max_hp);
                mem.mp = mem.mp.min(st.max_mp);
                if !new.is_empty() {
                    g.party.add_item(&new, -1);
                }
                if !old.is_empty() {
                    g.party.add_item(&old, 1);
                }
                g.audio.sfx("item");
                s.sub = Sub::EquipSlot(m, sl);
            }
        }
        Sub::Options(mut c) => {
            if let Some(true) = options_input(g, &mut c) {
                s.sub = Sub::Root;
            } else {
                s.sub = Sub::Options(c);
            }
        }
        Sub::QuitConfirm(mut c) => {
            nav(g, &mut c, 2);
            s.sub = Sub::QuitConfirm(c);
            if g.inp.cancel {
                s.sub = Sub::Root;
            } else if g.inp.confirm {
                if c == 0 {
                    g.audio.stop_music();
                    g.battle = None;
                    g.dialog = None;
                    return Mode::Title(TitleState::new());
                }
                s.sub = Sub::Root;
            }
        }
    }
    Mode::Menu(s)
}

fn member_panel(g: &Game, x: f32, y: f32, w: f32, m: usize, sel: bool, t: f32) {
    let f = &g.assets.font;
    let mem = &g.party.members[m];
    let st = mem.stats();
    ui::window(x, y, w, 40.0);
    g.assets.sheet(&mem.id).draw(x + 16.0, y + 37.0, 0, if sel { crate::art::chars::walk_frame(t) } else { crate::art::chars::F_STAND }, WHITE);
    f.draw_sh(mem.name(), x + 30.0, y + 5.0, ui::gold());
    f.draw_sh(&crate::i18n::trf("Lv {}", &[&(mem.level).to_string()]), x + 30.0, y + 15.0, WHITE);
    let col = if mem.hp <= 0 { ui::red() } else { WHITE };
    let bx = x + 70.0;
    f.draw_sh("HP", bx, y + 5.0, ui::cyan());
    f.draw_right(&format!("{}/{}", mem.hp, st.max_hp), x + w - 8.0, y + 5.0, col);
    f.draw_sh("MP", bx, y + 15.0, ui::cyan());
    f.draw_right(&format!("{}/{}", mem.mp, st.max_mp), x + w - 8.0, y + 15.0, WHITE);
    let next = xp_for_level(mem.level + 1) - mem.xp;
    f.draw_sh("Next", bx, y + 25.0, ui::grey());
    f.draw_right(&format!("{}", next.max(0)), x + w - 8.0, y + 25.0, ui::grey());
    if sel {
        ui::cursor(f, x - 8.0, y + 14.0, t);
    }
}

pub fn menu_draw(g: &Game, s: &MenuState) {
    let f = &g.assets.font;
    fill(0.0, 0.0, vw(), vh(), Color::new(0.0, 0.0, 0.1, 0.45));
    // command column fits the longest (translated) command, plus the "!" on Journal
    let cw = ROOT.iter().map(|r| f.width(r)).fold(0.0, f32::max).max(40.0).round() + 28.0;
    let pw = vw() - cw - 22.0;
    let px = 10.0;
    // command column
    let cx = vw() - cw - 6.0;
    ui::window(cx, 6.0, cw, 75.5);
    for (i, r) in ROOT.iter().enumerate() {
        let col = if i == SAVE_ROW && !g.can_save_here { ui::grey() } else { WHITE };
        f.draw_sh(r, cx + 16.0, 11.0 + i as f32 * 9.5, col);
        if i == 3 && !g.party.flag("hint_journal") && (s.t * 3.0).sin() > -0.3 {
            f.draw_sh("!", cx + 18.0 + f.width(r), 11.0 + i as f32 * 9.5, ui::gold());
        }
        if i == s.cur && matches!(s.sub, Sub::Root) {
            ui::cursor(f, cx + 6.0, 11.0 + i as f32 * 9.5, s.t);
        }
    }
    // gold / time
    ui::window(cx, 85.5, cw, 30.0);
    f.draw_right(&format!("{} M", g.party.gold), cx + cw - 7.0, 90.5, ui::gold());
    let tt = g.party.playtime as u64;
    f.draw_right(&format!("{:02}:{:02}", tt / 3600, (tt / 60) % 60), cx + cw - 7.0, 101.5, WHITE);
    // location
    ui::window(cx, 119.5, cw, 18.0);
    let loc = crate::content::world::map_title(&g.map_id);
    f.draw_sh(&shorten(f, loc, cw - 10.0), cx + 5.0, 123.5, ui::cyan());

    let sel_member = match s.sub {
        Sub::Items(_, Some(m)) | Sub::Techs(m, _) | Sub::EquipWho(m) => Some(m),
        _ => None,
    };
    match &s.sub {
        Sub::Root | Sub::Items(_, Some(_)) | Sub::Techs(_, _) | Sub::EquipWho(_) | Sub::QuitConfirm(_) => {
            for m in 0..g.party.members.len() {
                member_panel(g, px, 6.0 + m as f32 * 44.0, pw, m, sel_member == Some(m), s.t);
            }
        }
        _ => {}
    }
    match &s.sub {
        Sub::Items(c, who) => {
            let list = consumables(&g.party);
            let (x, y, w) = if who.is_some() { (px, vh() - 70.0, pw) } else { (px, 6.0, pw) };
            let h = if who.is_some() { 64.0 } else { vh() - 12.0 };
            ui::window(x, y, w, h);
            let rows = ((h - 22.0) / 10.0) as usize;
            let start = c.saturating_sub(rows.saturating_sub(1));
            for (i, id) in list.iter().enumerate().skip(start).take(rows) {
                let yy = y + 6.0 + (i - start) as f32 * 10.0;
                let it = item(id);
                f.draw_sh(it.name, x + 16.0, yy, if it.slot == Slot::Key { ui::cyan() } else { WHITE });
                f.draw_right(&format!("x{}", g.party.count(id)), x + w - 8.0, yy, WHITE);
                if i == *c && who.is_none() {
                    ui::cursor(f, x + 6.0, yy, s.t);
                }
            }
            if list.is_empty() {
                f.draw_sh("(empty)", x + 16.0, y + 6.0, ui::grey());
            }
            if let Some(id) = list.get(*c) {
                f.draw_sh(&shorten(f, item(id).desc, w - 16.0), x + 8.0, y + h - 14.0, ui::cyan());
            }
        }
        Sub::Techs(m, _) => {
            let mem = &g.party.members[*m];
            let y = 6.0 + g.party.members.len() as f32 * 44.0;
            let h = vh() - y - 6.0;
            ui::window(px, y, pw, h);
            let mut list: Vec<Tech> = mem.known_techs();
            for t in techs() {
                if let Some(p) = t.partner {
                    if (t.user == mem.id || p == mem.id) && g.party.has(t.user) && g.party.has(p) {
                        let (a, b) = dual_requires(t.id);
                        if g.party.member(t.user).map(|x| x.knows(a)).unwrap_or(false) && g.party.member(p).map(|x| x.knows(b)).unwrap_or(false) {
                            list.push(t);
                        }
                    }
                }
            }
            let rows = ((h - 8.0) / 10.0) as usize;
            for (i, t) in list.iter().enumerate().take(rows) {
                let yy = y + 5.0 + i as f32 * 10.0;
                let name = if t.partner.is_some() { format!("{}*", crate::i18n::tr(t.name)) } else { t.name.to_string() };
                f.draw_sh(&name, px + 8.0, yy, if t.partner.is_some() { ui::gold() } else { WHITE });
                f.draw_sh(&shorten(f, t.desc, pw - 100.0), px + 86.0, yy, ui::grey());
            }
            if list.is_empty() {
                f.draw_sh("No techs yet. Keep fighting!", px + 8.0, y + 5.0, ui::grey());
            }
        }
        Sub::EquipSlot(m, sl) | Sub::EquipPick(m, sl, _) => {
            member_panel(g, px, 6.0, pw, *m, false, s.t);
            let mem = &g.party.members[*m];
            let st = mem.stats();
            ui::window(px, 50.0, pw, 34.0);
            let slots = [("Weapon", &mem.weapon), ("Armor", &mem.armor), ("Charm", &mem.acc)];
            for (i, (k, v)) in slots.iter().enumerate() {
                let yy = 54.0 + i as f32 * 9.5;
                f.draw_sh(k, px + 16.0, yy, ui::cyan());
                f.draw_sh(if v.is_empty() { "-" } else { item(v).name }, px + 60.0, yy, WHITE);
                if i == *sl {
                    ui::cursor(f, px + 6.0, yy, s.t);
                }
            }
            ui::window(px, 88.0, pw * 0.45, 70.0);
            let stats = [("Power", st.pow), ("Defense", st.def), ("Magic", st.mag), ("M.Def", st.mdef), ("Speed", st.spd), ("Max HP", st.max_hp)];
            // preview
            let preview = if let Sub::EquipPick(_, _, c) = &s.sub {
                equip_candidates(&g.party, *m, *sl).get(*c).map(|new| {
                    let mut mm = mem.clone();
                    match sl {
                        0 => mm.weapon = new.clone(),
                        1 => mm.armor = new.clone(),
                        _ => mm.acc = new.clone(),
                    }
                    mm.stats()
                })
            } else {
                None
            };
            for (i, (k, v)) in stats.iter().enumerate() {
                let yy = 93.0 + i as f32 * 10.0;
                f.draw_sh(k, px + 8.0, yy, WHITE);
                f.draw_right(&v.to_string(), px + pw * 0.45 - 24.0, yy, WHITE);
                if let Some(p) = preview {
                    let nv = [p.pow, p.def, p.mag, p.mdef, p.spd, p.max_hp][i];
                    let col = if nv > *v { ui::green() } else if nv < *v { ui::red() } else { ui::grey() };
                    f.draw_right(&nv.to_string(), px + pw * 0.45 - 6.0, yy, col);
                }
            }
            if let Sub::EquipPick(_, _, c) = &s.sub {
                let list = equip_candidates(&g.party, *m, *sl);
                let lx = px + pw * 0.45 + 4.0;
                let lw = pw * 0.55 - 4.0;
                ui::window(lx, 88.0, lw, 70.0);
                for (i, id) in list.iter().enumerate().take(6) {
                    let yy = 93.0 + i as f32 * 10.0;
                    let name = if id.is_empty() { "(remove)" } else { item(id).name };
                    f.draw_sh(&shorten(f, name, lw - 20.0), lx + 14.0, yy, WHITE);
                    if i == *c {
                        ui::cursor(f, lx + 5.0, yy, s.t);
                    }
                }
            }
        }
        Sub::Options(c) => options_draw(g, *c, s.t),
        Sub::Journal(top) => journal_draw(g, px, pw, *top, s.t),
        Sub::QuitConfirm(c) => {
            let x = vw() / 2.0 - 60.0;
            ui::window(x, vh() / 2.0 - 20.0, 120.0, 40.0);
            f.draw_center("Return to title?", vw() / 2.0, vh() / 2.0 - 15.0, WHITE);
            f.draw_sh("Yes", x + 30.0, vh() / 2.0 - 3.0, WHITE);
            f.draw_sh("No", x + 74.0, vh() / 2.0 - 3.0, WHITE);
            ui::cursor(f, x + 20.0 + *c as f32 * 44.0, vh() / 2.0 - 3.0, s.t);
        }
        _ => {}
    }
    if let Some((m, _)) = &s.msg {
        let w = f.width(m) + 16.0;
        ui::window((vw() - w) / 2.0, vh() - 26.0, w, 18.0);
        f.draw_center(m, vw() / 2.0, vh() - 21.0, WHITE);
    }
}

fn shorten(f: &crate::engine::font::Font, s: &str, w: f32) -> String {
    if f.width(s) <= w {
        return s.to_string();
    }
    let mut out = String::new();
    for c in s.chars() {
        if f.width(&format!("{}{}..", out, c)) > w {
            break;
        }
        out.push(c);
    }
    format!("{}..", out)
}

// ======================================================================= shop

pub struct ShopState {
    pub id: &'static str,
    pub tab: usize, // 0 buy 1 sell 2 exit
    pub cur: usize,
    pub inlist: bool,
    pub t: f32,
    pub msg: Option<(String, f32)>,
}

impl ShopState {
    pub fn new(id: &'static str) -> Self {
        ShopState { id, tab: 0, cur: 0, inlist: false, t: 0.0, msg: None }
    }
}

fn sellable(p: &Party) -> Vec<String> {
    p.inv.keys().filter(|k| item(k).slot != Slot::Key && item(k).price > 0).cloned().collect()
}

pub fn shop_update(g: &mut Game, mut s: ShopState, dt: f32) -> Mode {
    s.t += dt;
    if let Some((_, t)) = &mut s.msg {
        *t -= dt;
        if *t <= 0.0 {
            s.msg = None;
        }
    }
    if !s.inlist {
        if g.inp.left_p {
            s.tab = (s.tab + 2) % 3;
            g.audio.sfx("cursor");
        }
        if g.inp.right_p {
            s.tab = (s.tab + 1) % 3;
            g.audio.sfx("cursor");
        }
        if g.inp.cancel || (g.inp.confirm && s.tab == 2) {
            g.audio.sfx("cancel");
            return Mode::Field;
        }
        if g.inp.confirm {
            g.audio.sfx("confirm");
            s.inlist = true;
            s.cur = 0;
        }
        return Mode::Shop(s);
    }
    let list: Vec<String> = if s.tab == 0 { shop(s.id).iter().map(|x| x.to_string()).collect() } else { sellable(&g.party) };
    if list.is_empty() {
        s.inlist = false;
        return Mode::Shop(s);
    }
    s.cur = s.cur.min(list.len() - 1);
    nav(g, &mut s.cur, list.len());
    if g.inp.cancel {
        g.audio.sfx("cancel");
        s.inlist = false;
    } else if g.inp.confirm {
        let id = &list[s.cur];
        let it = item(id);
        if s.tab == 0 {
            if g.party.gold >= it.price {
                g.party.gold -= it.price;
                g.party.add_item(id, 1);
                g.audio.sfx("item");
                s.msg = Some((crate::i18n::trf("Bought {}.", &[it.name]), 1.2));
            } else {
                g.audio.sfx("buzz");
                s.msg = Some(("Not enough Marks.".into(), 1.2));
            }
        } else {
            g.party.add_item(id, -1);
            g.party.gold += it.price / 2;
            g.audio.sfx("item");
            s.msg = Some((crate::i18n::trf("Sold {} for {}.", &[it.name, &(it.price / 2).to_string()]), 1.2));
        }
    }
    Mode::Shop(s)
}

pub fn shop_draw(g: &Game, s: &ShopState) {
    let f = &g.assets.font;
    let w = vw() - 20.0;
    ui::window(10.0, 8.0, w, 20.0);
    for (i, tab) in ["Buy", "Sell", "Exit"].iter().enumerate() {
        let x = 26.0 + i as f32 * 50.0;
        f.draw_sh(tab, x, 13.0, if i == s.tab { ui::gold() } else { WHITE });
        if i == s.tab && !s.inlist {
            ui::cursor(f, x - 10.0, 13.0, s.t);
        }
    }
    f.draw_right(&crate::i18n::trf("{} Marks", &[&g.party.gold.to_string()]), w + 2.0, 13.0, ui::gold());
    let list: Vec<String> = if s.tab == 0 { shop(s.id).iter().map(|x| x.to_string()).collect() } else { sellable(&g.party) };
    let lh = vh() - 90.0;
    ui::window(10.0, 32.0, w, lh);
    let rows = ((lh - 10.0) / 10.0) as usize;
    let start = s.cur.saturating_sub(rows.saturating_sub(1));
    for (i, id) in list.iter().enumerate().skip(start).take(rows) {
        let it = item(id);
        let yy = 37.0 + (i - start) as f32 * 10.0;
        let can = s.tab == 1 || g.party.gold >= it.price;
        f.draw_sh(it.name, 26.0, yy, if can { WHITE } else { ui::grey() });
        let price = if s.tab == 0 { it.price } else { it.price / 2 };
        f.draw_right(&format!("{}", price), w - 30.0, yy, ui::gold());
        f.draw_right(&format!("x{}", g.party.owned(id)), w + 2.0, yy, ui::grey());
        if s.inlist && i == s.cur {
            ui::cursor(f, 16.0, yy, s.t);
        }
    }
    // description + equip comparison
    ui::window(10.0, vh() - 54.0, w, 46.0);
    if s.inlist {
        if let Some(id) = list.get(s.cur) {
            let it = item(id);
            f.draw_sh(it.desc, 18.0, vh() - 49.0, ui::cyan());
            let mut x = 18.0;
            for m in &g.party.members {
                let fits = match it.slot {
                    Slot::Weapon => it.who == m.id,
                    Slot::Armor | Slot::Accessory => true,
                    _ => false,
                };
                if !fits {
                    continue;
                }
                let cur = match it.slot {
                    Slot::Weapon => item(&m.weapon),
                    Slot::Armor => item(&m.armor),
                    _ => {
                        if m.acc.is_empty() {
                            Item { atk: 0, def: 0, mag: 0, mdef: 0, spd: 0, hp: 0, ..item("shell") }
                        } else {
                            item(&m.acc)
                        }
                    }
                };
                let d = (it.atk - cur.atk) + (it.def - cur.def) + (it.mag - cur.mag) + (it.mdef - cur.mdef) + (it.spd - cur.spd);
                let txt = format!("{} {}{}", crate::i18n::tr(m.name()), if d >= 0 { "+" } else { "" }, d);
                f.draw_sh(&txt, x, vh() - 37.0, if d > 0 { ui::green() } else if d < 0 { ui::red() } else { ui::grey() });
                x += f.width(&txt) + 12.0;
            }
        }
    }
    if let Some((m, _)) = &s.msg {
        f.draw_sh(m, 18.0, vh() - 25.0, WHITE);
    }
}

// ======================================================================= save / load

pub struct SaveState {
    pub after_credits: bool,
    pub saving: bool,
    pub cur: usize,
    pub t: f32,
    pub msg: Option<(String, f32)>,
}

impl SaveState {
    pub fn new(saving: bool) -> Self {
        SaveState { saving, cur: 0, t: 0.0, msg: None, after_credits: false }
    }

    /// The slots listed: the player's three, plus the autosave when loading (if there is one).
    fn slots(&self) -> Vec<usize> {
        let auto = !self.saving && slot_info(AUTOSAVE) != SlotInfo::Empty;
        (if auto { AUTOSAVE } else { 1 }..SLOTS).collect()
    }
}

fn slot_text(info: &SlotInfo) -> String {
    use crate::i18n::{tr, trf};
    match info {
        SlotInfo::Empty => tr("- empty -").to_string(),
        SlotInfo::Damaged => tr("- damaged -").to_string(),
        SlotInfo::Saved { lead, level, map, playtime } => {
            let t = *playtime as u64;
            format!("{} {}  {}  {:02}:{:02}", tr(lead), trf("Lv {}", &[&level.to_string()]), tr(crate::content::world::map_title(map)), t / 3600, (t / 60) % 60)
        }
    }
}

pub fn saveload_update(g: &mut Game, mut s: SaveState, dt: f32) -> Mode {
    s.t += dt;
    if let Some((_, t)) = &mut s.msg {
        *t -= dt;
        if *t <= 0.0 {
            s.msg = None;
            if s.after_credits {
                return Mode::Title(TitleState::new());
            }
            if s.saving {
                return Mode::Field;
            }
        }
        return Mode::SaveLoad(s);
    }
    let slots = s.slots();
    nav(g, &mut s.cur, slots.len());
    if g.inp.cancel {
        g.audio.sfx("cancel");
        if s.after_credits || !s.saving {
            return Mode::Title(TitleState::new());
        }
        return Mode::Field;
    }
    if g.inp.confirm {
        let slot = slots[s.cur.min(slots.len() - 1)];
        if s.saving {
            if g.save_to(slot) {
                g.audio.sfx("save");
                s.msg = Some(("Your journey has been recorded.".into(), 1.2));
            } else {
                g.audio.sfx("buzz");
                s.msg = Some(("Could not write save file!".into(), 1.5));
            }
        } else if g.load_game(slot) {
            g.audio.sfx("save");
            return Mode::Field;
        } else {
            g.audio.sfx("buzz");
            if slot_info(slot) == SlotInfo::Damaged {
                s.msg = Some(("This save can't be read.".into(), 1.5));
            }
        }
    }
    Mode::SaveLoad(s)
}

pub fn saveload_draw(g: &Game, s: &SaveState) {
    let f = &g.assets.font;
    fill(0.0, 0.0, vw(), vh(), Color::new(0.0, 0.0, 0.08, 0.7));
    let w = vw() - 40.0;
    let x = 20.0;
    ui::window(x, 14.0, w, 18.0);
    let head = if s.after_credits { "Save your cleared game?" } else if s.saving { "Save Journey" } else { "Continue Journey" };
    f.draw_center(head, vw() / 2.0, 18.0, ui::gold());
    let slots = s.slots();
    // four rows (with the autosave) sit a little higher so they still fit the 16:9 frame
    let top = if slots.len() > 3 { 36.0 } else { 40.0 };
    for (i, &slot) in slots.iter().enumerate() {
        let y = top + i as f32 * 34.0;
        ui::window(x, y, w, 30.0);
        let head = if slot == AUTOSAVE { "Autosave".to_string() } else { crate::i18n::trf("Slot {}", &[&slot.to_string()]) };
        f.draw_sh(&head, x + 18.0, y + 5.0, ui::cyan());
        f.draw_sh(&slot_text(&slot_info(slot)), x + 18.0, y + 16.0, WHITE);
        if i == s.cur {
            ui::cursor(f, x + 7.0, y + 10.0, s.t);
        }
    }
    if let Some((m, _)) = &s.msg {
        let mw = f.width(m) + 16.0;
        ui::window((vw() - mw) / 2.0, vh() - 30.0, mw, 18.0);
        f.draw_center(m, vw() / 2.0, vh() - 25.0, WHITE);
    }
}

// ======================================================================= game over & credits

pub fn gameover_update(g: &mut Game, t: f32) -> Mode {
    if t > 2.0 && g.inp.confirm {
        g.audio.sfx("confirm");
        g.battle = None;
        if any_save() {
            return Mode::SaveLoad(SaveState::new(false));
        }
        return Mode::Title(TitleState::new());
    }
    Mode::GameOver(t)
}

pub fn gameover_draw(g: &Game, t: f32) {
    let f = &g.assets.font;
    fill(0.0, 0.0, vw(), vh(), Color::new(0.02, 0.0, 0.06, (t / 1.5).min(1.0)));
    let a = ((t - 0.8) / 1.0).clamp(0.0, 1.0);
    f.draw_scaled("THE TIDE CLAIMS YOU", ((vw() - f.width("THE TIDE CLAIMS YOU") * 2.0) / 2.0).round(), vh() * 0.38, 2.0, Color::new(0.8, 0.85, 1.0, a));
    if t > 2.0 {
        f.draw_center(&g.inp.sub(crate::i18n::tr("Press {A} to return to the last save")), vw() / 2.0, vh() * 0.6, Color::new(1.0, 1.0, 1.0, ((t - 2.0) * 2.0).min(0.8)));
    }
}

const CREDITS: &[(&str, &str)] = &[
    ("", "TIDE OF ERAS"),
    ("", ""),
    ("The Drowned Bell", "Chapter 1"),
    ("The Ember Bell", "Chapter 2"),
    ("The Frost Bell", "Chapter 3"),
    ("The Hollow Tide", "Chapter 4"),
    ("", ""),
    ("STARRING", ""),
    ("Wren Halloway", "keeper of Saltmere Light"),
    ("Izzy Marrow", "engineer, salvager, hostage (briefly)"),
    ("Sela", "priestess of the Tide Order"),
    ("", ""),
    ("WITH", ""),
    ("Odile Halloway", "who kept the lamp lit"),
    ("Thessaly Marrow", "elder of Old Mere"),
    ("Master Orin", "last Tidewright of the Sanctum"),
    ("Forgemother Kael", "who cast the first Bell"),
    ("Professor Ilse Marrow", "who mended the last"),
    ("Vesper", "Bellwright of Rimehaven, keeper of the Dawn"),
    ("", ""),
    ("AND", ""),
    ("Brother Hask", "the Drowned"),
    ("Gorrak", "the Maw"),
    ("Pyraxis", "the mountain's heart"),
    ("The Rime Colossus", ""),
    ("The Hollow Tide", "the hunger beneath time"),
    ("", ""),
    ("Story, art, music & code", "made with Claude"),
    ("Engine", "Rust + macroquad"),
    ("", ""),
    ("The tide comes in.", ""),
    ("The tide goes out.", ""),
    ("Thank you for playing.", ""),
    ("", ""),
    ("", "THE END"),
];

pub fn credits_update(g: &mut Game, t: f32) -> Mode {
    let end = CREDITS.len() as f32 * 1.6 + 8.0;
    if t > end || (t > 3.0 && g.inp.confirm && t > end - 6.0) {
        g.audio.stop_music();
        return Mode::SaveLoad(SaveState { saving: true, cur: 0, t: 0.0, msg: None, after_credits: true });
    }
    Mode::Credits(t)
}

pub fn credits_draw(g: &Game, t: f32) {
    let f = &g.assets.font;
    fill(0.0, 0.0, vw(), vh(), hex("#05060f"));
    // slow tide at the bottom
    for i in 0..30 {
        let y = vh() - 20.0 + i as f32 * 0.7;
        let off = ((t * 0.6 + i as f32 * 0.4).sin() * 8.0).round();
        fill(off, y, vw(), 1.0, Color::new(0.1, 0.2, 0.45, 0.25));
    }
    let speed = 14.0;
    for (i, (a, b)) in CREDITS.iter().enumerate() {
        let y = vh() + 10.0 + i as f32 * 22.0 - t * speed;
        let stop = vh() / 2.0 - 10.0;
        let y = if i == CREDITS.len() - 1 { y.max(stop) } else { y };
        if y < -20.0 || y > vh() + 20.0 {
            continue;
        }
        let edge = ((y / 20.0).min((vh() - y) / 20.0)).clamp(0.0, 1.0);
        if !a.is_empty() {
            f.draw_center(a, vw() / 2.0, y, with_alpha(if b.is_empty() { ui::gold() } else { WHITE }, edge));
        }
        if !b.is_empty() {
            f.draw_center(b, vw() / 2.0, y + 10.0, with_alpha(if a.is_empty() { ui::gold() } else { ui::cyan() }, edge));
        }
    }
}

// ======================================================================= era travel (save lanterns)

/// Ages the party can ride the Echo to: (label, sub-label, map, x, y, facing).
pub fn travel_targets(p: &crate::game::party::Party) -> Vec<(&'static str, &'static str, &'static str, i32, i32, usize)> {
    if p.flag("finale") {
        return vec![];
    }
    let mut v = vec![];
    if p.flag("chapter1_clear") {
        v.push(("Old Mere", "Age of Tides - year 606", "old_mere", 17, 1, 0));
    }
    if p.flag("ch2_started") {
        v.push(("Cinderfall", "Age of Embers - year 88", "cinderfall", 1, 14, 3));
    }
    if p.flag("ch3_started") {
        v.push(("Rimehaven", "Age of Frost - year 1650", "rimehaven", 1, 14, 3));
    }
    if p.flag("ch4_started") {
        v.push(("Hollow Shore", "Outside time", "hollow_shore", 37, 7, 2));
    }
    v
}

pub fn travel_update(g: &mut Game, mut c: usize) -> Mode {
    let list = travel_targets(&g.party);
    if list.is_empty() {
        return Mode::Field;
    }
    nav(g, &mut c, list.len());
    if g.inp.cancel {
        g.audio.sfx("cancel");
        return Mode::Field;
    }
    if g.inp.confirm {
        let (_, _, map, x, y, d) = list[c.min(list.len() - 1)];
        if map == g.map_id {
            g.audio.sfx("buzz");
            return Mode::Travel(c);
        }
        g.audio.sfx("rift");
        g.pending_warp = Some((map.to_string(), x, y, d));
        g.fade_to(1.0, 2.0);
        return Mode::Field;
    }
    Mode::Travel(c)
}

pub fn travel_draw(g: &Game, c: usize) {
    let f = &g.assets.font;
    let list = travel_targets(&g.party);
    let w = 190.0;
    let h = 22.0 + list.len() as f32 * 20.0;
    let x = ((vw() - w) / 2.0).round();
    let y = ((vh() - h) / 2.0).round();
    ui::window(x, y, w, h);
    f.draw_center("Ride the Echo", vw() / 2.0, y + 6.0, ui::gold());
    for (k, (name, sub, map, ..)) in list.iter().enumerate() {
        let yy = y + 20.0 + k as f32 * 20.0;
        let here = *map == g.map_id;
        f.draw_sh(name, x + 22.0, yy, if here { ui::grey() } else { WHITE });
        f.draw_sh(if here { "(you are here)" } else { sub }, x + 22.0, yy + 9.0, ui::cyan());
        if k == c {
            ui::cursor(f, x + 10.0, yy, g.t);
        }
    }
}

fn journal_box() -> (f32, f32) {
    (6.0, vh() - 12.0)
}

/// The journal as display lines: (text, colour, indent, gap above). Also returns how many rows fit.
fn journal_lines(g: &Game) -> (Vec<(String, Color, f32)>, usize) {
    use crate::game::journal::{main_goal, side_quests};
    let f = &g.assets.font;
    let w = vw() - 64.0 - 22.0;
    let tw = w - 20.0;
    let mut v: Vec<(String, Color, f32)> = vec![];
    let (chapter, goal) = main_goal(&g.party);
    v.push((chapter.to_string(), ui::gold(), 8.0));
    for l in f.wrap(goal, tw) {
        v.push((l, WHITE, 12.0));
    }
    v.push((String::new(), WHITE, 0.0));
    v.push(("Side Quests".to_string(), ui::gold(), 8.0));
    let quests = side_quests(&g.party);
    if quests.is_empty() {
        v.push(("None yet. Talk to people!".to_string(), ui::grey(), 12.0));
    }
    // open quests first, then finished ones
    for q in quests.iter().filter(|q| !q.done) {
        v.push((q.title.to_string(), ui::cyan(), 12.0));
        for l in f.wrap(&q.text, tw - 8.0) {
            v.push((l, WHITE, 18.0));
        }
    }
    for q in quests.iter().filter(|q| q.done) {
        v.push((crate::i18n::trf("{} (done)", &[q.title]), ui::grey(), 12.0));
    }
    let (_, h) = journal_box();
    let rows = ((h - 12.0) / 10.0).floor() as usize;
    (v, rows)
}

fn journal_draw(g: &Game, x: f32, w: f32, top: usize, t: f32) {
    let f = &g.assets.font;
    let (y0, h) = journal_box();
    ui::window(x, y0, w, h);
    let (lines, rows) = journal_lines(g);
    let mut y = y0 + 6.0;
    for (text, col, indent) in lines.iter().skip(top).take(rows) {
        f.draw_sh(text, x + indent, y, *col);
        y += 10.0;
    }
    // scroll hints
    let blink = (t * 4.0).sin() > -0.3;
    if blink && top > 0 {
        f.draw_right("^", x + w - 6.0, y0 + 4.0, ui::gold());
    }
    if blink && top + rows < lines.len() {
        f.draw_right("v", x + w - 6.0, y0 + h - 12.0, ui::gold());
    }
}
