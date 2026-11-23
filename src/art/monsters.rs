//! Monster sprites for Tide of Eras. All sprites are original, hand-authored
//! pixel art built from text maps of *material* characters which are then
//! auto-shaded (light from the top-left) and outlined.
//!
//! `monster_frames(id)` returns two idle frames (same size). Sprites face LEFT.
use crate::engine::gfx::*;
use macroquad::prelude::*;

// ---------------------------------------------------------------------------
// Material grid helpers
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Grid {
    w: i32,
    h: i32,
    c: Vec<char>,
    /// Optional per-cell form lightness (0..1) used for volumetric shading; NaN = edge shading only.
    l: Vec<f32>,
}

impl Grid {
    fn new(w: usize, h: usize) -> Self {
        Grid { w: w as i32, h: h as i32, c: vec![' '; w * h], l: vec![f32::NAN; w * h] }
    }
    fn get(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            ' '
        } else {
            self.c[(y * self.w + x) as usize]
        }
    }
    fn set(&mut self, x: i32, y: i32, ch: char) {
        self.setl(x, y, ch, f32::NAN);
    }
    fn setl(&mut self, x: i32, y: i32, ch: char, l: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.c[(y * self.w + x) as usize] = ch;
            self.l[(y * self.w + x) as usize] = l;
        }
    }
    fn getl(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { f32::NAN } else { self.l[(y * self.w + x) as usize] }
    }
    /// Paint a text map. '.' and ' ' are skipped, '_' erases.
    fn paint(&mut self, ox: i32, oy: i32, rows: &[&str]) {
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                match ch {
                    '.' | ' ' => {}
                    '_' => self.set(ox + x as i32, oy + y as i32, ' '),
                    c => self.set(ox + x as i32, oy + y as i32, c),
                }
            }
        }
    }
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ch: char) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, ch);
                }
            }
        }
    }
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, ch: char) {
        let (mut x0, mut y0) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set(x0, y0, ch);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
    /// Replace `from` with `to` only where it is currently `on`.
    fn replace_in(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, from: char, to: char) {
        for y in y0..y1 {
            for x in x0..x1 {
                if self.get(x, y) == from {
                    self.set(x, y, to);
                }
            }
        }
    }
    /// Move the content of a rectangle by (dx,dy); vacated cells become empty.
    fn shift(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, dx: i32, dy: i32) {
        let old = self.clone();
        for y in y0..y1 {
            for x in x0..x1 {
                self.set(x, y, ' ');
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let ch = old.get(x, y);
                if ch != ' ' {
                    self.setl(x + dx, y + dy, ch, old.getl(x, y));
                }
            }
        }
    }
    /// Breathing squash: everything above `split` moves down 1px (row split-1 is absorbed).
    fn squash(&mut self, split: i32) {
        let old = self.clone();
        for y in 0..split {
            for x in 0..self.w {
                let (ch, l) = if y == 0 { (' ', f32::NAN) } else { (old.get(x, y - 1), old.getl(x, y - 1)) };
                self.setl(x, y, ch, l);
            }
        }
    }
}

/// Palette entry kinds.
#[derive(Clone, Copy)]
enum P {
    /// Auto-shaded material: [shadow, base, light, highlight].
    R([Color; 4]),
    /// Auto-shaded 5-tone material: [deep shadow, shadow, base, light, highlight].
    R5([Color; 5]),
    /// Flat colour that counts as a separate surface for shading.
    F(Color),
    /// Flat detail colour that is "invisible" to shading of neighbours (eyes, spots).
    D(Color),
}

fn ramp(s: [&str; 4]) -> P {
    P::R([hex(s[0]), hex(s[1]), hex(s[2]), hex(s[3])])
}
fn ramp_a(s: [&str; 4], a: f32) -> P {
    P::R([
        with_alpha(hex(s[0]), a),
        with_alpha(hex(s[1]), a),
        with_alpha(hex(s[2]), a),
        with_alpha(hex(s[3]), (a + 0.15).min(1.0)),
    ])
}
fn r5(s: [&str; 5]) -> P {
    P::R5([hex(s[0]), hex(s[1]), hex(s[2]), hex(s[3]), hex(s[4])])
}
fn r5a(s: [&str; 5], a: f32) -> P {
    P::R5([
        with_alpha(hex(s[0]), a),
        with_alpha(hex(s[1]), a),
        with_alpha(hex(s[2]), a),
        with_alpha(hex(s[3]), (a + 0.1).min(1.0)),
        with_alpha(hex(s[4]), (a + 0.2).min(1.0)),
    ])
}
fn f(s: &str) -> P {
    P::F(hex(s))
}
fn d(s: &str) -> P {
    P::D(hex(s))
}
fn da(s: &str, a: f32) -> P {
    P::D(with_alpha(hex(s), a))
}

const OUTLINE: &str = "#1a1c2c";

fn lookup(pal: &[(char, P)], ch: char) -> Option<P> {
    pal.iter().find(|(c, _)| *c == ch).map(|(_, p)| *p)
}

/// Shade the material grid and produce a canvas (with outline).
fn render(g: &Grid, pal: &[(char, P)], outline: Option<Color>) -> Canvas {
    let mut cv = Canvas::new(g.w as usize, g.h as usize);
    let is_detail = |ch: char| matches!(lookup(pal, ch), Some(P::D(_)));
    for y in 0..g.h {
        for x in 0..g.w {
            let ch = g.get(x, y);
            if ch == ' ' {
                continue;
            }
            let Some(p) = lookup(pal, ch) else { continue };
            let same = |dx: i32, dy: i32| {
                let n = g.get(x + dx, y + dy);
                n == ch || (n != ' ' && is_detail(n))
            };
            let edge_idx = || {
                let up = same(0, -1);
                let dn = same(0, 1);
                let lf = same(-1, 0);
                let rt = same(1, 0);
                let lit = !up || !lf;
                let drk = !dn || !rt;
                match (lit, drk) {
                    (true, false) => {
                        if !up && !lf {
                            3
                        } else {
                            2
                        }
                    }
                    (false, true) => 0,
                    (true, true) => {
                        if !up && dn {
                            2
                        } else {
                            1
                        }
                    }
                    (false, false) => {
                        if !same(1, 1) || !same(0, 2) {
                            0
                        } else if !same(-1, -1) {
                            2
                        } else {
                            1
                        }
                    }
                }
            };
            let lum = g.getl(x, y);
            let form_tone = |n: usize| {
                let mut v = lum;
                if !same(0, -1) || !same(-1, 0) {
                    v += 0.1;
                }
                if !same(0, 1) || !same(1, 0) {
                    v -= 0.12;
                }
                tone(v, n, x, y)
            };
            let col = match p {
                P::F(c) | P::D(c) => c,
                P::R(r) => {
                    if lum.is_nan() {
                        r[edge_idx()]
                    } else {
                        r[form_tone(4)]
                    }
                }
                P::R5(r) => {
                    if lum.is_nan() {
                        r[[1, 2, 3, 4][edge_idx()]]
                    } else {
                        r[form_tone(5)]
                    }
                }
            };
            cv.set(x, y, col);
        }
    }
    if let Some(o) = outline {
        cv.outline(o);
    }
    cv
}

/// Ordered-dither quantisation of a 0..1 lightness into `n` tones.
fn tone(v: f32, n: usize, x: i32, y: i32) -> usize {
    const B: [[f32; 4]; 4] = [[0., 8., 2., 10.], [12., 4., 14., 6.], [3., 11., 1., 9.], [15., 7., 13., 5.]];
    let t = (B[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0 - 0.5;
    let s = v.clamp(0.0, 1.0) * n as f32 + t * 0.7;
    (s.floor().max(0.0) as usize).min(n - 1)
}

fn grid_from(w: usize, h: usize, rows: &[&str]) -> Grid {
    let mut g = Grid::new(w, h);
    g.paint(1, 1, rows);
    g
}

fn placeholder() -> Vec<Canvas> {
    let mut a = Canvas::new(16, 16);
    let mut b = Canvas::new(16, 16);
    for y in 0..16 {
        for x in 0..16 {
            let c = if (x / 4 + y / 4) % 2 == 0 { hex("#ff00ff") } else { hex("#200020") };
            a.set(x, y, c);
            b.set(x, y, if (x / 4 + y / 4) % 2 == 1 { hex("#ff00ff") } else { hex("#200020") });
        }
    }
    vec![a, b]
}

/// Two idle-animation frames for the monster (same size). Sprites FACE LEFT.
pub fn monster_frames(id: &str) -> Vec<Canvas> {
    match id {
        "gullhawk" => gullhawk(),
        "tidejelly" => tidejelly(),
        "shellback" => shellback(),
        "mossback" => mossback(),
        "thornling" => thornling(),
        "acolyte" => acolyte(),
        "wisp" => wisp(),
        "reefcrab" => reefcrab(),
        "spineel" => spineel(),
        "coralgolem" => coralgolem(),
        "hask" => hask(),
        "gorrak_body" => gorrak_body(),
        "gorrak_claw" => gorrak_claw(),
        "cinderling" => cinderling(),
        "ashhound" => ashhound(),
        "magmaslug" => magmaslug(),
        "obsidian_golem" => obsidian_golem(),
        "forge_imp" => forge_imp(),
        "scorchwing" => scorchwing(),
        "cinderjaw" => cinderjaw(),
        "pyraxis_body" => pyraxis_body(),
        "pyraxis_vent" => pyraxis_vent(),
        "frostfang" => frostfang(),
        "rimewisp" => rimewisp(),
        "icebeetle" => icebeetle(),
        "clock_sentry" => clock_sentry(),
        "snowwraith" => snowwraith(),
        "glacier_golem" => glacier_golem(),
        "vesper" => vesper(),
        "rime_colossus" => rime_colossus(),
        "colossus_arm" => colossus_arm(),
        "hollow_shade" => hollow_shade(),
        "echo_knight" => echo_knight(),
        "voidray" => voidray(),
        "time_eater" => time_eater(),
        "bell_wraith" => bell_wraith(),
        "hollow_tide" => hollow_tide(),
        "hollow_hand" => hollow_hand(),
        "glass_matriarch" => glass_matriarch(),
        "lamp_specter" => lamp_specter(),
        _ => placeholder(),
    }
}

fn out() -> Option<Color> {
    Some(hex(OUTLINE))
}

// ---------------------------------------------------------------------------
// Present day coast
// ---------------------------------------------------------------------------

fn gullhawk() -> Vec<Canvas> {
    let pal = [
        ('w', ramp(["#8f9cc0", "#dfe6ee", "#f6f8fa", "#fffbe6"])),
        ('g', ramp(["#4a5274", "#7c88a8", "#a8b4cc", "#d4dcea"])),
        ('d', ramp(["#1e2238", "#2e3450", "#4a5070", "#6a7090"])),
        ('f', d("#5a6488")),
        ('b', ramp(["#b0481c", "#e8842c", "#f8b048", "#ffe08a"])),
        ('l', f("#d8702c")),
        ('e', d("#1a1c2c")),
        ('y', d("#ff9a3c")),
        ('k', d("#2a2438")),
    ];
    let body = [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "...ww.................",
        "..wwwwk...............",
        ".wwkkww...............",
        "bwyeeww.gggggg........",
        "bbbwwwwwwwggggggwww...",
        "bb.wwwwwwwwwgggwwwwgg.",
        "b...wwwwwwwwwwwwwwwggg",
        ".....wwwwwwwwwwwwwggdd",
        "......wwwwwwwwwwwg..dd",
        "........wwwwwwwww.....",
        ".........l...l........",
        "........ll..ll........",
    ];
    let wings_up = [
        "....dd...........dd...",
        "....ddg.........ddd...",
        ".....dgg.......ddfd...",
        ".....dgfg.....ddgfd...",
        "......gfgg...ddgfgd...",
        "......ggfgg.dgfggg....",
        ".......gggggggfgg.....",
        "........ggggggggg.....",
        "........gggggggg......",
    ];
    let wings_mid = [
        "......................",
        "......................",
        "..dd..............ddd.",
        "..ddgg..........dddfd.",
        "...dgfggg.....ddgfggd.",
        "....ggffggg.ddgfgggg..",
        "......ggggggggfggggg..",
        ".......ggggggggggg....",
        "........gggggggg......",
    ];
    let mut a = grid_from(24, 20, &body);
    a.paint(1, 1, &wings_up);
    let mut b = grid_from(24, 20, &body);
    b.paint(1, 1, &wings_mid);
    b.shift(0, 0, 24, 16, 0, 1);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn tidejelly() -> Vec<Canvas> {
    let pal = [
        ('j', ramp_a(["#3a4cb8", "#4f8ce8", "#8cc8ff", "#e8fbff"], 0.82)),
        ('s', ramp_a(["#3a3ca0", "#5a6ad8", "#7a9cf0", "#c0e0ff"], 0.88)),
        ('t', da("#7ab8f8", 0.85)),
        ('c', da("#f0a0e0", 0.55)),
        ('e', d("#1a1c2c")),
        ('E', d("#ffffff")),
        ('k', d("#14205a")),
        ('h', d("#ffffff")),
        ('m', d("#14205a")),
    ];
    let base = [
        "................",
        ".....jjjjjj.....",
        "...jjjjjjjjjj...",
        "..jjhhjjjjjjjj..",
        ".jjhjjjjjjjjjjj.",
        ".jjjjjjjjjjjjjj.",
        "jjjjkkjjjjjkkjjj",
        "jjjjjkkjjjkkjjjj",
        "jjjjjEejjjEejjjj",
        "jcjjjeejjjeejjcj",
        "jjjjjjjmmmjjjjjj",
        ".jjjjjjjjjjjjjj.",
        ".sjsjsjsjsjsjsj.",
        "..t..t..t..t..t.",
        "..t...t.t...t...",
        ".t...t...t..t...",
    ];
    let a = grid_from(18, 18, &base);
    let mut b = grid_from(18, 18, &base);
    b.squash(10);
    b.paint(1, 14, &["________________", "________________", "________________"]);
    b.paint(1, 14, &["...t..t..t..t..t", "..t...t...t..t..", "..t..t...t...t.."]);
    let o = Some(with_alpha(hex("#1a1c4c"), 0.95));
    vec![render(&a, &pal, o), render(&b, &pal, o)]
}

fn shellback() -> Vec<Canvas> {
    let pal = [
        ('s', ramp(["#b07a6a", "#ead2a8", "#f8e8c8", "#fffbe8"])),
        ('q', ramp(["#8a3a5c", "#d8688a", "#f096a8", "#ffd0d8"])),
        ('i', f("#3a1a34")),
        ('c', ramp(["#7a1c34", "#c83c3c", "#ec6c44", "#ffb080"])),
        ('C', ramp(["#7a1c34", "#d84838", "#f88850", "#ffd0a0"])),
        ('e', f("#1a1c2c")),
        ('W', d("#ffffff")),
    ];
    let mut g = Grid::new(20, 18);
    let (cx, cy, r) = (13.0f32, 8.5f32, 6.6f32);
    for y in 0..18 {
        for x in 0..20 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r {
                let th = dy.atan2(dx);
                let v = dist / r * 2.4 + th / std::f32::consts::TAU;
                let band = (v.floor() as i32).rem_euclid(2);
                g.set(x, y, if band == 0 { 's' } else { 'q' });
            }
        }
    }
    g.paint(16, 0, &[".ss", "sq."]);
    g.ellipse(9.5, 12.5, 3.5, 3.0, 'i');
    let crab = [
        "....................",
        "CC..................",
        "CCC.C...............",
        ".CCCC..We.We........",
        "..CCC..ee.ee........",
        "...C....c..c........",
        "...c....c..c........",
        "...cc...c..c........",
        "....cc.ccccc........",
        ".....ccccccc........",
        "....cccccccc........",
        "...c.c.c.ccc........",
        "..c..c..c...........",
        ".c..c..c............",
    ];
    let mut a = g.clone();
    a.paint(0, 2, &crab);
    let mut b = g.clone();
    b.paint(0, 2, &crab);
    // frame 2: eyes stretch up, claw snaps shut
    b.paint(0, 2, &["______We_We", "_CC.C..ee.ee", ".CCCC...c..c", "..CCC...c..c"]);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

// ---------------------------------------------------------------------------
// Past era — Kelpwood forest
// ---------------------------------------------------------------------------

fn mossback() -> Vec<Canvas> {
    let pal = [
        ('g', ramp(["#1e3a44", "#336a58", "#4f9a68", "#94d48a"])),
        ('b', ramp(["#8a8a6a", "#c8c890", "#e8e8b8", "#fffbe0"])),
        ('m', ramp(["#38501c", "#6a8a24", "#98b83a", "#d8f070"])),
        ('M', d("#4a6a20")),
        ('r', ramp(["#7a1c3c", "#c83a3a", "#f06a4a", "#ffb08a"])),
        ('w', d("#fff4e0")),
        ('t', ramp(["#a89a8a", "#e8dcc0", "#f8f0e0", "#ffffff"])),
        ('e', d("#1a1c2c")),
        ('y', d("#f8c838")),
        ('k', f("#14262a")),
    ];
    let rows = [
        "...........rrrr.....",
        ".........rrwrrrwr...",
        "........rrrrrrwrrr..",
        "..........rrttrr....",
        "..ggg.......tt......",
        ".gyyyg..m.m.tt.m.m..",
        ".yeeey.mmmmMmmmmmmm.",
        ".gyyygmmmMmmmmmMmmmm",
        "gggggggmmmmmmMmmmmmm",
        "gggggggggmmmmmmmmmgg",
        "kkkkkkkgggmmMmmmgggg",
        ".bbbbbkkggggggggggg.",
        "..bbbbbbbgggggggggg.",
        "...bbbbbbbgggggggg..",
        "..ggg.bbbbgg.ggggggg",
        ".ggggg......ggggggg.",
    ];
    let a = grid_from(22, 18, &rows);
    let mut b = a.clone();
    b.squash(10);
    b.paint(1, 11, &[".bbbbbbkk", ".bbbbbbbbb"]);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn thornling() -> Vec<Canvas> {
    let pal = [
        ('v', ramp(["#263428", "#4a6a32", "#6e9440", "#a8c860"])),
        ('p', ramp(["#6a1430", "#c02c3c", "#ec5a4a", "#ffa08a"])),
        ('P', ramp(["#5a1030", "#a82038", "#d84a44", "#f8907a"])),
        ('c', ramp(["#2a1020", "#3a1a2a", "#5a2a3a", "#7a3a4a"])),
        ('y', d("#fff07a")),
        ('t', d("#e8d8a8")),
        ('l', ramp(["#2a5a3a", "#3e8a44", "#6ab84c", "#b0e070"])),
    ];
    let rows = [
        ".....pp..pp.....",
        "....pppPPppp....",
        "..PPppppppppPP..",
        ".PPppPcccccPppP.",
        ".PpppyccccyppPpp",
        "PpppPcyccycPppP.",
        ".PppccccccccpPp.",
        ".PPppcccccccpPP.",
        "..PPpppPPppppP..",
        "....PP.vv.PP....",
        ".....t.vv.t.....",
        ".t.vvvvvvvvvt...",
        ".vvv.vvvvv..vvt.",
        "vv..t.vvvv...vvl",
        "tv...vvvvvt...ll",
        ".l...vvvvv......",
        ".....vvvvvv.....",
        "....tvv..vvt....",
        "....vv....vv....",
        "...vv.....vvt...",
        "..vvt......vv...",
        ".vvv......vvvv..",
    ];
    let a = grid_from(18, 22, &rows);
    let mut b = a.clone();
    b.shift(0, 0, 18, 10, -1, 1);
    b.shift(0, 11, 18, 16, 0, 1);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn acolyte() -> Vec<Canvas> {
    let pal = [
        ('r', ramp(["#163238", "#2c6a5c", "#4a9a7c", "#8cd0a0"])),
        ('x', ramp(["#10262e", "#22564c", "#387e68", "#6ab48a"])),
        ('f', f("#163238")),
        ('R', f("#0a1218")),
        ('m', ramp(["#8a7c6a", "#c8bca0", "#e8e0c8", "#fffbe8"])),
        ('b', d("#a8b0c0")),
        ('B', d("#5a6070")),
        ('e', d("#0a0c14")),
        ('g', d("#6cf0d0")),
        ('k', ramp(["#5a6478", "#a8b4c8", "#d8e4f0", "#ffffff"])),
        ('h', f("#5a3a2a")),
        ('s', ramp(["#5a7868", "#8aa890", "#b0ccb0", "#d8f0d0"])),
        ('o', ramp(["#6a4a2a", "#a07a40", "#c8a050", "#e8d090"])),
    ];
    let rows = [
        "..........r...",
        ".........rr...",
        "......rrrrr...",
        "....rrrrrrrr..",
        "...rrRRRRrrrr.",
        "..rRRmmmmRrrr.",
        "..rRmbbmmRrrr.",
        "..rRegmegRrrr.",
        ".krRmmmmmRrrr.",
        "k.rRmBmbbRrrrr",
        "k..rRRRRRrrrrr",
        "kk..rrrrrrrrrr",
        ".kk.rrxrrrrrrr",
        "..kxxxxxrrrrrr",
        "..hsxxxxxrrrrr",
        "..h.xxrrrrrrrr",
        "....oooooooooo",
        ".....rrfrrrorr",
        ".....rrfrrrrfr",
        "....rrrfrrrrfrr",
        "....rrfrrrrrfrr",
        "...r.rr.rr.r.r.",
    ];
    let a = grid_from(16, 24, &rows);
    let mut b = a.clone();
    b.squash(14);
    b.paint(1, 21, &["....rrfrrrrrfrr", "..r.rr.rrr.rr.r"]);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn wisp() -> Vec<Canvas> {
    let pal = [
        ('f', ramp_a(["#4a3a8c", "#5a7ad0", "#7ad0e8", "#d0fff8"], 0.72)),
        ('v', ramp_a(["#3a2468", "#6a48b0", "#9a78e0", "#d0b8ff"], 0.62)),
        ('l', da("#a8e0e8", 0.9)),
        ('L', d("#fff07a")),
        ('o', d("#ffffff")),
        ('W', d("#e8fff8")),
        ('e', d("#1a1c2c")),
        ('t', d("#ffffff")),
        ('M', f("#2a1a4c")),
    ];
    let rows = [
        "..................",
        "..L...............",
        ".LoL..............",
        "..L.l.............",
        ".....l...vvv......",
        "......lffffvv.....",
        ".....ffffffffv..vv",
        "....ffWWWfffffffvv",
        "...fffWWefffffffvv",
        "..ttffWeefffffffv.",
        "..MMMtfffffffffvv.",
        "..MMMMffffffffffvv",
        "..tMtMfffffffffv.v",
        "...fffffffffffvv..",
        ".....vvvffff..v...",
        ".......vv.........",
    ];
    let make = |bob: i32, glow: f32| {
        let mut g = grid_from(20, 18, &rows);
        if bob != 0 {
            g.shift(0, 0, 20, 18, 0, bob);
            g.paint(15, 6, &["___", "__vv", "_vvv", "__v_"]);
        }
        let mut cv = render(&g, &pal, Some(with_alpha(hex("#2a1a5c"), 0.75)));
        let (lx, ly) = (3.5f32, 3.5 + bob as f32);
        for y in 0..18 {
            for x in 0..9 {
                let dx = x as f32 + 0.5 - lx;
                let dy = y as f32 + 0.5 - ly;
                let dd = (dx * dx + dy * dy).sqrt();
                if dd > 1.2 && dd < glow && cv.get(x, y)[3] == 0 {
                    let a = (1.0 - dd / glow) * 0.6;
                    cv.set(x, y, with_alpha(hex("#ffd84a"), a));
                }
            }
        }
        cv
    };
    vec![make(0, 3.2), make(-1, 4.2)]
}

// ---------------------------------------------------------------------------
// Past era — Reef caves
// ---------------------------------------------------------------------------

fn reefcrab() -> Vec<Canvas> {
    let pal = [
        ('c', ramp(["#7a1c2c", "#c8402c", "#f07a3a", "#ffc070"])),
        ('C', ramp(["#6a1830", "#d04a2c", "#f88a40", "#ffd890"])),
        ('b', ramp(["#6a6a7a", "#a8a8b0", "#d8d8d0", "#ffffff"])),
        ('t', ramp(["#a87a5a", "#f0d0a0", "#fff0d0", "#ffffff"])),
        ('u', ramp(["#8a4a3a", "#d8885a", "#f0b880", "#fff0c8"])),
        ('e', d("#1a1c2c")),
        ('W', d("#ffffff")),
        ('l', ramp(["#6a1830", "#b83a2c", "#e06a34", "#f8a060"])),
    ];
    let rows = [
        "..............We..We....",
        "...............c...c....",
        "...CCCC........c...c....",
        ".CCCCCCCC...cccccccccc..",
        "tCCCCCCCCCcccbbcccccccc.",
        "tt....CCCCCcbbbcccccbbcc",
        "........CCCcccccccccbbbc",
        "tt....CCCCCccccccccccccc",
        "tCCCCCCCCCcccccbbccccccc",
        ".CCCCCCCCcuuuuuuuuuuuuuc",
        "...CCCC...uuuuuuuuuuuuu.",
        "........l.l.l..l.l.l.l..",
        ".......l..l..l..l..l..l.",
        "......l..l...l...l..l..l",
        "......l..l...l...l..l..l",
        ".....l..l...l.....l..l..",
    ];
    let a = grid_from(26, 20, &rows);
    let mut b = a.clone();
    b.squash(12);
    // claw opens a bit wider
    b.shift(0, 0, 11, 6, 0, -1);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn spineel() -> Vec<Canvas> {
    let pal = [
        ('e', ramp(["#2a1a4c", "#5a3a8c", "#8a5ab8", "#c090e0"])),
        ('b', ramp(["#1a4a5c", "#2c8a8a", "#50c0a8", "#a0f0d0"])),
        ('s', ramp(["#2a6a7a", "#40a0a0", "#70d8c0", "#d0fff0"])),
        ('m', f("#3a0c2c")),
        ('t', d("#ffffff")),
        ('y', d("#ffe050")),
        ('k', d("#1a1c2c")),
        ('p', d("#3a2a6c")),
    ];
    let rows = [
        "....s.s.s.............",
        "...eeeeeess...........",
        "..eepeeeeees..........",
        ".eekyeeepeees.........",
        "eeeeeeeeeeeess........",
        "tttteeeeeeeees........",
        "mmmmtbbbbeeeees.......",
        "mmm....bbbeeeess......",
        "ttt.....bbbeeees...s.s",
        ".tbbt...bbbeeeess.seee",
        "..bbb..bbbeeeeeeseeeee",
        "......bbbeeeepeeeeeeee",
        ".....bbbeeeeebbbbeeeee",
        ".....bbeeeeebbbbbbbeee",
        "......beepeeeeeeeeeee.",
        ".......eeeeeeepeeeee..",
        ".........eeeeeeeee....",
    ];
    let a = grid_from(24, 20, &rows);
    let mut b = a.clone();
    b.shift(0, 0, 12, 9, 0, 1);
    b.shift(0, 9, 5, 12, 0, 1);
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

fn coralgolem() -> Vec<Canvas> {
    let pal = [
        ('s', ramp(["#3a3a5c", "#6a6a8a", "#9a98a8", "#d0ccc0"])),
        ('S', f("#2e2e4a")),
        ('p', ramp(["#8a2c5c", "#d85a8a", "#f89ab0", "#ffd8e0"])),
        ('w', ramp(["#9a90b0", "#d8d8e0", "#f4f0f0", "#ffffff"])),
        ('o', d("#5ef0d8")),
        ('O', d("#e0fff8")),
        ('q', d("#2a8a8a")),
    ];
    let rows = [
        ".........p..p.w.........",
        "........pp.pp.ww..p.....",
        ".........ppp.ww..pp.....",
        ".........ssssss.pp......",
        "........ssssssssp.......",
        "........sOOsOOsss.......",
        "........ssssssSss.......",
        ".....ppp.ssssss..www....",
        "....ppwsssssSsssssww....",
        "...pssssssssSssssssss...",
        "..sssSsssssssssssSssss..",
        "..ssssSsssqqoqqssSssss..",
        ".sssssssssqoOOoqsssssss.",
        ".sswss.sssqoOOoqssss.sss",
        ".sssss.ssssqooqsssp.ssss",
        ".sspss.sssssssssss..ssps",
        "ssssss..sssSssssss.sssss",
        "ssSsss..sspsssSsss.sssss",
        ".ssss...ssssssssss..sss.",
        "........ssss..ssss......",
        ".......ssSss..sssss.....",
        ".......ssss....ssss.....",
        "......sssss....sssSs....",
        "......ssssss..ssssss....",
    ];
    let a = grid_from(26, 28, &rows);
    let mut b = a.clone();
    b.squash(19);
    b.replace_in(0, 0, 26, 28, 'o', 'O');
    vec![render(&a, &pal, out()), render(&b, &pal, out())]
}

// ---------------------------------------------------------------------------
// Bosses
// ---------------------------------------------------------------------------

fn hask() -> Vec<Canvas> {
    let pal = [
        ('r', ramp(["#0c1226", "#1c2c50", "#2c4a70", "#4a7090"])),
        ('f', f("#0c1226")),
        ('t', ramp(["#0c2430", "#1a5050", "#2a8070", "#50b090"])),
        ('g', ramp(["#7a4a1c", "#c8902c", "#f0c850", "#fff0a0"])),
        ('m', ramp(["#7a6c5a", "#b8ac90", "#e0d8c0", "#fffbe8"])),
        ('b', d("#8a90a0")),
        ('e', d("#5ef0d8")),
        ('s', ramp(["#2a1a20", "#5a3a2c", "#8a5a3a", "#b08050"])),
        ('o', ramp(["#1a3a2c", "#2a6a44", "#4a9a5c", "#a0e0a0"])),
        ('h', ramp(["#3a4a4a", "#6a8070", "#90a890", "#c0d8b8"])),
        ('R', f("#06080f")),
    ];
    let rows = [
        "..sss.............",
        ".s...s......t.....",
        "s.....s....ttt....",
        "s.ooo.s...tttt....",
        ".ooooos..ttttttt..",
        ".ooooos.ttttttt...",
        "..ooo.s.tttttttt..",
        "......sttRRRRRttt.",
        "......stRRmmmmRtt.",
        "......sRmmbmmmRttt",
        ".....tsRmemmemRttt",
        ".....tsRmmmbbmRttt",
        ".....tsRRmmmmRtttt",
        "....ttsgRRRRRgtttt",
        "...tttsrggggrrtttt",
        "..ttthhhrrgrrrtttt",
        "..tttshhrrgrrrrttt",
        "..gtrsrrrrgrrrrrtt",
        "...gtsrrrrgrrrrrtg",
        "....gsrrrrgrrrrrg.",
        "....rsrrrrgrrrrrr.",
        "...rrsfrrrgrrrrfr.",
        "...rrsfrrrgrrrrfrr",
        "..rrrsfrrrgrrrrrfr",
        "..gggsgggggggggggg",
        "..r.rsr.rr.rr.r.r.",
    ];
    let a = grid_from(20, 28, &rows);
    let mut b = a.clone();
    b.squash(16);
    // keep the staff rigid
    for y in 1..18 {
        b.set(7, y, a.get(7, y));
    }
    let mut ca = render(&a, &pal, out());
    let mut cb = render(&b, &pal, out());
    for (cv, gl) in [(&mut ca, 0.3f32), (&mut cb, 0.5f32)] {
        for y in 1..10 {
            for x in 0..8 {
                let dx = x as f32 + 0.5 - 4.0;
                let dy = y as f32 + 0.5 - 6.0;
                let dd = (dx * dx + dy * dy).sqrt();
                if dd < 4.0 && cv.get(x, y)[3] == 0 {
                    cv.set(x, y, with_alpha(hex("#6af0a0"), gl * (1.0 - dd / 4.0)));
                }
            }
        }
    }
    vec![ca, cb]
}

fn gorrak_body() -> Vec<Canvas> {
    vec![gorrak_frame(false), gorrak_frame(true)]
}

fn gorrak_pal(alt: bool) -> Vec<(char, P)> {
    vec![
        ('c', ramp(["#0c1a2c", "#173a48", "#25595e", "#3f8278"])),
        ('C', f("#0a1422")),
        ('l', d("#2f6a68")),
        ('m', f("#1a0816")),
        ('n', f("#3a0c24")),
        ('G', ramp(["#5a1a3a", "#8a2c4c", "#b04a5c", "#d07a7a"])),
        ('t', ramp(["#9a9078", "#d8d0b0", "#f4eedc", "#ffffff"])),
        ('E', d(if alt { "#9ffff0" } else { "#5ef0d8" })),
        ('e', d(if alt { "#ffffff" } else { "#d8fff8" })),
        ('h', da(if alt { "#5ef0d8" } else { "#3ab0a0" }, if alt { 0.75 } else { 0.5 })),
        ('p', ramp(["#8a2c5c", "#d85a7a", "#f8909a", "#ffd0c8"])),
        ('P', ramp(["#9a3a2a", "#e0703a", "#f8a850", "#ffe090"])),
        ('b', ramp(["#4a5060", "#8a90a0", "#c0c4c8", "#f0f0f0"])),
        ('k', ramp(["#1a3a2a", "#2c6a3a", "#4a904a", "#8ac060"])),
        ('a', ramp_a(["#0c3050", "#145a78", "#2a8aa0", "#60c0d0"], 0.85)),
        ('w', d("#e8fbff")),
        ('W', d("#c8f4fa")),
    ]
}

fn coral_branch(g: &mut Grid, x: i32, y: i32, h: i32, lean: i32, ch: char) {
    // a thick 2px trunk with two side branches and knobbly tips
    g.line(x, y, x + lean, y - h, ch);
    g.line(x + 1, y, x + 1 + lean, y - h + 1, ch);
    let mx = x + lean / 2;
    let my = y - h / 2;
    g.line(mx, my, mx - 3, my - 3, ch);
    g.line(mx - 3, my - 3, mx - 3, my - 5, ch);
    g.line(mx + 1, my + 2, mx + 4, my - 1, ch);
    g.line(mx + 4, my - 1, mx + 4, my - 3, ch);
    g.set(x + lean - 1, y - h, ch);
    g.set(x + lean + 2, y - h + 1, ch);
}

fn gorrak_frame(alt: bool) -> Canvas {
    let (w, h) = (64usize, 56usize);
    let mut g = Grid::new(w, h);
    // carapace dome
    g.ellipse(32.0, 33.0, 29.0, 24.0, 'c');
    g.ellipse(32.0, 47.0, 31.5, 8.0, 'c');
    // plate seams (concentric arcs over the dome + radial ridges)
    for i in 0..64 {
        let t = std::f32::consts::PI * (1.05 + 0.9 * i as f32 / 63.0);
        let (x, y) = (32.0 + t.cos() * 22.0, 30.0 + t.sin() * 17.0);
        g.set(x.round() as i32, y.round() as i32, 'C');
        let (x, y) = (32.0 + t.cos() * 14.0, 28.0 + t.sin() * 11.0);
        g.set(x.round() as i32, y.round() as i32, 'C');
    }
    for (x0, y0, x1, y1) in [(24, 18, 21, 10), (40, 18, 43, 10), (32, 17, 32, 8), (12, 24, 6, 19), (52, 24, 58, 19)] {
        g.line(x0, y0, x1, y1, 'C');
    }
    // texture
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if g.get(x, y) == 'c' {
                let n = hash2(x, y, 7);
                if n < 0.025 {
                    g.set(x, y, 'C');
                } else if n > 0.975 && y < 30 {
                    g.set(x, y, 'l');
                }
            }
        }
    }
    // brow shelf + eyes
    g.paint(13, 19, &["CCCCCC.......", ".cccccCC.....", ".hEEEEh......", ".EeeEEE......", "..hEEh......."]);
    g.paint(38, 19, &[".......CCCCCC", ".....CCccccc.", "......hEEEEh.", "......EEEeeE.", ".......hEEh.."]);
    g.paint(24, 15, &[".hEh", "hEeE", ".hh."]);
    g.paint(36, 15, &["hEh.", "EeEh", ".hh."]);
    // maw
    let open = if alt { 1.0 } else { 0.0 };
    g.ellipse(32.0, 37.0 + open * 0.5, 18.5, 10.5 + open, 'G');
    g.ellipse(32.0, 37.5 + open * 0.5, 16.0, 8.0 + open, 'm');
    g.ellipse(32.0, 40.0 + open, 9.0, 4.0, 'n');
    let top = 29;
    for i in 0..8 {
        let x = 18 + i * 4;
        let yb = top + if i == 0 || i == 7 { 2 } else { 0 };
        g.paint(x, yb, &["ttt", "ttt", ".t."]);
    }
    for i in 0..6 {
        g.paint(21 + i * 4, top + 4, &[".t.", ".t."]);
    }
    let bot = 42 + open as i32 * 2;
    for i in 0..7 {
        let yb = bot - if i == 0 || i == 6 { 1 } else { 0 };
        g.paint(20 + i * 4, yb, &[".t.", "ttt", "ttt"]);
    }
    // coral growths
    coral_branch(&mut g, 15, 16, 10, -2, 'p');
    coral_branch(&mut g, 24, 11, 8, -1, 'P');
    coral_branch(&mut g, 46, 15, 10, 2, 'p');
    coral_branch(&mut g, 39, 10, 7, 1, 'P');
    g.ellipse(31.5, 9.0, 3.0, 2.5, 'p');
    g.paint(29, 6, &[".p.p", "pp.pp"]);
    // barnacles
    for (x, y) in [(9, 29), (52, 30), (20, 12), (43, 12), (7, 39), (56, 40), (31, 22)] {
        g.paint(x, y, &[".b.", "bbb"]);
    }
    // kelp
    let kelp = |g: &mut Grid, x: i32, y: i32, len: i32, seed: f32| {
        for i in 0..len {
            let off = ((i as f32 * 0.7 + seed).sin() * 1.3).round() as i32;
            g.set(x + off, y + i, 'k');
            g.set(x + off + 1, y + i, 'k');
        }
    };
    let sway = if alt { 0.6 } else { 0.0 };
    kelp(&mut g, 13, 36, 12, 1.0 + sway);
    kelp(&mut g, 49, 36, 12, 4.0 + sway);
    kelp(&mut g, 4, 28, 18, 2.0 + sway);
    kelp(&mut g, 58, 28, 18, 3.0 + sway);
    kelp(&mut g, 20, 25, 6, 5.0 + sway);
    // water + foam
    for y in 46..h as i32 {
        for x in 0..w as i32 {
            let wave = ((x as f32 * 0.4 + if alt { 1.5 } else { 0.0 }).sin() * 1.2).round() as i32;
            if y >= 50 + wave {
                g.set(x, y, 'a');
            } else if y >= 48 + wave && g.get(x, y) != ' ' {
                g.set(x, y, if hash2(x, y, 11) < 0.5 { 'w' } else { 'W' });
            }
        }
    }
    for y in 50..h as i32 {
        for x in 0..w as i32 {
            if g.get(x, y) == 'a' && hash2(x / 2, y, if alt { 5 } else { 3 }) < 0.05 {
                g.set(x, y, 'W');
            }
        }
    }
    let mut cv = render(&g, &gorrak_pal(alt), None);
    let mut o = Canvas::new(w, h);
    o.blit(&cv, 0, 0);
    o.outline(hex(OUTLINE));
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let p = o.get(x, y);
            if y < 50 && cv.get(x, y)[3] == 0 && p[3] > 0 {
                cv.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
            }
        }
    }
    // water fades out toward the bottom
    for y in 51..h as i32 {
        let k = 1.0 - (y - 50) as f32 / 7.0;
        for x in 0..w as i32 {
            let p = cv.get(x, y);
            if p[3] > 0 {
                cv.px[(y as usize) * w + x as usize][3] = (p[3] as f32 * k) as u8;
            }
        }
    }
    cv
}

fn gorrak_claw() -> Vec<Canvas> {
    let pal = gorrak_pal(false);
    let rows = [
        "..............cccc........",
        "..........cccccccccc......",
        "......ccccccccccccccc.....",
        "...ccccccccccccccccccc.p..",
        ".tcccccccccCCcccccccccpPp.",
        "tt..ccc....cCccccbcccccp..",
        "t...........cCccbbbcccc...",
        "............ccCccccccccc..",
        "t...........cccccccccccc..",
        "tt.........ccccccccbcccc..",
        ".tccccc..ccccccccccccccc..",
        "...cccccccccccccccccccc...",
        ".....cccccccccccccccccc...",
        "..........CCCCCCCCCC......",
        "...........ccccccccc......",
        "...........cccccbcccc.....",
        "...........ccccbbbccc.....",
        "..........ccccccccccc.....",
        "..........cccccccccccc....",
        ".........ccccccccccccc....",
        ".........ccccccccccccc....",
    ];
    let make = |open: bool| {
        let mut g = grid_from(28, 24, &rows);
        if open {
            g.shift(0, 0, 13, 8, 0, -1);
        }
        for y in 17..24 {
            for x in 0..28 {
                let wave = ((x as f32 * 0.6 + if open { 1.2 } else { 0.0 }).sin() * 0.8).round() as i32;
                if y >= 21 + wave {
                    g.set(x, y, 'a');
                } else if y >= 20 + wave && g.get(x, y) != ' ' {
                    g.set(x, y, if hash2(x, y, 9) < 0.5 { 'w' } else { 'W' });
                }
            }
        }
        let mut cv = render(&g, &pal, None);
        let mut o = Canvas::new(28, 24);
        o.blit(&cv, 0, 0);
        o.outline(hex(OUTLINE));
        for y in 0..21 {
            for x in 0..28 {
                let p = o.get(x, y);
                if cv.get(x, y)[3] == 0 && p[3] > 0 {
                    cv.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                }
            }
        }
        for y in 22..24 {
            for x in 0..28 {
                let p = cv.get(x, y);
                if p[3] > 0 {
                    cv.px[y as usize * 28 + x as usize][3] = (p[3] as f32 * if y == 22 { 0.7 } else { 0.4 }) as u8;
                }
            }
        }
        cv
    };
    vec![make(false), make(true)]
}

// ---------------------------------------------------------------------------
// Sculpting helpers (volumetric form shading) and glow post-processing
// ---------------------------------------------------------------------------

/// Lightness of a surface normal (nx, ny in -1..1) lit from the upper left.
fn shade_n(nx: f32, ny: f32) -> f32 {
    let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
    let (lx, ly, lz) = (-0.5f32, -0.62f32, 0.6f32);
    let ll = (lx * lx + ly * ly + lz * lz).sqrt();
    let d = (nx * lx + ny * ly + nz * lz) / ll;
    (d * 0.7 + 0.32).clamp(0.0, 1.0)
}

impl Grid {
    /// Shaded ellipsoid.
    fn blob(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ch: char) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.setl(x, y, ch, shade_n(dx * 0.92, dy * 0.92));
                }
            }
        }
    }
    /// Shaded ellipsoid with quantised normals: a cut-gem / chipped-glass look.
    fn gem(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ch: char, k: i32, rot: f32) {
        let tau = std::f32::consts::TAU;
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let r = (dx * dx + dy * dy).sqrt();
                if r <= 1.0 {
                    let a = dy.atan2(dx) - rot;
                    let sec = (a / (tau / k as f32)).round() * (tau / k as f32) + rot;
                    let rq = if r < 0.35 { 0.0 } else if r < 0.75 { 0.55 } else { 0.85 };
                    self.setl(x, y, ch, shade_n(sec.cos() * rq, sec.sin() * rq));
                }
            }
        }
    }
    /// Tapered, shaded capsule from (x0,y0) radius r0 to (x1,y1) radius r1.
    fn capsule(&mut self, x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32, ch: char) {
        let (vx, vy) = (x1 - x0, y1 - y0);
        let len2 = (vx * vx + vy * vy).max(1e-4);
        let rm = r0.max(r1);
        for y in (y0.min(y1) - rm).floor() as i32..=(y0.max(y1) + rm).ceil() as i32 {
            for x in (x0.min(x1) - rm).floor() as i32..=(x0.max(x1) + rm).ceil() as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - x0) * vx + (py - y0) * vy) / len2).clamp(0.0, 1.0);
                let (qx, qy) = (x0 + vx * t, y0 + vy * t);
                let r = r0 + (r1 - r0) * t;
                let (dx, dy) = ((px - qx) / r, (py - qy) / r);
                if dx * dx + dy * dy <= 1.0 {
                    self.setl(x, y, ch, shade_n(dx * 0.9, dy * 0.9));
                }
            }
        }
    }
    /// Chain of capsules through (x, y, r) points.
    fn chain(&mut self, pts: &[(f32, f32, f32)], ch: char) {
        for w in pts.windows(2) {
            self.capsule(w[0].0, w[0].1, w[0].2, w[1].0, w[1].1, w[1].2, ch);
        }
    }
    /// Filled polygon with a flat lightness (a facet).
    fn poly(&mut self, pts: &[(f32, f32)], ch: char, l: f32) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in pts {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        for y in y0.floor() as i32..=y1.ceil() as i32 {
            for x in x0.floor() as i32..=x1.ceil() as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let n = pts.len();
                let mut j = n - 1;
                for i in 0..n {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                if inside {
                    self.setl(x, y, ch, l);
                }
            }
        }
    }
    /// Apply a gamma curve to the form lightness of a material (glassy / high-contrast looks).
    fn curve(&mut self, ch: char, gamma: f32, add: f32) {
        for i in 0..self.c.len() {
            if self.c[i] == ch && !self.l[i].is_nan() {
                self.l[i] = self.l[i].clamp(0.0, 1.0).powf(gamma) + add;
            }
        }
    }
    /// Filled polygon whose lightness comes from a function of position.
    fn poly_l(&mut self, pts: &[(f32, f32)], ch: char, lf: &dyn Fn(f32, f32) -> f32) {
        let mut tmp = Grid::new(self.w as usize, self.h as usize);
        tmp.poly(pts, ch, 0.0);
        for y in 0..self.h {
            for x in 0..self.w {
                if tmp.get(x, y) == ch {
                    self.setl(x, y, ch, lf(x as f32 + 0.5, y as f32 + 0.5));
                }
            }
        }
    }
    /// Glowing ellipse: lightness falls from `inner` at the centre to `outer` at the rim.
    fn radial(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ch: char, inner: f32, outer: f32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let r = (dx * dx + dy * dy).sqrt();
                if r <= 1.0 {
                    self.setl(x, y, ch, inner + (outer - inner) * r);
                }
            }
        }
    }
    /// Replace material `from` with `to` where hash noise < p (texture speckles), keeping form.
    fn speckle(&mut self, from: char, to: char, p: f32, seed: u32) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y) == from && hash2(x, y, seed) < p {
                    let l = self.getl(x, y);
                    self.setl(x, y, to, l);
                }
            }
        }
    }
    /// Recolour cells of material `from` to `to` inside an ellipse, keeping form.
    fn retint(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, from: char, to: char) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 && self.get(x, y) == from {
                    let l = self.getl(x, y);
                    self.setl(x, y, to, l);
                }
            }
        }
    }
    /// Draw a line of `ch` only over already-filled cells (cracks, seams).
    fn crack(&mut self, pts: &[(i32, i32)], ch: char) {
        for w in pts.windows(2) {
            let mut tmp = Grid::new(self.w as usize, self.h as usize);
            tmp.line(w[0].0, w[0].1, w[1].0, w[1].1, ch);
            for y in 0..self.h {
                for x in 0..self.w {
                    if tmp.get(x, y) == ch && self.get(x, y) != ' ' {
                        self.set(x, y, ch);
                    }
                }
            }
        }
    }
}

/// Soft glow into transparent pixels around (cx,cy), quantised into SNES-like bands.
fn halo(cv: &mut Canvas, cx: f32, cy: f32, r: f32, col: Color, a: f32) {
    for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
        for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt() / r;
            if d < 1.0 && cv.get(x, y)[3] == 0 {
                let k = ((1.0 - d) * 3.0).ceil() / 3.0;
                cv.set(x, y, with_alpha(col, a * k));
            }
        }
    }
}

/// Coloured light cast onto opaque pixels (e.g. ember glow on a body), quantised.
fn cast(cv: &mut Canvas, cx: f32, cy: f32, r: f32, col: Color, s: f32) {
    for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
        for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt() / r;
            let p = cv.get(x, y);
            if d < 1.0 && p[3] > 0 {
                let k = ((1.0 - d) * 3.0).ceil() / 3.0 * s;
                let c = Color::from_rgba(p[0], p[1], p[2], p[3]);
                let m = Color::new(
                    (c.r + col.r * k).min(1.0),
                    (c.g + col.g * k).min(1.0),
                    (c.b + col.b * k).min(1.0),
                    c.a,
                );
                cv.px[(y as usize) * cv.w + x as usize] = [(m.r * 255.0) as u8, (m.g * 255.0) as u8, (m.b * 255.0) as u8, p[3]];
            }
        }
    }
}

/// Unoutlined particle pixel (spark, star, snowflake).
fn dot(cv: &mut Canvas, x: i32, y: i32, c: &str) {
    cv.set(x, y, hex(c));
}

/// Four-point twinkle star.
fn twinkle(cv: &mut Canvas, x: i32, y: i32, core: &str, arm: &str, big: bool) {
    cv.set(x, y, hex(core));
    let a = hex(arm);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        cv.set(x + dx, y + dy, a);
    }
    if big {
        let a2 = with_alpha(a, 0.5);
        for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
            cv.set(x + dx, y + dy, a2);
        }
    }
}

/// Fade the alpha of rows from y0 (full) to y1 (gone) — for bodies rising out of lava / water / void.
fn fade_rows(cv: &mut Canvas, y0: i32, y1: i32) {
    for y in y0.max(0)..(cv.h as i32) {
        let k = if y >= y1 { 0.0 } else { 1.0 - (y - y0) as f32 / (y1 - y0) as f32 };
        let k = (k * 4.0).ceil() / 4.0;
        for x in 0..cv.w as i32 {
            let i = y as usize * cv.w + x as usize;
            cv.px[i][3] = (cv.px[i][3] as f32 * k) as u8;
        }
    }
}

// ---------------------------------------------------------------------------
// Chapter 2 — Age of Embers (volcanic): obsidian, ember glow, ash
// ---------------------------------------------------------------------------

fn ember_pal(alt: bool) -> Vec<(char, P)> {
    vec![
        ('a', r5(["#1f1826", "#352c3a", "#544a56", "#7c7278", "#aaa09c"])),
        ('A', r5(["#120c18", "#1f1826", "#2e2634", "#40364a", "#544a5c"])),
        ('o', r5(["#07050c", "#110d1e", "#1d1832", "#2f2850", "#8c7ccc"])),
        ('O', r5(["#07050c", "#110d1e", "#1d1832", "#2f2850", "#8c7ccc"])),
        ('k', r5(["#140810", "#260e16", "#3e161a", "#5e241e", "#8e4026"])),
        ('K', r5(["#140810", "#260e16", "#3e161a", "#5e241e", "#8e4026"])),
        ('L', r5(["#6a0e0c", "#b8300c", "#f06a14", "#ffb53a", "#fff3a8"])),
        ('f', r5(["#8a1a0a", "#d8400e", "#ff8a1c", "#ffd04a", "#fffbd0"])),
        ('c', d(if alt { "#ffb040" } else { "#ff7a1c" })),
        ('C', d(if alt { "#fff0a0" } else { "#ffd060" })),
        ('y', d(if alt { "#fffbe0" } else { "#ffe27a" })),
        ('e', d("#120a10")),
        ('t', r5(["#6a5a5a", "#a89488", "#d8c8b0", "#f4ead4", "#fffaf0"])),
        ('b', r5(["#3a1e10", "#6e3e18", "#a8702c", "#dca850", "#fff0a8"])),
        ('v', r5(["#1e1428", "#362645", "#54406a", "#7a6490", "#a898b8"])),
        ('V', d(if alt { "#e8d0ff" } else { "#c8a0ff" })),
        ('i', r5(["#14121c", "#2a2834", "#46444e", "#6e6c74", "#a4a2a8"])),
        ('l', r5(["#24120e", "#432318", "#6a3a22", "#94562e", "#c07c44"])),
        ('s', r5(["#2e0e1a", "#5a1a20", "#8e2e26", "#c24e30", "#ec8a4a"])),
        ('m', r5(["#1c0a14", "#3a1220", "#64202a", "#963428", "#c8562e"])),
        ('w', r5(["#140a14", "#2c1018", "#4a1c1c", "#742c20", "#a84a2a"])),
        ('W', r5(["#2a1014", "#4a1c1c", "#74302a", "#a85036", "#d88050"])),
        ('g', r5(["#5a1408", "#a8340c", "#e86a18", "#ffa83a", "#ffe890"])),
    ]
}

fn out_warm() -> Option<Color> {
    Some(hex("#22080e"))
}

fn cinderling() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(22, 26);
        // flame tongues rising from the body
        let tips: [(f32, f32); 4] = if a {
            [(5.0, 4.0), (11.0, 1.5), (16.0, 3.0), (19.0, 8.0)]
        } else {
            [(6.5, 3.0), (12.5, 1.5), (17.5, 4.0), (19.5, 10.0)]
        };
        g.capsule(8.0, 12.0, 3.2, tips[0].0, tips[0].1, 0.6, 'f');
        g.capsule(11.5, 11.0, 3.8, tips[1].0, tips[1].1, 0.6, 'f');
        g.capsule(14.5, 12.0, 3.0, tips[2].0, tips[2].1, 0.6, 'f');
        g.capsule(15.0, 14.0, 2.5, tips[3].0, tips[3].1, 0.5, 'f');
        // body: a teardrop of fire
        g.radial(11.0, 15.0, 7.0, 6.5, 'L', 1.0, 0.35);
        g.capsule(11.0, 18.0, 4.5, if a { 12.5 } else { 11.0 }, 24.0, 0.6, 'L');
        g.radial(11.0, 15.5, 5.5, 5.0, 'L', 1.05, 0.55);
        // coal core with a face
        g.blob(9.5, 15.5, 4.2, 3.6, 'k');
        g.paint(6, 14, &["yy.yy", "yy.yy"]);
        g.paint(8, 17, &[if a { ".cC." } else { ".cc." }]);
        let mut cv = render(&g, &ember_pal(a), out_warm());
        halo(&mut cv, 11.0, 13.0, 11.0, hex("#ff7a1c"), 0.28);
        let sp: [(i32, i32, &str); 4] = if a {
            [(3, 9, "#ffd060"), (19, 2, "#ff8a20"), (2, 18, "#ffb040"), (20, 16, "#fff0a0")]
        } else {
            [(2, 7, "#ff8a20"), (20, 5, "#ffd060"), (3, 20, "#fff0a0"), (19, 19, "#ffb040")]
        };
        for (x, y, c) in sp {
            dot(&mut cv, x, y, c);
        }
        cv
    };
    vec![make(0), make(1)]
}

fn ashhound() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(38, 28);
        let by = if a { 1.0 } else { 0.0 }; // breathing: chest/head dip
        // far legs (darker)
        g.chain(&[(16.0, 16.0, 2.0), (17.0, 21.0, 1.5), (16.5, 25.5, 1.3)], 'A');
        g.chain(&[(28.0, 15.0, 2.6), (26.5, 19.5, 1.6), (29.0, 22.5, 1.2), (28.5, 25.5, 1.2)], 'A');
        // tail
        let tt = if a { (36.0, 9.0) } else { (36.0, 7.0) };
        g.chain(&[(29.5, 12.0, 1.6), (33.0, 10.0, 1.2), (tt.0, tt.1, 0.7)], 'a');
        // body
        g.capsule(15.0, 13.0 + by, 5.0, 28.0, 12.5, 3.6, 'a');
        g.blob(14.5, 15.0 + by, 5.2, 5.0, 'a');
        g.blob(28.0, 14.0, 3.8, 3.8, 'a');
        // near legs
        g.chain(&[(13.0, 17.0 + by, 2.4), (11.5, 21.5, 1.6), (11.5, 25.5, 1.4)], 'a');
        g.paint(9, 25, &["aaaa"]);
        g.chain(&[(29.0, 15.0, 3.0), (27.5, 19.5, 1.8), (30.5, 22.5, 1.3), (30.0, 25.5, 1.3)], 'a');
        g.paint(28, 25, &["aaaa"]);
        g.paint(14, 25, &["AAA"]);
        g.paint(26, 25, &["AAA"]);
        // neck + head
        g.capsule(13.0, 12.0 + by, 3.8, 9.0, 8.5 + by, 3.2, 'a');
        g.blob(8.0, 8.0 + by, 4.2, 3.6, 'a');
        g.capsule(6.0, 9.0 + by, 2.6, 2.0, 10.5 + by, 1.6, 'a');
        // ears swept back
        g.capsule(9.0, 6.0 + by, 1.6, 13.0, 1.5 + by, 0.5, 'a');
        g.capsule(10.5, 6.5 + by, 1.3, 14.5, 3.0 + by, 0.4, 'A');
        let byi = by as i32;
        // eye, mouth glow, nose
        g.paint(6, 7 + byi, &["yC"]);
        g.paint(1, 11 + byi, &["cccc"]);
        g.paint(1, 9 + byi, &["e"]);
        // ember cracks over ribs, shoulder, haunch
        g.crack(&[(17, 9 + byi), (18, 13 + byi), (17, 17 + byi)], 'c');
        g.crack(&[(20, 9), (21, 12), (20, 15)], 'c');
        g.crack(&[(23, 9), (24, 12)], 'c');
        g.crack(&[(12, 10 + byi), (14, 13 + byi)], 'C');
        g.crack(&[(27, 11), (29, 14), (28, 17)], 'c');
        g.crack(&[(10, 19), (11, 22)], 'c');
        g.set(tt.0 as i32 - 1, tt.1 as i32, 'C');
        g.set(tt.0 as i32 - 1, tt.1 as i32 + 1, 'c');
        g.speckle('a', 'A', 0.04, 31);
        let mut cv = render(&g, &ember_pal(a), out());
        halo(&mut cv, 3.0, 12.0 + by, 4.0, hex("#ff7a1c"), 0.35);
        halo(&mut cv, tt.0 - 0.5, tt.1, 3.0, hex("#ff7a1c"), 0.4);
        cv
    };
    vec![make(0), make(1)]
}

fn magmaslug() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(36, 22);
        // glowing underbody
        g.radial(19.0, 15.0, 15.0, 4.6, 'L', 0.95, 0.45);
        g.capsule(5.0, 15.0, 4.0, 33.0, 17.0, 1.5, 'L');
        // eyestalks
        let sw = if a { 1.0 } else { 0.0 };
        g.capsule(6.0, 11.0, 1.2, 2.5 - sw, 4.5, 0.8, 'k');
        g.capsule(8.5, 10.5, 1.2, 8.0 - sw, 3.0, 0.8, 'K');
        g.radial(2.5 - sw, 4.0, 1.8, 1.8, 'L', 1.1, 0.6);
        g.radial(8.0 - sw, 2.5, 1.8, 1.8, 'L', 1.1, 0.6);
        // head crust
        g.blob(7.0, 13.0, 4.8, 4.0, 'k');
        // crusted back plates (alternating chars so seams read)
        for i in 0..6 {
            let x = 11.0 + i as f32 * 4.2;
            let lift = if (i % 2 == 0) == a { 1.0 } else { 0.0 };
            let ry = 4.2 - i as f32 * 0.35;
            g.blob(x, 12.0 - lift + i as f32 * 0.4, 3.0, ry, if i % 2 == 0 { 'K' } else { 'k' });
        }
        // glowing seams between plates
        for i in 0..5 {
            let x = 13 + (i as f32 * 4.2) as i32;
            g.crack(&[(x, 9 + i / 2), (x, 14 + i / 3)], 'c');
        }
        g.paint(3, 13, &["ccc"]);
        g.paint(2, 14, &["e.C"]);
        // drips
        for x in [10, 17, 24] {
            g.set(x + if a { 1 } else { 0 }, 20, 'L');
        }
        g.speckle('k', 'c', 0.02, 77);
        let mut cv = render(&g, &ember_pal(a), out_warm());
        halo(&mut cv, 19.0, 19.0, 9.0, hex("#ff6a14"), 0.3);
        halo(&mut cv, 2.5 - sw, 4.0, 3.5, hex("#ffb040"), 0.4);
        halo(&mut cv, 8.0 - sw, 2.5, 3.5, hex("#ffb040"), 0.4);
        cv
    };
    vec![make(0), make(1)]
}

fn obsidian_golem() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(44, 48);
        let b = if a { 1.0 } else { 0.0 };
        // far arm
        g.gem(36.0, 18.0 + b, 5.0, 5.5, 'O', 6, 0.3);
        g.chain(&[(37.0, 21.0 + b, 4.0), (38.5, 30.0 + b, 3.6)], 'O');
        g.gem(38.0, 34.0 + b, 4.8, 4.5, 'O', 5, 0.2);
        // legs
        g.gem(17.0, 39.0, 5.0, 6.5, 'O', 5, 0.5);
        g.gem(27.5, 39.0, 5.0, 6.5, 'o', 5, 0.1);
        g.poly(&[(11.0, 44.0), (22.0, 44.0), (21.0, 46.0), (11.0, 46.0)], 'o', 0.3);
        g.poly(&[(23.0, 44.0), (33.0, 44.0), (33.0, 46.0), (24.0, 46.0)], 'O', 0.2);
        // torso: faceted black glass
        g.gem(22.0, 23.0 + b, 13.0, 12.0, 'o', 7, 0.25);
        g.gem(22.0, 32.0 + b, 9.0, 5.0, 'O', 5, 0.0);
        // head sunk between the shoulders
        g.gem(17.0, 10.5 + b, 5.5, 5.0, 'O', 6, 0.6);
        g.poly(&[(12.0, 7.0 + b), (17.0, 4.0 + b), (19.0, 7.0 + b)], 'o', 0.85);
        // shoulders
        g.gem(10.0, 15.0 + b, 6.5, 6.0, 'O', 6, 0.0);
        g.gem(31.0, 13.0 + b, 6.0, 5.5, 'O', 6, 0.4);
        g.poly(&[(5.0, 11.0 + b), (8.0, 4.0 + b), (11.0, 10.0 + b)], 'o', 0.9);
        g.poly(&[(29.0, 9.0 + b), (33.0, 3.0 + b), (35.0, 10.0 + b)], 'o', 0.7);
        // near arm: huge forearm and fist
        g.chain(&[(8.0, 19.0 + b, 4.5), (6.0, 29.0 + b, 4.2)], 'o');
        g.gem(6.5, 35.0 + b, 6.0, 5.5, 'O', 6, 0.1);
        g.paint(1, 33 + b as i32, &["e", "e", "e"]);
        let bi = b as i32;
        // eyes + core
        g.paint(13, 10 + bi, &[if a { "CyC" } else { "cyc" }]);
        g.radial(22.0, 22.0 + b, 3.6, 4.0, 'L', 1.1, 0.4);
        g.crack(&[(22, 18 + bi), (25, 13 + bi), (28, 11 + bi)], 'c');
        g.crack(&[(19, 24 + bi), (14, 28 + bi)], 'c');
        g.crack(&[(25, 25 + bi), (29, 31 + bi), (28, 35 + bi)], 'c');
        g.crack(&[(20, 19 + bi), (16, 17 + bi)], 'C');
        g.crack(&[(7, 24 + bi), (6, 28 + bi)], 'c');
        g.crack(&[(17, 37), (18, 41)], 'c');
        g.crack(&[(38, 25 + bi), (37, 29 + bi)], 'c');
        g.curve('o', 2.0, 0.0);
        g.curve('O', 2.0, 0.0);
        let mut cv = render(&g, &ember_pal(a), out());
        cast(&mut cv, 22.0, 22.0 + b, 9.0, hex("#ff5010"), 0.35);
        halo(&mut cv, 14.0, 10.5 + b, 3.0, hex("#ff9a30"), 0.3);
        cv
    };
    vec![make(0), make(1)]
}

fn forge_imp() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(30, 30);
        let b = if a { 1.0 } else { 0.0 };
        let bi = b as i32;
        // tail with spade
        g.chain(&[(21.0, 21.0, 1.3), (25.0, 19.0, 1.0), (26.5, 14.0 - b, 0.8)], 's');
        g.poly(&[(24.5, 13.0 - b), (26.5, 9.5 - b), (28.5, 13.0 - b), (26.5, 14.5 - b)], 's', 0.6);
        // legs
        g.chain(&[(15.0, 22.0, 2.0), (13.5, 25.0, 1.4), (14.0, 27.5, 1.3)], 's');
        g.chain(&[(19.5, 22.0, 2.0), (20.0, 25.0, 1.4), (20.5, 27.5, 1.3)], 's');
        g.paint(11, 27, &["sss", "n.n"]);
        g.paint(19, 27, &["sss", ".n.n"]);
        // pot belly + apron
        g.blob(17.0, 18.5 + b * 0.5, 5.5, 5.2, 's');
        g.poly(&[(12.0, 15.5 + b), (18.0, 14.5 + b), (19.0, 23.5), (12.5, 23.5)], 'l', 0.55);
        g.crack(&[(13, 19 + bi), (18, 19 + bi)], 'b');
        // far arm
        g.chain(&[(20.0, 15.0 + b, 1.6), (22.5, 18.5 + b, 1.3)], 'm');
        // head
        g.blob(15.0, 9.0 + b, 5.8, 5.0, 's');
        g.capsule(11.0, 10.5 + b, 2.6, 8.5, 12.0 + b, 1.6, 's');
        // ears
        g.capsule(17.5, 7.0 + b, 2.0, 25.0, 3.5 + b, 0.5, 's');
        g.capsule(11.0, 6.5 + b, 1.8, 5.5, 2.0 + b, 0.5, 's');
        // horns
        g.capsule(13.0, 4.5 + b, 1.1, 12.5, 1.0 + b, 0.4, 't');
        g.capsule(17.0, 4.5 + b, 1.1, 18.5, 1.0 + b, 0.4, 't');
        g.paint(11, 7 + bi, &["yy.y"]);
        g.paint(11, 8 + bi, &["ee"]);
        g.paint(9, 12 + bi, &["ettte", ".eee"]);
        // near arm + tongs reaching forward-down with a hot ingot
        g.chain(&[(13.0, 15.0 + b, 1.8), (9.5, 17.5 + b, 1.4)], 's');
        g.paint(7, 16 + bi, &["sss", "ss"]);
        let ty = if a { 1 } else { 0 };
        g.line(8, 17 + ty, 2, 21 + ty, 'i');
        g.line(9, 18 + ty, 3, 22 + ty, 'i');
        g.line(8, 18 + ty, 4, 23 + ty, 'i');
        g.radial(2.5, 23.5 + ty as f32, 2.6, 2.0, 'g', 1.05, 0.45);
        let mut cv = render(&g, &ember_pal(a), out());
        cast(&mut cv, 3.0, 23.0 + ty as f32, 9.0, hex("#ff7020"), 0.25);
        halo(&mut cv, 2.5, 23.5 + ty as f32, 5.0, hex("#ffa030"), 0.35);
        let (sx, sy) = if a { (6, 25) } else { (1, 19) };
        dot(&mut cv, sx, sy + ty, "#ffd060");
        cv
    };
    vec![make(0), make(1)]
}

fn scorchwing() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(38, 32);
        // membrane glows hotter toward its edges
        let hot = |cx: f32, cy: f32| move |x: f32, y: f32| ((x - cx).hypot(y - cy) / 11.0).min(1.0) * 0.75 + 0.05;
        let tw = if a { 1.0 } else { -1.0 };
        // far wing
        if a {
            g.poly_l(&[(20.0, 16.0), (25.0, 22.0), (32.0, 27.0), (29.0, 23.5), (28.0, 21.0), (25.0, 18.5), (24.0, 16.0)], 'm', &|_, _| 0.12);
        } else {
            g.poly_l(&[(19.0, 14.0), (22.0, 5.0), (31.0, 1.0), (29.0, 5.0), (28.0, 8.0), (25.0, 9.0), (24.0, 13.0)], 'm', &|_, _| 0.15);
        }
        // flame tail
        g.chain(&[(23.0, 17.0, 2.4), (28.0, 18.5 + tw, 1.9), (32.0, 17.5, 1.3), (36.5, 18.5 - tw, 0.5)], 'f');
        g.chain(&[(24.0, 18.0, 1.4), (29.0, 21.5, 1.0), (33.0, 23.0 + tw, 0.5)], 'f');
        // body + head
        g.capsule(13.0, 16.0, 4.0, 23.0, 17.0, 3.2, 'w');
        g.blob(10.0, 14.0, 4.0, 3.6, 'w');
        g.capsule(7.0, 14.5, 2.0, 1.5, 16.0, 0.5, 'b');
        g.set(2, 16, 'b');
        // flame crest
        g.capsule(11.0, 11.0, 1.5, 16.5, 7.0 + tw * 0.5, 0.5, 'f');
        g.capsule(12.5, 11.5, 1.2, 18.0, 10.0, 0.4, 'f');
        g.paint(8, 13, &["yC"]);
        g.radial(14.0, 18.0, 3.0, 2.0, 'g', 0.9, 0.4);
        // talons
        g.paint(17, 20, &["b.b", "b.b"]);
        // near wing
        if a {
            let pts = [(15.0, 15.0), (10.0, 20.0), (3.0, 28.0), (7.0, 27.0), (9.0, 29.0), (12.0, 26.0), (15.0, 30.0), (17.0, 26.0), (20.0, 27.0), (21.0, 17.0)];
            g.poly_l(&pts, 'm', &hot(16.0, 16.0));
            g.line(16, 16, 10, 20, 'W');
            g.line(10, 20, 3, 28, 'W');
            g.line(10, 20, 9, 28, 'W');
            g.line(12, 19, 15, 29, 'W');
            for (x, y) in [(3, 29), (9, 30), (15, 31), (20, 28)] {
                g.set(x, y, 'f');
            }
        } else {
            let pts = [(14.0, 14.0), (9.0, 6.0), (1.0, 1.0), (5.0, 6.0), (6.0, 9.0), (9.0, 9.5), (10.0, 12.0), (13.0, 11.5), (21.0, 15.0)];
            g.poly_l(&pts, 'm', &hot(17.0, 15.0));
            let pts2 = [(15.0, 14.0), (13.0, 5.0), (11.0, 0.0), (15.5, 3.0), (18.0, 2.0), (18.5, 6.0), (21.0, 8.0), (21.0, 15.0)];
            g.poly_l(&pts2, 'm', &hot(18.0, 15.0));
            g.line(15, 14, 9, 6, 'W');
            g.line(9, 6, 1, 1, 'W');
            g.line(10, 7, 5, 6, 'W');
            g.line(15, 13, 11, 0, 'W');
            g.line(17, 13, 18, 2, 'W');
            for (x, y) in [(5, 7), (6, 10), (10, 13), (15, 2), (21, 7)] {
                g.set(x, y, 'f');
            }
        }
        g.crack(&[(19, 15), (22, 18)], 'c');
        let mut cv = render(&g, &ember_pal(a), out_warm());
        halo(&mut cv, 31.0, 19.0, 8.0, hex("#ff6a14"), 0.25);
        for (x, y) in if a { [(35, 13), (31, 28), (1, 24)] } else { [(36, 24), (30, 12), (3, 12)] } {
            dot(&mut cv, x, y, "#ffc040");
        }
        cv
    };
    vec![make(0), make(1)]
}

fn cinderjaw() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(52, 44);
        let b = if a { 1.0 } else { 0.0 };
        let bi = b as i32;
        let gy = 42.0; // ground line
        // far legs
        g.chain(&[(22.0, 27.0 + b, 3.0), (23.0, 34.0, 2.4), (23.5, gy - 1.0, 2.0)], 'A');
        g.chain(&[(42.0, 24.0, 3.4), (40.0, 31.0, 2.4), (43.0, 36.0, 1.8), (42.5, gy - 1.0, 1.8)], 'A');
        // tail: a smouldering ash plume
        let tt = if a { (50.0, 12.0) } else { (50.0, 10.0) };
        g.chain(&[(43.0, 17.0, 2.6), (47.0, 14.0, 2.2), (tt.0, tt.1, 1.0)], 'a');
        // body
        g.capsule(20.0, 18.0 + b, 9.5, 40.0, 20.0, 6.5, 'a');
        g.blob(19.0, 24.0 + b, 9.0, 8.5, 'a');
        g.blob(40.0, 22.0, 6.5, 6.5, 'a');
        // obsidian mane spikes along neck and back
        for (i, (x, y, l)) in [(14.0, 9.0, 7.0), (19.0, 8.0, 8.0), (24.0, 9.0, 7.0), (29.0, 10.5, 5.5), (34.0, 12.0, 4.5), (38.0, 13.5, 3.5)].iter().enumerate() {
            let yy = y + if i < 3 { b } else { 0.0 };
            g.capsule(*x, yy + 2.0, 2.6, x + l * 0.7, yy - l * 0.55, 0.4, 'o');
        }
        // near legs
        g.chain(&[(17.0, 28.0 + b, 4.2), (15.5, 35.0, 3.0), (15.0, gy - 1.0, 2.6)], 'a');
        g.blob(13.5, gy - 0.5, 3.6, 1.6, 'a');
        g.paint(10, 41, &["e.e.e"]);
        g.chain(&[(40.0, 25.0, 4.6), (37.5, 31.0, 3.0), (41.0, 36.0, 2.2), (40.5, gy - 1.0, 2.0)], 'a');
        g.blob(39.0, gy - 0.5, 3.0, 1.5, 'a');
        // neck + head
        g.capsule(17.0, 18.0 + b, 7.5, 11.0, 15.0 + b, 6.0, 'a');
        g.blob(11.5, 13.0 + b, 6.0, 5.5, 'a');
        // ears
        g.capsule(12.0, 10.0 + b, 2.0, 18.0, 3.0 + b, 0.5, 'o');
        g.capsule(9.5, 9.5 + b, 1.8, 13.0, 3.5 + b, 0.5, 'O');
        // jaws hinged open, molten inside
        let open = if a { 1.5 } else { 0.0 };
        g.poly_l(
            &[(12.0, 15.0 + b), (1.5, 15.5 + b), (1.5, 18.0 + b), (3.0, 24.5 + b + open), (12.0, 21.0 + b)],
            'L',
            &|x, y| 1.15 - (12.0 - x) * 0.05 - (y - 18.0).abs() * 0.04,
        );
        g.capsule(11.5, 21.5 + b, 2.6, 3.5, 25.5 + b + open, 1.5, 'h');
        g.capsule(10.0, 12.5 + b, 3.6, 1.8, 14.5 + b, 1.9, 'h');
        let bi_o = bi + open as i32;
        for x in [2, 4, 6, 8] {
            g.set(x, 16 + bi, 't');
            g.set(x, 17 + bi, 't');
        }
        g.set(3, 18 + bi, 't');
        for (x, y) in [(4, 23), (6, 22), (8, 21), (10, 20)] {
            g.set(x, y + bi_o - if x > 6 { open as i32 / 2 } else { 0 }, 't');
        }
        g.paint(0, 13 + bi, &[".e", "e"]);
        // glowing eye under a heavy brow
        g.paint(7, 10 + bi, &["oooo", ".yC"]);
        // ember fissures
        g.crack(&[(23, 13 + bi), (25, 18 + bi), (24, 23 + bi)], 'c');
        g.crack(&[(28, 14), (30, 19), (29, 23)], 'c');
        g.crack(&[(33, 15), (35, 20)], 'c');
        g.crack(&[(14, 24 + bi), (17, 29 + bi), (16, 33)], 'c');
        g.crack(&[(38, 19), (42, 24), (41, 28)], 'c');
        g.crack(&[(12, 11 + bi), (15, 15 + bi)], 'C');
        g.crack(&[(15, 36), (15, 39)], 'c');
        g.speckle('a', 'h', 0.06, 13);
        // Vesper's collar: violet band with a small silver-bell charm
        g.chain(&[(17.0, 10.0 + b, 1.4), (17.5, 17.0 + b, 1.5), (14.5, 24.0 + b, 1.4)], 'v');
        g.blob(13.5, 26.0 + b, 1.8, 2.0, 'b');
        g.set(13, 27 + bi, 'V');
        g.set(tt.0 as i32 - 1, tt.1 as i32, 'C');
        g.set(tt.0 as i32 - 2, tt.1 as i32 + 1, 'c');
        g.curve('o', 1.8, 0.0);
        g.curve('O', 1.8, 0.0);
        let mut pal = ember_pal(a);
        pal.push(('h', r5(["#0c0910", "#17121c", "#262029", "#3a323c", "#5a5058"])));
        for e in pal.iter_mut() {
            if e.0 == 'a' {
                e.1 = r5(["#100c14", "#1e1822", "#2e2732", "#463c48", "#6e6268"]);
            }
            if e.0 == 'A' {
                e.1 = r5(["#08060c", "#100c14", "#1a1520", "#262030", "#342c3c"]);
            }
        }
        let mut cv = render(&g, &pal, out());
        cast(&mut cv, 5.0, 20.0 + b, 8.0, hex("#ff6010"), 0.3);
        halo(&mut cv, 5.0, 21.0 + b, 7.0, hex("#ff7a1c"), 0.3);
        halo(&mut cv, 13.5, 27.5 + b, 3.5, hex("#b080ff"), 0.45);
        halo(&mut cv, tt.0 - 1.0, tt.1, 3.5, hex("#ff7a1c"), 0.35);
        // dripping magma
        dot(&mut cv, 4, 25 + bi + if a { 2 } else { 0 }, "#ffb040");
        cv
    };
    vec![make(0), make(1)]
}

fn lava_surface(g: &mut Grid, top: f32, w: i32, h: i32, phase: f32) {
    for x in 0..w {
        let wave = ((x as f32 * 0.35 + phase).sin() * 1.0 + (x as f32 * 0.13 - phase).sin() * 0.8).round() as i32;
        let e = ((x as f32 + 0.5 - w as f32 / 2.0).abs() / (w as f32 / 2.0)).powi(6) * 6.0;
        let y0 = top as i32 + wave + e as i32;
        for y in y0..h {
            let depth = (y - y0) as f32;
            let l = if depth < 1.0 { 1.0 } else { 0.78 - depth * 0.06 };
            g.setl(x, y, 'L', l);
        }
    }
    // cooling crust rafts
    for y in top as i32..h {
        for x in 0..w {
            if g.get(x, y) == 'L' && hash2(x / 3 + (phase * 2.0) as i32, y / 2, 21) < 0.16 && y > top as i32 + 1 {
                g.setl(x, y, 'k', 0.45);
            }
        }
    }
}

fn pyraxis_body() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (74i32, 66i32);
        let mut g = Grid::new(w as usize, h as usize);
        let b = if a { 1.0 } else { 0.0 };
        // back coil (behind the neck)
        let mut pts = vec![];
        for i in 0..=12 {
            let t = std::f32::consts::PI * i as f32 / 12.0;
            pts.push((63.0 - t.cos() * 8.0, 60.0 - t.sin() * 13.0, 5.0));
        }
        g.chain(&pts, 'W');
        for i in 0..6 {
            let t = std::f32::consts::PI * (0.15 + i as f32 * 0.14);
            let (x, y) = (63.0 - t.cos() * 8.0, 60.0 - t.sin() * 13.0);
            g.capsule(x, y - 3.0, 1.6, x + 1.5, y - 8.0, 0.4, 'o');
        }
        // front coil (low, left)
        let mut pts = vec![];
        for i in 0..=12 {
            let t = std::f32::consts::PI * i as f32 / 12.0;
            pts.push((14.0 - t.cos() * 10.0, 62.0 - t.sin() * 10.0, 5.5));
        }
        g.chain(&pts, 'w');
        for i in 0..6 {
            let t = std::f32::consts::PI * (0.12 + i as f32 * 0.15);
            let (x, y) = (14.0 - t.cos() * 10.0, 62.0 - t.sin() * 10.0);
            g.capsule(x, y - 4.0, 1.6, x + 1.0, y - 9.0, 0.4, 'o');
        }
        // main neck rising out of the lava, curving up to the head (cubic bezier)
        let p = [(44.0, 66.0), (56.0, 36.0), (40.0, 16.0 + b), (22.0, 20.0 + b)];
        let bez = |t: f32| {
            let u = 1.0 - t;
            (
                u * u * u * p[0].0 + 3.0 * u * u * t * p[1].0 + 3.0 * u * t * t * p[2].0 + t * t * t * p[3].0,
                u * u * u * p[0].1 + 3.0 * u * u * t * p[1].1 + 3.0 * u * t * t * p[2].1 + t * t * t * p[3].1,
            )
        };
        let n = 24;
        let mut neck = vec![];
        let mut belly = vec![];
        let mut spines = vec![];
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let (x, y) = bez(t);
            let r = 9.0 - t * 3.0;
            neck.push((x, y, r));
            let (x2, y2) = bez((t + 0.01).min(1.0));
            let (x1, y1) = bez((t - 0.01).max(0.0));
            let (tx, ty) = (x2 - x1, y2 - y1);
            let tl = (tx * tx + ty * ty).sqrt().max(1e-4);
            // normal pointing to the inner (left / lower) side of the curve
            let (nx, ny) = (ty / tl, -tx / tl);
            belly.push((x + nx * r * 0.45, y + ny * r * 0.45, r * 0.55));
            if i % 3 == 1 && t < 0.85 {
                spines.push((x - nx * r * 0.7, y - ny * r * 0.7, -nx, -ny));
            }
        }
        for (x, y, nx, ny) in &spines {
            g.capsule(*x, *y, 2.2, x + nx * 7.0 + 2.0, y + ny * 7.0 - 1.0, 0.4, 'o');
        }
        g.chain(&neck, 'w');
        g.chain(&belly, 'g');
        // belly plate seams
        for i in (2..n - 2).step_by(2) {
            let (bx, by, br) = belly[i];
            g.crack(&[((bx - br) as i32, by as i32), ((bx + br) as i32, by as i32)], 'k');
        }
        // scale texture
        g.speckle('w', 'W', 0.12, 5);
        // head
        let hy = 20.0 + b;
        g.capsule(30.0, hy - 4.0, 2.6, 46.0, hy - 13.0, 0.6, 'o');
        g.capsule(26.0, hy - 6.0, 2.2, 34.0, hy - 17.0, 0.5, 'O');
        g.capsule(24.0, hy - 6.0, 1.6, 26.0, hy - 13.0, 0.4, 'o');
        g.blob(22.0, hy, 9.0, 7.5, 'w');
        g.capsule(17.0, hy + 0.5, 6.0, 5.0, hy + 2.0, 4.2, 'w');
        // brow ridge + eye
        g.capsule(25.0, hy - 5.0, 2.2, 14.0, hy - 3.0, 1.6, 'o');
        let hyi = hy as i32;
        g.paint(16, hyi - 2, &["yyyC", "yeyy"]);
        // open maw
        let open = if a { 2.0 } else { 0.0 };
        g.radial(11.0, hy + 7.0 + open * 0.5, 8.0, 3.5 + open * 0.5, 'L', 1.1, 0.5);
        g.capsule(20.0, hy + 9.0 + open, 4.5, 6.0, hy + 10.0 + open, 3.0, 'w');
        g.capsule(19.0, hy + 11.0 + open, 3.0, 7.0, hy + 12.0 + open, 2.0, 'g');
        for x in (4..18).step_by(3) {
            g.paint(x, hyi + 5, &["t", "t"]);
            g.set(x + 1, hyi + 7 + open as i32, 't');
        }
        g.paint(2, hyi, &["e"]);
        g.paint(3, hyi - 1, &["e"]);
        // magma cracks on the head and neck
        g.crack(&[(27, hyi - 1), (31, hyi + 3)], 'c');
        g.crack(&[(48, 34), (51, 40), (50, 46)], 'c');
        g.crack(&[(44, 24 + b as i32), (47, 30)], 'c');
        g.crack(&[(54, 50), (52, 56)], 'C');
        // lava pool the wyrm rises from
        lava_surface(&mut g, 57.0, w, h, if a { 1.6 } else { 0.0 });
        g.curve('o', 1.8, 0.0);
        g.curve('O', 1.8, 0.0);
        let mut cv = render(&g, &ember_pal(a), None);
        // outline above the lava only
        let mut o = Canvas::new(w as usize, h as usize);
        o.blit(&cv, 0, 0);
        o.outline(hex(OUTLINE));
        for y in 0..56 {
            for x in 0..w {
                let p = o.get(x, y);
                if cv.get(x, y)[3] == 0 && p[3] > 0 {
                    cv.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                }
            }
        }
        cast(&mut cv, 36.0, 66.0, 22.0, hex("#ff5a10"), 0.28);
        cast(&mut cv, 11.0, hy + 8.0, 9.0, hex("#ff6a14"), 0.3);
        halo(&mut cv, 11.0, hy + 8.0, 10.0, hex("#ff8a20"), 0.25);
        fade_rows(&mut cv, 61, 66);
        let emb: [(i32, i32); 6] = if a { [(4, 40), (30, 44), (68, 30), (60, 20), (36, 50), (3, 50)] } else { [(6, 44), (28, 48), (70, 34), (62, 24), (38, 46), (2, 47)] };
        for (i, (x, y)) in emb.iter().enumerate() {
            dot(&mut cv, *x, *y, if i % 2 == 0 { "#ffd060" } else { "#ff8a20" });
        }
        cv
    };
    vec![make(0), make(1)]
}

fn pyraxis_vent() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (32i32, 34i32);
        let mut g = Grid::new(w as usize, h as usize);
        let b = if a { -1.0 } else { 0.0 };
        // magma forearm rising from the lava, ending in a crusted fist
        g.capsule(18.0, 34.0, 6.5, 17.0, 18.0 + b, 5.5, 'g');
        g.capsule(18.0, 34.0, 5.0, 17.5, 22.0 + b, 4.5, 'k');
        // fist (knuckles to the left)
        g.blob(15.0, 12.0 + b, 8.5, 7.5, 'k');
        g.blob(11.0, 10.0 + b, 5.0, 5.0, 'K');
        for i in 0..4 {
            g.blob(7.5, 6.0 + b + i as f32 * 3.4, 2.4, 1.9, if i % 2 == 0 { 'k' } else { 'K' });
        }
        // thumb
        g.capsule(17.0, 17.0 + b, 2.6, 10.0, 18.0 + b, 2.0, 'K');
        let bi = b as i32;
        // glowing seams between the fingers and across the back of the hand
        g.crack(&[(9, 7 + bi), (14, 7 + bi)], 'C');
        g.crack(&[(9, 10 + bi), (15, 10 + bi)], 'c');
        g.crack(&[(9, 14 + bi), (15, 14 + bi)], 'c');
        g.crack(&[(17, 5 + bi), (20, 10 + bi), (19, 15 + bi)], 'c');
        g.crack(&[(22, 8 + bi), (21, 16 + bi)], 'c');
        g.crack(&[(16, 22 + bi), (19, 26), (18, 30)], 'C');
        g.speckle('k', 'c', 0.03, 9);
        lava_surface(&mut g, 29.0, w, h, if a { 2.0 } else { 0.0 });
        // fire licking off the knuckles
        let fl: [(f32, f32, f32, f32); 3] = if a {
            [(6.0, 4.0, 4.0, -2.0), (12.0, 4.0, 13.0, -2.0), (19.0, 5.0, 23.0, 0.0)]
        } else {
            [(6.0, 5.0, 2.5, 0.0), (12.0, 5.0, 11.0, 0.0), (19.0, 5.0, 22.0, 1.0)]
        };
        for (x0, y0, x1, y1) in fl {
            g.capsule(x0, y0 + b, 1.8, x1, y1.max(0.0), 0.4, 'f');
        }
        let mut cv = render(&g, &ember_pal(a), None);
        let mut o = Canvas::new(w as usize, h as usize);
        o.blit(&cv, 0, 0);
        o.outline(hex("#22080e"));
        for y in 0..28 {
            for x in 0..w {
                let p = o.get(x, y);
                if cv.get(x, y)[3] == 0 && p[3] > 0 {
                    cv.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                }
            }
        }
        cast(&mut cv, 16.0, 34.0, 14.0, hex("#ff5a10"), 0.25);
        halo(&mut cv, 16.0, 6.0, 12.0, hex("#ff7a1c"), 0.2);
        fade_rows(&mut cv, 31, 34);
        cv
    };
    vec![make(0), make(1)]
}

// ---------------------------------------------------------------------------
// Chapter 3 — Age of Frost: ice, frost, rimed brass clockwork, aurora tints
// ---------------------------------------------------------------------------

fn frost_pal(alt: bool) -> Vec<(char, P)> {
    vec![
        ('w', r5(["#3a4270", "#6a78a8", "#a8b8d8", "#dce6f4", "#ffffff"])),
        ('W', r5(["#20264a", "#363e6a", "#525e8e", "#7482ae", "#9aa8c8"])),
        ('i', r5(["#1a2c5e", "#2e5a9a", "#4e94cc", "#98d4f0", "#f0fcff"])),
        ('I', r5(["#1a2c5e", "#2e5a9a", "#4e94cc", "#98d4f0", "#f0fcff"])),
        ('j', r5a(["#1a2c5e", "#2e5a9a", "#4e94cc", "#98d4f0", "#f0fcff"], 0.8)),
        ('b', r5(["#2e1c18", "#5a3a20", "#8e6430", "#c89a4a", "#f4dc8a"])),
        ('B', r5(["#2e1c18", "#5a3a20", "#8e6430", "#c89a4a", "#f4dc8a"])),
        ('s', r5(["#141a2c", "#283250", "#465478", "#7484a8", "#b4c4dc"])),
        ('S', r5(["#141a2c", "#283250", "#465478", "#7484a8", "#b4c4dc"])),
        ('r', r5(["#7a8ab8", "#a8bcdc", "#d0e0f0", "#eef6ff", "#ffffff"])),
        ('p', r5(["#0e1226", "#1a2240", "#2a3660", "#3e5084", "#5e74a8"])),
        ('g', r5(["#1a5a8a", "#2a9ac8", "#5ad8f0", "#b0f8ff", "#ffffff"])),
        ('y', d(if alt { "#ffffff" } else { "#a0fff8" })),
        ('Y', d(if alt { "#a0fff8" } else { "#5ae0f0" })),
        ('c', d(if alt { "#d8fcff" } else { "#9ef0ff" })),
        ('e', d("#0c1020")),
        ('E', f("#0c1020")),
        ('t', d("#f0f4ff")),
        ('a', d(if alt { "#8af8d0" } else { "#6af0c0" })),
        ('A', d(if alt { "#c8a0ff" } else { "#a878f0" })),
        ('n', r5(["#1e3a2a", "#2c5a3a", "#3e7a4a", "#5e9a5a", "#8ac078"])),
        ('v', r5(["#16121f", "#2c2640", "#4a4262", "#6e6888", "#9a94b0"])),
        ('u', r5(["#0e0a16", "#1a1428", "#2a2240", "#3e3458", "#544a70"])),
        ('h', r5(["#4a4a6a", "#8488a8", "#b8bcd0", "#e0e2ee", "#ffffff"])),
        ('k', r5(["#6a5a7a", "#a898b0", "#d8ccd8", "#f0e8f0", "#fffaff"])),
        ('L', r5(["#3a1a6a", "#6a3ab0", "#9a6ae0", "#c8a8ff", "#f4ecff"])),
        ('V', d(if alt { "#f0e0ff" } else { "#c8a0ff" })),
        ('m', r5(["#1a1424", "#2e2838", "#484250", "#6a6670", "#9a98a0"])),
    ]
}

fn out_cold() -> Option<Color> {
    Some(hex("#0e1226"))
}

/// Sprinkle rime (frost) over the upward-facing, lit parts of a material.
fn rime(g: &mut Grid, from: char, p: f32, seed: u32) {
    for y in 0..g.h {
        for x in 0..g.w {
            if g.get(x, y) == from && g.get(x, y - 1) != from && hash2(x, y, seed) < p * 2.0 {
                let l = g.getl(x, y);
                g.setl(x, y, 'r', if l.is_nan() { 0.8 } else { l + 0.2 });
                if hash2(x, y, seed + 1) < 0.5 && g.get(x, y + 1) == from {
                    g.setl(x, y + 1, 'r', 0.55);
                }
            } else if g.get(x, y) == from && hash2(x, y, seed) < p * 0.25 {
                g.setl(x, y, 'r', 0.7);
            }
        }
    }
}

/// Small icicle hanging down from (x, y).
fn icicle(g: &mut Grid, x: i32, y: i32, len: i32) {
    for i in 0..len {
        g.setl(x, y + i, 'i', 0.9 - i as f32 * 0.15);
        if i < len / 2 {
            g.setl(x + 1, y + i, 'i', 0.5);
        }
    }
}

fn frostfang() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(40, 30);
        let b = if a { 1.0 } else { 0.0 };
        let gy = 28.5;
        // far legs
        g.chain(&[(16.0, 18.0, 2.4), (17.0, 23.0, 1.8), (16.5, gy - 1.0, 1.5)], 'W');
        g.chain(&[(30.0, 17.0, 3.0), (28.5, 21.5, 1.9), (31.0, 24.5, 1.4), (30.5, gy - 1.0, 1.4)], 'W');
        // bushy tail
        let tl = if a { 1.0 } else { 0.0 };
        g.chain(&[(32.0, 13.0, 2.6), (35.5, 13.0 + tl, 3.0), (38.0, 16.0 + tl, 1.6)], 'w');
        // body
        g.capsule(16.0, 15.0 + b, 6.0, 30.0, 14.5, 4.6, 'w');
        g.blob(30.0, 16.0, 4.8, 4.8, 'w');
        // near legs
        g.chain(&[(14.0, 19.0 + b, 3.0), (12.5, 23.5, 2.0), (12.5, gy - 1.0, 1.6)], 'w');
        g.paint(10, 28, &["wwww"]);
        g.chain(&[(31.0, 18.0, 3.4), (29.5, 22.0, 2.0), (32.5, 25.0, 1.5), (32.0, gy - 1.0, 1.5)], 'w');
        g.paint(30, 28, &["wwww"]);
        // ruff of thick fur around the neck
        g.blob(14.0, 13.0 + b, 6.5, 6.5, 'w');
        for (x, y) in [(9.0, 18.0), (12.0, 20.0), (15.5, 20.5), (19.0, 19.5)] {
            g.capsule(x, y - 3.0 + b, 2.0, x - 0.5, y + b, 0.6, 'w');
        }
        // head
        g.blob(9.0, 9.5 + b, 4.8, 4.2, 'w');
        g.capsule(6.5, 10.5 + b, 3.0, 1.8, 12.0 + b, 1.8, 'w');
        g.capsule(4.0, 13.0 + b, 1.6, 1.8, 13.5 + b, 1.0, 'W');
        // ears upright
        g.capsule(10.0, 6.5 + b, 1.8, 11.5, 1.5 + b, 0.5, 'w');
        g.capsule(12.0, 7.0 + b, 1.5, 14.0, 2.5 + b, 0.5, 'W');
        let bi = b as i32;
        g.paint(7, 8 + bi, &["Yy"]);
        g.paint(1, 10 + bi, &["e"]);
        g.paint(2, 13 + bi, &["t.t"]);
        // icicle spines along the back
        for (i, x) in [18.0f32, 21.5, 25.0, 28.0].iter().enumerate() {
            let y = 10.0 + if i < 2 { b } else { 0.0 } + i as f32 * 0.3;
            g.capsule(*x, y, 1.6, x + 2.0, y - 4.5 + (i % 2) as f32, 0.4, 'i');
        }
        g.curve('w', 1.5, -0.04);
        g.speckle('w', 'r', 0.03, 41);
        g.crack(&[(20, 14 + bi), (22, 17 + bi)], 'W');
        g.crack(&[(25, 13), (26, 16)], 'W');
        let mut cv = render(&g, &frost_pal(a), out_cold());
        halo(&mut cv, 7.5, 8.5 + b, 2.5, hex("#6af0f0"), 0.5);
        // frost breath
        let pts: [(i32, i32); 4] = if a { [(0, 14), (1, 16), (0, 18), (2, 19)] } else { [(0, 15), (1, 17), (2, 15), (0, 19)] };
        for (x, y) in pts {
            cv.set(x, y + bi, with_alpha(hex("#e8f8ff"), 0.8));
        }
        cv
    };
    vec![make(0), make(1)]
}

fn rimewisp() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(24, 26);
        // misty trailing veil
        let s = if a { 1.0 } else { -1.0 };
        g.chain(&[(12.0, 14.0, 4.5), (15.0, 19.0, 3.0), (17.0 + s, 22.5, 1.6), (20.0, 24.0 - s * 0.5, 0.5)], 'j');
        g.chain(&[(10.0, 16.0, 2.5), (9.0 + s, 21.0, 1.2), (11.0, 24.0, 0.4)], 'j');
        // the crystal heart: a hexagonal ice prism
        let c = (11.5f32, 11.0f32);
        let hx = [(c.0, c.1 - 8.0), (c.0 + 5.0, c.1 - 3.5), (c.0 + 5.0, c.1 + 3.5), (c.0, c.1 + 8.0), (c.0 - 5.0, c.1 + 3.5), (c.0 - 5.0, c.1 - 3.5)];
        g.poly(&[hx[0], hx[1], (c.0, c.1)], 'i', 0.75);
        g.poly(&[hx[0], (c.0, c.1), hx[5]], 'I', 0.95);
        g.poly(&[hx[5], (c.0, c.1), hx[4]], 'i', 0.7);
        g.poly(&[hx[1], hx[2], (c.0, c.1)], 'I', 0.45);
        g.poly(&[hx[4], (c.0, c.1), hx[3]], 'I', 0.5);
        g.poly(&[hx[2], hx[3], (c.0, c.1)], 'i', 0.22);
        g.radial(c.0, c.1 + 0.5, 3.0, 3.0, 'g', 1.0, 0.55);
        g.paint(9, 10, &["y.y"]);
        // orbiting shards
        let ang = if a { 0.5f32 } else { 0.0 };
        for k in 0..3 {
            let t = ang + k as f32 * std::f32::consts::TAU / 3.0;
            let (x, y) = (c.0 + t.cos() * 9.5, c.1 + t.sin() * 6.0);
            g.poly(&[(x, y - 2.5), (x + 1.5, y), (x, y + 2.5), (x - 1.5, y)], if k == 0 { 'I' } else { 'i' }, 0.8);
        }
        let mut cv = render(&g, &frost_pal(a), out_cold());
        halo(&mut cv, c.0, c.1, 11.0, hex("#7ae8ff"), 0.3);
        for (x, y) in if a { [(2, 3), (21, 6), (4, 22)] } else { [(3, 5), (20, 3), (2, 19)] } {
            twinkle(&mut cv, x, y, "#ffffff", "#a8f0ff", false);
        }
        cv
    };
    vec![make(0), make(1)]
}

fn icebeetle() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(36, 26);
        let b = if a { 1.0 } else { 0.0 };
        // far legs
        for (i, x) in [14.0f32, 20.0, 26.0].iter().enumerate() {
            let k = if (i % 2 == 0) == a { 1.0 } else { 0.0 };
            g.chain(&[(*x + 1.0, 17.0, 1.2), (x + 3.0 - k, 20.0, 1.0), (x + 2.0 - k, 24.0, 0.8)], 'p');
        }
        // body underside
        g.blob(19.0, 17.0, 11.0, 4.5, 'p');
        // head + horn + mandibles
        g.blob(7.5, 15.5, 4.5, 4.0, 'p');
        g.chain(&[(6.0, 13.0, 1.8), (3.0, 9.0, 1.3), (3.5, 4.5 + b, 0.6)], 'i');
        g.capsule(4.0, 17.0, 1.2, 1.0, 19.0 - b, 0.6, 's');
        g.capsule(5.0, 18.0, 1.1, 2.0, 20.5, 0.5, 's');
        g.paint(5, 14, &["yY"]);
        // crystal carapace dome
        g.gem(20.0, 12.5 - b * 0.5, 12.0, 8.5, 'i', 8, 0.2);
        g.crack(&[(20, 5), (20, 19)], 'I');
        g.curve('i', 1.6, 0.05);
        g.retint(20.0, 12.0, 6.0, 4.0, 'i', 'j');
        // near legs
        for (i, x) in [12.0f32, 18.0, 24.0].iter().enumerate() {
            let k = if (i % 2 == 1) == a { 1.0 } else { 0.0 };
            g.chain(&[(*x, 18.0, 1.5), (x - 2.0 + k, 21.0, 1.2), (x - 3.0 + k, 24.5, 0.9)], 's');
        }
        rime(&mut g, 'i', 0.12, 3);
        let mut cv = render(&g, &frost_pal(a), out_cold());
        cast(&mut cv, 20.0, 12.0, 7.0, hex("#5ad8f0"), 0.15);
        cv
    };
    vec![make(0), make(1)]
}

fn clock_face(g: &mut Grid, cx: i32, cy: i32, step: usize) {
    g.blob(cx as f32 + 0.5, cy as f32 + 0.5, 4.2, 4.2, 'b');
    g.radial(cx as f32 + 0.5, cy as f32 + 0.5, 3.0, 3.0, 'r', 0.95, 0.6);
    for (dx, dy) in [(0, -2), (2, 0), (0, 2), (-2, 0)] {
        g.set(cx + dx, cy + dy, 'm');
    }
    let hands = [[(0, -1), (1, 0)], [(1, -1), (0, 1)]];
    for (dx, dy) in hands[step % 2] {
        g.set(cx + dx, cy + dy, 'E');
    }
    g.set(cx, cy, 'E');
}

fn clock_sentry() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(28, 42);
        let b = if a { 1.0 } else { 0.0 };
        let bi = b as i32;
        // winding key on the back
        let kx = 22;
        if a {
            g.paint(kx, 16 + bi, &["bb..", ".bbb", "bb.b"]);
        } else {
            g.paint(kx, 15 + bi, &[".b.", ".bb", "bbb", ".b."]);
        }
        // legs: steel pistons with brass knees
        g.chain(&[(12.5, 28.0, 2.5), (12.0, 34.0, 2.0), (11.5, 39.0, 1.8)], 'S');
        g.chain(&[(18.0, 28.0, 2.5), (18.5, 34.0, 2.0), (19.0, 39.0, 1.8)], 's');
        g.blob(12.0, 33.5, 2.2, 2.0, 'B');
        g.blob(18.5, 33.5, 2.2, 2.0, 'b');
        g.poly(&[(8.0, 39.0), (14.0, 39.0), (14.0, 41.0), (7.0, 41.0)], 'b', 0.6);
        g.poly(&[(16.0, 39.0), (22.0, 39.0), (22.0, 41.0), (15.0, 41.0)], 'B', 0.5);
        // barrel torso
        g.blob(15.5, 21.5 + b, 7.5, 8.0, 'b');
        g.poly(&[(9.0, 26.0 + b), (22.0, 26.0 + b), (20.0, 29.0 + b), (11.0, 29.0 + b)], 's', 0.45);
        g.crack(&[(8, 18 + bi), (23, 18 + bi)], 'B');
        g.crack(&[(8, 25 + bi), (23, 25 + bi)], 'B');
        clock_face(&mut g, 14, 21 + bi, fr);
        // head: domed brass helm with a tall crest and a glowing visor
        g.blob(14.0, 8.5 + b, 5.0, 5.0, 'b');
        g.poly(&[(13.0, 4.0 + b), (16.0, 0.5 + b), (20.0, 2.0 + b), (17.0, 5.0 + b)], 's', 0.8);
        g.poly(&[(9.0, 8.0 + b), (15.0, 8.0 + b), (15.0, 11.0 + b), (9.5, 11.0 + b)], 's', 0.3);
        g.paint(9, 9 + bi, &["yyyY"]);
        g.paint(11, 12 + bi, &["sss"]);
        // far arm (behind) and near arm holding a halberd
        g.chain(&[(21.0, 16.0 + b, 2.4), (22.5, 22.0 + b, 1.8), (21.5, 26.0 + b, 1.6)], 'S');
        // halberd shaft
        g.line(5, 3, 5, 40, 'm');
        g.line(6, 3, 6, 40, 'm');
        // blade (faces left), frosted
        g.poly(&[(4.0, 3.0), (1.0, 5.0), (0.5, 10.0), (4.5, 12.0)], 'i', 0.75);
        g.poly(&[(7.0, 4.0), (9.0, 6.0), (7.0, 8.0)], 's', 0.7);
        g.poly(&[(5.0, 0.0), (6.5, -1.0), (7.0, 3.0), (5.0, 3.0)], 's', 0.9);
        g.chain(&[(10.0, 16.0 + b, 2.6), (8.0, 21.0 + b, 2.0), (6.0, 23.0 + b, 1.8)], 's');
        g.blob(10.0, 15.5 + b, 3.0, 2.8, 'b');
        g.blob(6.0, 23.0 + b, 2.0, 2.0, 'B');
        rime(&mut g, 'b', 0.1, 7);
        rime(&mut g, 's', 0.08, 8);
        icicle(&mut g, 9, 18 + bi, 3);
        icicle(&mut g, 12, 30 + bi, 2);
        icicle(&mut g, 19, 30 + bi, 3);
        icicle(&mut g, 2, 12, 2);
        let mut cv = render(&g, &frost_pal(a), out_cold());
        halo(&mut cv, 10.0, 9.5 + b, 3.0, hex("#7af0ff"), 0.45);
        if a {
            cv.set(25, 11, with_alpha(hex("#e8f8ff"), 0.7));
            cv.set(26, 9, with_alpha(hex("#e8f8ff"), 0.5));
        }
        cv
    };
    vec![make(0), make(1)]
}

fn snowwraith() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(30, 36);
        let s = if a { 1.0 } else { -1.0 };
        // cloak tapering into a swirling tail
        g.chain(&[(15.0, 14.0, 7.5), (16.0, 22.0, 6.0), (19.0 + s, 28.0, 3.6), (23.0, 31.5 - s * 0.5, 1.8), (27.0, 31.0, 0.6)], 'w');
        // tatters
        for (x, y, l) in [(11.0, 25.0, 4.0), (14.0, 27.0, 3.0), (20.0, 23.0, 3.0)] {
            g.capsule(x, y - 2.0, 1.6, x - 0.5 + s * 0.5, y + l, 0.5, 'w');
        }
        // hood
        g.blob(13.0, 10.0, 7.5, 7.5, 'w');
        g.capsule(17.0, 6.0, 4.0, 22.0, 5.0 + s * 0.5, 1.0, 'w');
        // face void
        g.radial(10.0, 11.0, 4.2, 4.6, 'u', 0.05, 0.35);
        g.paint(8, 10, &["y.y"]);
        g.paint(8, 11, &["Y.Y"]);
        // sleeves reaching forward with pale claws
        g.chain(&[(14.0, 16.0, 2.8), (9.0, 19.0 + s * 0.5, 2.2), (5.0, 20.0 + s, 1.8)], 'W');
        g.chain(&[(12.0, 17.0, 2.6), (7.0, 22.0, 2.2), (3.5, 23.0 - s * 0.5, 1.8)], 'w');
        let si = s as i32;
        g.paint(1, 23 - (s * 0.5) as i32, &["r.r", ".rr"]);
        g.paint(3, 20 + si, &["rr"]);
        // folds
        g.crack(&[(16, 15), (17, 23), (19, 28)], 'W');
        g.crack(&[(13, 18), (12, 24)], 'W');
        let mut pal = frost_pal(a);
        for e in pal.iter_mut() {
            if e.0 == 'w' {
                e.1 = r5a(["#3a4270", "#6a78a8", "#a8b8d8", "#dce6f4", "#ffffff"], 0.92);
            }
        }
        let mut cv = render(&g, &pal, out_cold());
        halo(&mut cv, 9.0, 10.5, 3.0, hex("#6af0f0"), 0.4);
        let flakes: [(i32, i32); 5] = if a { [(2, 6), (26, 12), (4, 30), (24, 22), (27, 3)] } else { [(3, 4), (27, 10), (6, 32), (26, 25), (24, 1)] };
        for (x, y) in flakes {
            twinkle(&mut cv, x, y, "#ffffff", "#c8e8ff", false);
        }
        cv
    };
    vec![make(0), make(1)]
}

fn glacier_golem() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(46, 48);
        let b = if a { 1.0 } else { 0.0 };
        let bi = b as i32;
        // back ice shards
        g.poly(&[(30.0, 12.0 + b), (34.0, 0.5 + b), (37.0, 13.0 + b)], 'I', 0.8);
        g.poly(&[(36.0, 14.0 + b), (42.0, 5.0 + b), (41.0, 17.0 + b)], 'i', 0.5);
        g.poly(&[(25.0, 10.0 + b), (27.0, 3.0 + b), (30.0, 11.0 + b)], 'i', 0.9);
        // far arm
        g.gem(38.0, 21.0 + b, 5.5, 6.0, 'I', 6, 0.4);
        g.gem(39.5, 31.0 + b, 5.0, 6.0, 'i', 5, 0.1);
        // legs
        g.gem(16.0, 40.0, 6.0, 6.5, 'I', 5, 0.3);
        g.gem(29.0, 40.0, 6.0, 6.5, 'i', 5, 0.0);
        g.poly(&[(9.0, 44.0), (22.0, 44.0), (22.0, 46.5), (9.0, 46.5)], 'i', 0.35);
        g.poly(&[(23.0, 44.0), (35.0, 44.0), (35.0, 46.5), (23.0, 46.5)], 'I', 0.25);
        // torso
        g.gem(23.0, 25.0 + b, 14.0, 13.0, 'i', 7, 0.0);
        g.radial(22.0, 25.0 + b, 4.5, 5.0, 'g', 1.0, 0.45);
        // head sunk low and forward
        g.gem(14.0, 14.0 + b, 6.0, 5.0, 'I', 6, 0.5);
        g.paint(10, 14 + bi, &["yEy"]);
        // near arm: big ice club of a fist
        g.gem(11.0, 21.0 + b, 6.5, 6.5, 'I', 6, 0.2);
        g.gem(8.0, 31.0 + b, 6.0, 7.0, 'i', 6, 0.7);
        g.gem(7.0, 38.0 + b, 5.5, 4.5, 'I', 5, 0.3);
        g.curve('i', 1.5, 0.0);
        g.curve('I', 1.5, 0.0);
        // snow caps
        g.blob(14.5, 10.0 + b, 5.5, 2.2, 'w');
        g.blob(24.0, 12.5 + b, 8.0, 2.8, 'w');
        g.blob(38.0, 15.5 + b, 5.0, 2.0, 'w');
        g.blob(9.5, 15.5 + b, 4.0, 1.6, 'w');
        // inner cracks lit by the core
        g.crack(&[(22, 20 + bi), (19, 15 + bi)], 'c');
        g.crack(&[(25, 28 + bi), (29, 33 + bi)], 'c');
        g.crack(&[(18, 29 + bi), (14, 33 + bi)], 'c');
        for (x, y, l) in [(5, 41, 3), (9, 42, 2), (34, 36, 3), (40, 37, 2), (18, 37, 2)] {
            icicle(&mut g, x, y + bi, l);
        }
        let mut cv = render(&g, &frost_pal(a), out_cold());
        cast(&mut cv, 22.0, 25.0 + b, 10.0, hex("#5ad8f0"), 0.2);
        halo(&mut cv, 11.0, 15.0 + b, 3.0, hex("#7af0ff"), 0.4);
        cv
    };
    vec![make(0), make(1)]
}

fn vesper() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(30, 44);
        let s = if a { 1.0 } else { 0.0 };
        let si = s as i32;
        // silver hair streaming behind
        g.chain(&[(16.0, 6.0, 4.2), (18.5, 12.0, 3.2), (21.0, 17.0, 2.0), (24.0 + s, 21.0, 0.8)], 'h');
        g.chain(&[(18.0, 8.0, 2.0), (22.0, 12.0 + s * 0.5, 1.2), (26.5, 13.0 + s, 0.4)], 'h');
        // the long tattered coat
        let hem: [f32; 9] = if a { [39.0, 41.0, 39.5, 42.0, 40.0, 42.0, 39.0, 41.5, 40.0] } else { [40.0, 42.0, 40.0, 41.5, 39.0, 42.0, 40.0, 41.0, 39.0] };
        let mut pts = vec![(10.0, 13.0), (18.0, 12.0), (20.5, 18.0), (22.5, 26.0), (24.5 + s, 33.0), (27.0 + s, hem[0])];
        for (i, hy) in hem.iter().enumerate().skip(1) {
            pts.push((27.0 + s - i as f32 * 2.6, *hy));
        }
        pts.extend_from_slice(&[(5.0, 37.0), (7.0, 30.0), (8.0, 22.0), (8.5, 16.0)]);
        g.poly_l(&pts, 'v', &|x, y| 0.66 - (x - 6.0) * 0.014 - (y - 12.0) * 0.002);
        // folds and the dark lining at the front edge
        g.crack(&[(12, 23), (11, 30), (10, 40)], 'u');
        g.crack(&[(16, 21), (17, 30), (18, 40)], 'u');
        g.crack(&[(20, 25), (22, 33), (23, 39)], 'u');
        g.poly(&[(8.5, 22.0), (10.0, 22.0), (9.0, 32.0), (7.5, 40.0), (5.5, 38.0)], 'u', 0.4);
        // boots
        g.paint(9, 41, &["uuu..uuu"]);
        // capelet over the shoulders + high collar
        g.poly_l(&[(9.0, 12.0), (18.0, 11.0), (21.0, 17.0), (19.0, 19.0 + s), (15.0, 18.0), (12.0, 19.0 - s), (8.0, 17.0)], 'x', &|x, y| 0.85 - (x - 8.0) * 0.03 - (y - 11.0) * 0.02);
        g.poly(&[(10.5, 9.0), (15.0, 9.5), (16.0, 13.0), (10.0, 13.0)], 'x', 0.7);
        // head: pale face, silver hair
        g.blob(12.0, 6.5, 4.2, 4.6, 'k');
        g.blob(17.0, 5.5, 3.4, 4.4, 'h');
        g.capsule(10.5, 2.4, 1.6, 17.0, 2.2, 2.2, 'h');
        g.capsule(16.0, 4.0, 1.4, 15.5, 10.0, 1.2, 'h');
        g.paint(8, 4, &[".hhh"]);
        g.paint(9, 6, &["ek"]);
        g.paint(9, 7, &["V"]);
        g.paint(9, 9, &["A"]);
        // near arm with the bell-lantern
        g.chain(&[(11.0, 15.0, 2.2), (8.0, 20.0, 1.9), (6.0, 23.0 + s * 0.5, 1.6)], 'x');
        g.blob(5.0, 24.0 + s * 0.5, 1.5, 1.5, 'k');
        let lx = 5.0 - s * 0.5;
        g.line(5, 25 + si, lx as i32, 27 + si, 'm');
        let ly = 27.0 + s;
        g.blob(lx + 0.5, ly + 4.5, 3.4, 4.0, 'm');
        g.poly_l(&[(lx - 2.5, ly + 6.0), (lx + 3.5, ly + 6.0), (lx + 5.5, ly + 9.5), (lx - 4.5, ly + 9.5)], 'm', &|x, _| 0.85 - (x - lx + 4.0) * 0.06);
        g.radial(lx + 0.5, ly + 5.5, 2.2, 3.0, 'L', 1.15, 0.6);
        g.set(lx as i32, ly as i32, 'm');
        g.set(lx as i32 + 1, ly as i32, 'm');
        g.set(lx as i32, ly as i32 + 10, 'V');
        let mut cv = render(&g, &{
            let mut p = frost_pal(a);
            p.push(('x', r5(["#1c1828", "#3a3450", "#5e5676", "#867ea0", "#b0aac4"])));
            for e in p.iter_mut() {
                match e.0 {
                    'h' => e.1 = r5(["#3a3a5a", "#686c8e", "#9ca2c0", "#ccd2e4", "#f4f6ff"]),
                    'k' => e.1 = r5(["#7a6078", "#b496a6", "#dcc4c8", "#f2e4e0", "#fffaf6"]),
                    'v' => e.1 = r5(["#1a1626", "#2e2840", "#4a4262", "#6c6688", "#948eac"]),
                    _ => {}
                }
            }
            p
        }, out_cold());
        cast(&mut cv, lx + 0.5, ly + 4.5, 9.0, hex("#9a60ff"), 0.22);
        halo(&mut cv, lx + 0.5, ly + 4.8, 8.0, hex("#b080ff"), 0.35);
        cv
    };
    vec![make(0), make(1)]
}

fn rime_colossus() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (78i32, 70i32);
        let mut g = Grid::new(w as usize, h as usize);
        let b = if a { 1.0 } else { 0.0 };
        let bi = b as i32;
        // exhaust stacks behind the shoulders
        g.capsule(55.0, 24.0, 2.6, 59.0, 5.0, 2.4, 'm');
        g.capsule(48.0, 22.0, 2.0, 50.0, 8.0, 1.9, 'm');
        g.blob(59.0, 5.0, 3.4, 1.6, 'B');
        g.blob(50.0, 8.0, 2.8, 1.4, 'B');
        // back pauldron
        g.blob(63.0, 29.0 + b, 10.5, 9.5, 'S');
        for k in 0..2 {
            let y = 31.0 + b + k as f32 * 3.5;
            g.crack(&[(54, y as i32), (60, y as i32 + 2), (70, y as i32 + 1)], 'B');
        }
        // torso: a broad tapering chest (cylindrical shading)
        let top = 24.0 + b;
        let half = |y: f32| 23.0 - (y - top) * 0.28;
        let chest = [(39.0 - half(top), top), (39.0 + half(top), top), (39.0 + half(62.0), 62.0), (39.0 - half(62.0), 62.0)];
        g.poly_l(&chest, 's', &|x, y| {
            let nx = ((x - 39.0) / half(y)).clamp(-1.0, 1.0);
            shade_n(nx * 0.9, -0.15 + (y - top) * 0.012)
        });
        // brass keel + chest rim
        g.poly_l(&[(16.0, top), (62.0, top), (60.0, top + 4.0), (18.0, top + 4.0)], 'b', &|x, _| 0.85 - (x - 16.0) * 0.011);
        g.poly(&[(37.0, top + 4.0), (41.0, top + 4.0), (40.0, 62.0), (38.0, 62.0)], 'B', 0.55);
        g.poly_l(&[(24.0, 52.0 + b), (54.0, 52.0 + b), (52.0, 56.0 + b), (26.0, 56.0 + b)], 'b', &|x, _| 0.8 - (x - 24.0) * 0.014);
        // frost-bell furnace core behind a grille
        let cy = 31.0 + b;
        g.poly_l(&[(34.5, cy), (43.5, cy), (46.0, cy + 9.0), (49.0, cy + 15.0), (29.0, cy + 15.0), (32.0, cy + 9.0)], 'g', &|x, y| {
            1.05 - ((x - 39.0).abs() * 0.035 + (y - cy - 9.0).abs() * 0.03) - if a { 0.0 } else { 0.08 }
        });
        g.poly(&[(28.0, cy + 15.0), (50.0, cy + 15.0), (50.0, cy + 17.0), (28.0, cy + 17.0)], 'b', 0.6);
        for x in (31..48).step_by(3) {
            g.crack(&[(x, cy as i32 + 1), (x, cy as i32 + 14)], 'E');
        }
        g.crack(&[(34, cy as i32 + 4), (39, cy as i32 + 9), (37, cy as i32 + 14)], 'c');
        // head: heavy sunk helm with steel crest fins and a glowing visor
        g.blob(35.0, 17.0 + b, 8.5, 7.5, 's');
        g.poly(&[(26.0, 14.0 + b), (32.0, 9.0 + b), (42.0, 10.0 + b), (43.0, 14.0 + b)], 'S', 0.75);
        for (i, x) in [33.0f32, 37.0, 41.0].iter().enumerate() {
            g.poly(&[(*x - 1.0, 10.0 + b), (*x + 1.0 + i as f32, 1.0 + i as f32 * 1.5 + b), (*x + 2.5, 10.0 + b)], 'S', 0.9 - i as f32 * 0.2);
        }
        g.poly(&[(26.0, 14.0 + b), (37.0, 14.0 + b), (37.0, 18.0 + b), (27.0, 18.0 + b)], 'E', 0.0);
        g.paint(27, 15 + bi, &[if a { "yyyyyyyY" } else { "YyyyyyYY" }, "YYyyyYY"]);
        for x in (28..36).step_by(2) {
            g.crack(&[(x, 20 + bi), (x, 23 + bi)], 'S');
        }
        // front pauldron (layered lames) with the empty arm socket below
        g.blob(15.0, 30.0 + b, 12.0, 10.5, 'S');
        for k in 0..3 {
            let y = 30.0 + b + k as f32 * 3.5;
            g.crack(&[(4, y as i32 + 1), (14, y as i32 + 3), (26, y as i32 + 1)], 'B');
        }
        g.radial(12.0, 42.0 + b, 3.5, 3.0, 'E', 0.0, 0.0);
        g.radial(12.0, 42.0 + b, 2.0, 1.6, 'g', 0.9, 0.5);
        g.radial(66.0, 39.0 + b, 2.6, 2.4, 'E', 0.0, 0.0);
        // rivets
        for (x, y) in [(22, 30), (25, 40), (53, 30), (54, 44), (31, 58), (47, 58), (20, 26), (58, 26)] {
            g.set(x, y + bi, 'B');
        }
        // frost on everything that faces up
        rime(&mut g, 's', 0.07, 17);
        rime(&mut g, 'S', 0.11, 18);
        rime(&mut g, 'b', 0.08, 19);
        for (x, y, l) in [(6, 39, 4), (10, 40, 3), (18, 40, 5), (23, 38, 3), (57, 37, 4), (62, 38, 3), (69, 36, 4), (29, 56, 3), (44, 56, 4), (51, 55, 2), (27, 23, 3)] {
            icicle(&mut g, x, y + bi, l);
        }
        // ice floe it is frozen into
        for (x0, x1, top) in [(4.0, 22.0, 57.0), (16.0, 40.0, 59.0), (34.0, 60.0, 58.0), (54.0, 76.0, 56.0)] {
            let mid = (x0 + x1) / 2.0;
            g.poly_l(&[(x0, 70.0), (x0 + 2.0, top + 3.0), (mid, top), (x1 - 2.0, top + 4.0), (x1, 70.0)], 'i', &|x, y| 0.95 - (x - x0) / (x1 - x0) * 0.4 - (y - top) * 0.03);
        }
        for x in 2..76 {
            let top = (0..h).find(|&y| g.get(x, y) == 'i' && y > 50);
            if let Some(t) = top {
                g.setl(x, t, 'w', 0.9);
                if hash2(x, 0, 5) < 0.5 {
                    g.setl(x, t + 1, 'w', 0.6);
                }
            }
        }
        g.speckle('i', 'I', 0.05, 23);
        let mut cv = render(&g, &frost_pal(a), out_cold());
        cast(&mut cv, 39.0, cy + 9.0, 16.0, hex("#40c8f0"), if a { 0.28 } else { 0.2 });
        halo(&mut cv, 31.0, 16.0 + b, 6.0, hex("#7af0ff"), 0.35);
        // steam
        let puffs: [(f32, f32, f32); 4] = if a { [(60.0, 1.0, 2.6), (64.0, -1.0, 2.0), (50.0, 3.0, 2.0), (53.0, 0.0, 1.5)] } else { [(59.0, 1.5, 2.2), (62.0, 0.0, 2.4), (50.0, 4.0, 1.8), (52.0, 1.0, 1.8)] };
        for (x, y, r) in puffs {
            halo(&mut cv, x, y, r + 1.0, hex("#e8f4ff"), 0.6);
        }
        // aurora shimmer on the crest
        cast(&mut cv, 38.0, 3.0 + b, 7.0, hex("#40f0b0"), 0.2);
        fade_rows(&mut cv, 65, 70);
        cv
    };
    vec![make(0), make(1)]
}

fn colossus_arm() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (36i32, 32i32);
        let mut g = Grid::new(w as usize, h as usize);
        let ext = if a { 2.0 } else { 0.0 };
        // upper arm from the (off-screen) shoulder
        g.capsule(33.0, 8.0, 5.0, 23.0, 13.0, 4.5, 'S');
        g.blob(32.0, 8.0, 4.5, 4.0, 'B');
        // elbow gear
        g.gem(21.0, 15.0, 5.5, 5.5, 'b', 8, 0.0);
        g.radial(21.0, 15.0, 2.0, 2.0, 'E', 0.0, 0.0);
        // piston rods
        g.line(27, 10, 17 - ext as i32, 21, 'r');
        g.line(28, 11, 18 - ext as i32, 22, 'm');
        // forearm cannon pointing left
        let x0 = 18.0 - ext;
        g.capsule(x0, 19.0, 5.0, x0 - 11.0, 20.0, 4.4, 's');
        for k in 0..3 {
            let x = x0 - 2.0 - k as f32 * 4.0;
            g.poly(&[(x, 14.5), (x + 1.5, 14.5), (x + 1.5, 24.5), (x, 24.5)], 'B', 0.7 - k as f32 * 0.1);
        }
        // muzzle
        g.blob(x0 - 13.0, 20.0, 3.0, 5.5, 'b');
        g.radial(x0 - 14.0, 20.0, 1.8, 3.6, 'g', if a { 1.1 } else { 0.95 }, 0.4);
        rime(&mut g, 's', 0.22, 31);
        rime(&mut g, 'S', 0.22, 32);
        rime(&mut g, 'b', 0.12, 33);
        for (x, l) in [(8, 3), (12, 4), (16, 2), (22, 3), (27, 3)] {
            let xx = x - if x < 20 { ext as i32 } else { 0 };
            let top = (0..h).rev().find(|&y| g.get(xx, y) != ' ').unwrap_or(20);
            icicle(&mut g, xx, top + 1, l);
        }
        let mut cv = render(&g, &frost_pal(a), out_cold());
        halo(&mut cv, x0 - 15.0, 20.0, 6.0, hex("#7af0ff"), if a { 0.5 } else { 0.35 });
        cv
    };
    vec![make(0), make(1)]
}

// ---------------------------------------------------------------------------
// Chapter 4 — the Hollow (outside time): violet-black, starlight, pale cyan tide-light
// ---------------------------------------------------------------------------

fn hollow_pal(alt: bool) -> Vec<(char, P)> {
    vec![
        ('v', r5(["#05030c", "#0e0820", "#1c1238", "#2e2052", "#4e3c80"])),
        ('V', r5(["#05030c", "#0e0820", "#1c1238", "#2e2052", "#4e3c80"])),
        ('p', r5(["#1a0c2c", "#3a1a5c", "#6a3a9a", "#9a6ad0", "#d0b0ff"])),
        ('t', r5(["#123a5a", "#1e7090", "#3cb0c8", "#8ae8f0", "#eaffff"])),
        ('T', r5a(["#123a5a", "#1e7090", "#3cb0c8", "#8ae8f0", "#eaffff"], 0.7)),
        ('g', r5a(["#141c44", "#243e72", "#36689e", "#5ea4d0", "#bff0ff"], 0.62)),
        ('G', r5a(["#100e34", "#1c2c5c", "#2a4c82", "#4478aa", "#8ac8e8"], 0.6)),
        ('w', r5(["#3a5a7a", "#7aa8c8", "#b8e0f0", "#e8fcff", "#ffffff"])),
        ('b', r5a(["#1c1430", "#3a2e58", "#5e5888", "#9a9cc0", "#e0ecff"], 0.8)),
        ('m', r5(["#000000", "#04020a", "#0a0518", "#140a2a", "#22123e"])),
        ('s', d(if alt { "#a8f0ff" } else { "#ffffff" })),
        ('S', d(if alt { "#ffffff" } else { "#8ab8e8" })),
        ('y', d(if alt { "#ffffff" } else { "#c8ffff" })),
        ('Y', d(if alt { "#8af0ff" } else { "#5ae0f0" })),
        ('e', d("#020108")),
        ('c', d(if alt { "#b8ffff" } else { "#6ae8f0" })),
        ('k', d("#f0d890")),
    ]
}

/// Sprinkle stars into a void material.
fn starfield(g: &mut Grid, from: char, p: f32, seed: u32) {
    for y in 0..g.h {
        for x in 0..g.w {
            if g.get(x, y) == from {
                let n = hash2(x, y, seed);
                if n < p * 0.35 {
                    g.set(x, y, 's');
                } else if n < p {
                    g.set(x, y, 'S');
                }
            }
        }
    }
}

/// Wavy tide-light currents running through a material.
fn currents(g: &mut Grid, from: char, to: char, freq: f32, phase: f32, step: i32) {
    for y in 0..g.h {
        for x in 0..g.w {
            if g.get(x, y) != from {
                continue;
            }
            let v = x as f32 + (y as f32 * freq + phase).sin() * 2.5;
            if (v.round() as i32).rem_euclid(step) == 0 && hash2(x, y / 3, 9) < 0.55 {
                let l = g.getl(x, y);
                g.setl(x, y, to, if l.is_nan() { 0.5 } else { l * 0.8 + 0.1 });
            }
        }
    }
}

fn hollow_shade() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(26, 38);
        let s = if a { 1.0 } else { 0.0 };
        // wisps streaming off the head and shoulders
        g.chain(&[(14.0, 4.0, 1.6), (17.0, 1.5 + s, 1.0), (20.0, 2.0, 0.5)], 'v');
        g.chain(&[(18.0, 10.0, 1.4), (22.0, 8.0 - s, 0.9), (24.5, 9.0, 0.4)], 'v');
        // body: tall, thin, dissolving at the feet
        g.capsule(13.0, 13.0, 4.8, 13.5, 28.0, 3.0, 'v');
        g.chain(&[(12.5, 28.0, 2.4), (11.0, 33.0, 1.6), (10.5 + s, 36.5, 0.6)], 'v');
        g.chain(&[(15.0, 28.0, 2.2), (16.0, 33.0, 1.5), (17.0 - s, 36.5, 0.6)], 'v');
        // far arm
        g.chain(&[(16.5, 12.0, 1.8), (18.0, 19.0, 1.4), (17.0, 25.0 + s, 1.0)], 'V');
        // head
        g.blob(12.0, 6.5, 4.4, 4.8, 'v');
        // near arm reaching forward with long fingers
        g.chain(&[(10.5, 12.5, 2.0), (7.0, 18.0, 1.5), (4.0, 21.0 + s, 1.2)], 'v');
        for (dx, dy) in [(-3.0, 1.0), (-3.0, 3.0), (-1.5, 4.0)] {
            g.capsule(4.0, 21.0 + s, 0.8, 4.0 + dx, 21.0 + s + dy, 0.4, 'v');
        }
        g.paint(8, 6, &["y.y", "Y.Y"]);
        starfield(&mut g, 'v', 0.06, if a { 5 } else { 6 });
        starfield(&mut g, 'V', 0.04, 7);
        let mut cv = render(&g, &hollow_pal(a), Some(hex("#3a2a6a")));
        cast(&mut cv, 3.0, 4.0, 18.0, hex("#3cb0c8"), 0.3);
        halo(&mut cv, 9.0, 6.5, 3.5, hex("#6ae8f0"), 0.35);
        cv
    };
    vec![make(0), make(1)]
}

fn echo_knight() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(32, 42);
        // spear behind
        g.line(22, 2, 22, 40, 'G');
        g.poly(&[(22.5, -1.0), (24.5, 3.0), (22.5, 6.0), (20.5, 3.0)], 't', 0.8);
        // legs
        g.chain(&[(13.0, 28.0, 2.6), (12.5, 34.0, 2.2), (12.0, 39.0, 2.0)], 'g');
        g.chain(&[(18.0, 28.0, 2.6), (18.5, 34.0, 2.2), (19.0, 39.0, 2.0)], 'G');
        g.paint(9, 39, &["ggggg"]);
        g.paint(17, 39, &["GGGGG"]);
        // far arm gripping the spear
        g.chain(&[(19.0, 15.0, 2.2), (21.5, 20.0, 1.8), (22.0, 23.0, 1.6)], 'G');
        // tabard torso
        g.capsule(15.5, 15.0, 6.0, 15.5, 24.0, 5.0, 'g');
        g.poly_l(&[(11.0, 22.0), (20.0, 22.0), (21.0, 31.0), (10.0, 31.0)], 'T', &|x, _| 0.75 - (x - 10.0) * 0.03);
        g.crack(&[(10, 22), (21, 22)], 'G');
        // pauldrons + helm with a wave-crest
        g.blob(11.0, 13.0, 4.0, 3.0, 'G');
        g.blob(20.0, 13.0, 3.6, 2.8, 'g');
        g.blob(15.0, 7.0, 4.5, 5.0, 'g');
        g.chain(&[(16.0, 3.0, 1.8), (19.0, 1.0, 1.4), (22.0, 2.5, 1.0), (23.0, 5.0, 0.6)], 't');
        g.poly(&[(10.0, 6.0), (15.0, 6.0), (15.0, 9.0), (10.5, 9.0)], 'e', 0.0);
        g.paint(11, 7, &["yy.Y"]);
        // round shield with a tide spiral, held forward
        g.blob(8.0, 21.0, 5.2, 6.4, 't');
        g.blob(8.0, 21.0, 4.2, 5.4, 'g');
        g.crack(&[(8, 21), (9, 19), (7, 18), (5, 20), (6, 23), (9, 24), (11, 21), (10, 17)], 't');
        let ghost_shift = |cv: &Canvas, a: bool| {
            // echo artefact: some scanlines slip sideways, plus a faint after-image
            let mut o = Canvas::new(cv.w, cv.h);
            for y in 0..cv.h as i32 {
                let dx = if a && (y % 7 == 3 || y % 11 == 5) { 1 } else if !a && y % 9 == 4 { -1 } else { 0 };
                for x in 0..cv.w as i32 {
                    let p = cv.get(x - dx, y);
                    if p[3] > 0 {
                        o.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                    }
                }
            }
            let mut out = Canvas::new(cv.w, cv.h);
            let off = if a { 2 } else { 1 };
            for y in 0..cv.h as i32 {
                for x in 0..cv.w as i32 {
                    let p = o.get(x - off, y);
                    if p[3] > 0 {
                        out.set(x, y, with_alpha(hex("#6ae8f0"), 0.22));
                    }
                }
            }
            out.blit(&o, 0, 0);
            out
        };
        let cv = render(&g, &hollow_pal(a), Some(with_alpha(hex("#0e1a3a"), 0.9)));
        let mut cv = ghost_shift(&cv, a);
        halo(&mut cv, 12.0, 7.0, 4.0, hex("#8af0ff"), 0.3);
        cv
    };
    vec![make(0), make(1)]
}

fn voidray() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(46, 30);
        let f = if a { 2.0 } else { 0.0 };
        // whip tail
        g.chain(&[(28.0, 15.0, 1.6), (35.0, 16.0 + f * 0.5, 1.0), (41.0, 14.0 + f, 0.6), (45.0, 12.0 + f, 0.4)], 'v');
        // wings: far (lower) then near (upper)
        g.poly_l(&[(10.0, 15.0), (20.0, 16.0), (30.0, 15.5), (25.0, 20.0), (21.0, 28.0 - f), (17.0, 22.0)], 'V', &|x, y| 0.45 - (y - 15.0) * 0.01 - (x - 10.0) * 0.006);
        g.poly_l(&[(6.0, 14.0), (14.0, 10.0), (22.0, 1.0 + f), (25.0, 4.0 + f), (31.0, 14.0), (22.0, 17.0), (10.0, 17.0)], 'v', &|x, y| 0.75 - (x - 6.0) * 0.012 - (y - 1.0) * 0.012);
        // body ridge
        g.capsule(8.0, 14.5, 3.0, 28.0, 15.0, 2.0, 'v');
        // cephalic fins curling forward
        g.chain(&[(7.0, 12.5, 1.2), (3.5, 11.0, 0.9), (2.5, 13.0, 0.6)], 'p');
        g.chain(&[(7.0, 16.5, 1.2), (3.5, 18.0, 0.9), (2.5, 16.5, 0.6)], 'p');
        // glowing leading edges
        g.crack(&[(7, 13), (14, 9), (22, 1 + f as i32)], 't');
        g.crack(&[(11, 17), (17, 22), (21, 28 - f as i32)], 't');
        g.crack(&[(10, 14), (27, 15)], 'p');
        g.paint(7, 14, &["y"]);
        starfield(&mut g, 'v', 0.09, if a { 11 } else { 12 });
        starfield(&mut g, 'V', 0.05, 13);
        let mut cv = render(&g, &hollow_pal(a), Some(hex("#24143e")));
        cast(&mut cv, 14.0, 9.0, 10.0, hex("#3cb0c8"), 0.15);
        let tw: [(i32, i32); 2] = if a { [(4, 4), (38, 24)] } else { [(8, 3), (40, 22)] };
        for (x, y) in tw {
            twinkle(&mut cv, x, y, "#ffffff", "#8ae8f0", false);
        }
        cv
    };
    vec![make(0), make(1)]
}

fn time_eater() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(38, 34);
        let o = if a { 1.5 } else { 0.0 };
        // stubby tendrils it shuffles on
        for (x, l) in [(10.0, -1.0), (16.0, 0.0), (23.0, 1.0), (29.0, 0.5)] {
            g.capsule(x, 26.0, 2.4, x + l + if a { 0.5 } else { -0.5 }, 32.0, 1.0, 'V');
        }
        // body
        g.blob(20.0, 17.0, 15.0, 12.5, 'v');
        g.blob(26.0, 9.0, 6.0, 4.5, 'v');
        // eyes scattered over the crown
        let eyes = [(22, 6), (27, 5), (31, 8), (18, 9), (33, 13)];
        for (i, (x, y)) in eyes.iter().enumerate() {
            g.blob(*x as f32 + 0.5, *y as f32 + 0.5, 1.6, 1.4, 'p');
            if !(a && i % 2 == 0) {
                g.set(*x, *y, 'y');
            }
        }
        // the maw: most of the front of it
        g.blob(13.0, 18.5, 11.0, 7.5 + o, 'p');
        g.radial(13.0, 18.5, 9.5, 6.0 + o, 'm', 0.6, 0.25);
        // teeth rings (pale, uneven)
        for i in 0..7 {
            let x = 5 + i * 3;
            let up = 13 - o as i32 + if i == 0 || i == 6 { 1 } else { 0 };
            g.paint(x, up, &["ww", ".w"]);
            let dn = 23 + o as i32 - if i == 0 || i == 6 { 1 } else { 0 };
            g.paint(x + 1, dn, &["w.", "ww"]);
        }
        // swallowed clock-hands and a gear tumbling into the dark
        g.crack(&[(9, 17), (14, 20)], 'k');
        g.crack(&[(12, 16), (13, 19)], 'k');
        g.paint(17, 17, &[".k.", "k.k", ".k."]);
        starfield(&mut g, 'm', 0.1, if a { 3 } else { 4 });
        starfield(&mut g, 'v', 0.04, 8);
        let mut cv = render(&g, &hollow_pal(a), Some(hex("#05030c")));
        cast(&mut cv, 30.0, 4.0, 10.0, hex("#9a6ad0"), 0.15);
        for (x, y) in eyes {
            if cv.get(x, y)[0] > 150 {
                halo(&mut cv, x as f32 + 0.5, y as f32 + 0.5, 2.5, hex("#8ae8f0"), 0.3);
            }
        }
        cv
    };
    vec![make(0), make(1)]
}

fn bell_wraith() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let mut g = Grid::new(30, 38);
        let s = if a { 1.0 } else { -1.0 };
        // ghostly shroud trailing from the rim
        for (i, x) in [7.0f32, 11.0, 15.0, 19.0, 23.0].iter().enumerate() {
            let sw = if i % 2 == 0 { s } else { -s };
            let len = [9.0, 13.0, 15.0, 12.0, 8.0][i];
            g.chain(&[(*x, 21.0, 2.4), (x + sw, 21.0 + len * 0.6, 1.6), (x + sw * 0.5 + 1.0, 21.0 + len, 0.5)], 'T');
        }
        // hanging loop
        g.paint(13, 0, &[".bb.", "b..b", ".bb."]);
        // bell: rounded crown then a flared lip
        g.blob(15.0, 9.0, 6.5, 6.5, 'b');
        g.poly_l(&[(8.5, 9.0), (21.5, 9.0), (23.0, 16.0), (26.0, 21.0), (4.0, 21.0), (7.0, 16.0)], 'b', &|x, y| {
            let nx = ((x - 15.0) / (6.5 + (y - 9.0) * 0.8)).clamp(-1.0, 1.0);
            shade_n(nx * 0.9, -0.1)
        });
        g.poly(&[(3.5, 20.0), (26.5, 20.0), (26.0, 22.5), (4.0, 22.5)], 'b', 0.7);
        g.crack(&[(6, 18), (24, 18)], 'p');
        // crack with tide-light leaking out
        g.crack(&[(17, 4), (16, 8), (18, 11), (17, 14)], 'c');
        // wailing face in the bell mouth
        g.poly(&[(8.0, 22.0), (22.0, 22.0), (19.0, 25.5), (11.0, 25.5)], 'm', 0.2);
        g.paint(10, 22, &["y.....y", "Y.....Y"]);
        g.paint(13, 24, &[if a { ".e." } else { "eee" }]);
        let mut cv = render(&g, &hollow_pal(a), Some(with_alpha(hex("#1a0c2c"), 0.9)));
        halo(&mut cv, 15.0, 23.0, 7.0, hex("#6ae8f0"), 0.25);
        halo(&mut cv, 17.0, 9.0, 3.0, hex("#8af0ff"), 0.3);
        // ghost-notes drifting away (a soundless ring)
        let ring: [(i32, i32); 3] = if a { [(2, 9), (27, 5), (1, 15)] } else { [(3, 7), (28, 8), (2, 13)] };
        for (x, y) in ring {
            twinkle(&mut cv, x, y, "#e8faff", "#6ae8f0", false);
        }
        cv
    };
    vec![make(0), make(1)]
}

fn hollow_tide() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (90i32, 78i32);
        let mut g = Grid::new(w as usize, h as usize);
        let o = if a { 2.0 } else { 0.0 };
        let sw = if a { 1.0 } else { 0.0 };
        // water pouring off the sides into the void sea
        g.chain(&[(16.0, 48.0, 5.0), (9.0, 58.0, 3.5), (6.0 + sw, 66.0, 2.6), (5.0, 72.0, 2.0)], 'V');
        g.chain(&[(74.0, 48.0, 5.0), (81.0, 58.0, 3.5), (84.0 - sw, 66.0, 2.6), (85.0, 72.0, 2.0)], 'V');
        // crown of tides: curling wave-crests rising from the brow
        for i in 0..7 {
            let k = (i as f32 - 3.0).abs();
            let bx = 15.0 + i as f32 * 10.0;
            let by = 24.0 + k * k * 0.9;
            let hh = 22.0 - k * 3.4;
            let tip = (bx - 6.0 - sw * if i % 2 == 0 { 1.0 } else { -0.5 }, by - hh + 2.0);
            g.chain(&[(bx + 2.0, by + 3.0, 5.0), (bx, by - hh * 0.55, 3.2), (bx - 2.5, by - hh, 2.2), (tip.0, tip.1, 1.4), (tip.0 - 0.5, tip.1 + 3.0, 0.6)], 'V');
            g.chain(&[(bx - 0.5, by - hh * 0.5, 1.2), (bx - 1.5, by - hh + 0.5, 1.6), (tip.0, tip.1, 1.1)], 't');
            g.setl(tip.0 as i32, tip.1 as i32 - 1, 'w', 0.95);
            g.setl(tip.0 as i32 - 1, tip.1 as i32, 'w', 0.8);
            g.setl((bx - 2.0) as i32, (by - hh) as i32 - 1, 'w', 0.9);
        }
        // the vast face of dark water
        g.blob(45.0, 44.0, 33.0, 27.0, 'v');
        g.blob(23.0, 55.0, 12.0, 12.0, 'v');
        g.blob(67.0, 55.0, 12.0, 12.0, 'v');
        // tide-light currents threading through it
        g.curve('v', 1.5, 0.0);
        currents(&mut g, 'v', 'T', 0.22, if a { 0.8 } else { 0.0 }, 11);
        currents(&mut g, 'V', 't', 0.35, if a { 0.8 } else { 0.0 }, 7);
        g.speckle('T', 'v', 0.2, if a { 2 } else { 3 });
        // brows and eye hollows (three-quarter view, facing left)
        g.capsule(15.0, 28.0, 2.6, 40.0, 35.0, 3.8, 'V');
        g.capsule(49.0, 35.0, 3.6, 73.0, 28.0, 2.4, 'V');
        g.curve('V', 1.4, 0.0);
        g.crack(&[(15, 26), (40, 32)], 'p');
        g.crack(&[(49, 32), (73, 26)], 'p');
        g.poly(&[(19.0, 37.0), (26.0, 33.0), (36.0, 35.0), (39.0, 39.0), (31.0, 43.0), (22.0, 41.0)], 'm', 0.3);
        g.poly(&[(51.0, 38.0), (57.0, 34.5), (67.0, 35.0), (70.0, 38.0), (63.0, 42.0), (55.0, 41.5)], 'm', 0.3);
        g.radial(28.5, 38.0, 3.0, 3.4, 't', 1.2, 0.6);
        g.radial(60.0, 38.0, 2.6, 3.0, 't', 1.2, 0.6);
        g.paint(28, 37, &["y", "y"]);
        g.paint(59, 37, &["y", "y"]);
        // nose bridge
        g.crack(&[(44, 36), (42, 45), (45, 47)], 'V');
        // the maw: a starry abyss rimmed with foam fangs
        g.blob(43.0, 57.0, 24.0, 9.0 + o, 'p');
        g.radial(43.0, 57.0, 22.0, 7.5 + o, 'm', 0.5, 0.15);
        let oi = o as i32;
        for i in 0..10 {
            let x = 24 + i * 4;
            let k = (i as f32 - 4.5).abs();
            let len = 4 - (k / 2.0) as i32;
            let top = 50 - oi + (k * 0.5) as i32;
            for j in 0..len.max(1) {
                g.setl(x, top + j, 'w', 0.95 - j as f32 * 0.2);
                if j < len - 1 {
                    g.setl(x + 1, top + j, 'w', 0.6);
                }
            }
            if i < 9 {
                let bot = 64 + oi - (k * 0.5) as i32;
                for j in 0..(len - 1).max(1) {
                    g.setl(x + 2, bot - j, 'w', 0.7 + j as f32 * 0.1);
                }
            }
        }
        starfield(&mut g, 'm', 0.12, if a { 21 } else { 22 });
        starfield(&mut g, 'v', 0.03, if a { 23 } else { 24 });
        // the void sea it rises from
        for y in 68..h {
            for x in 0..w {
                let e = ((x as f32 + 0.5 - 45.0).abs() / 45.0).powi(6) * 7.0;
                let wave = ((x as f32 * 0.3 + if a { 1.2 } else { 0.0 }).sin() * 1.2).round() as i32 + e as i32;
                if y >= 69 + wave {
                    let lv = 0.4 - (y - 69) as f32 * 0.03;
                    let ch = if y == 69 + wave || (hash2(x / 3, y, if a { 7 } else { 8 }) < 0.08) { 't' } else { 'v' };
                    g.setl(x, y, ch, lv + if ch == 't' { 0.3 } else { 0.0 });
                }
            }
        }
        let mut cv = render(&g, &hollow_pal(a), None);
        let mut ol = Canvas::new(w as usize, h as usize);
        ol.blit(&cv, 0, 0);
        ol.outline(hex("#05030c"));
        for y in 0..68 {
            for x in 0..w {
                let p = ol.get(x, y);
                if cv.get(x, y)[3] == 0 && p[3] > 0 {
                    cv.set(x, y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                }
            }
        }
        // starlight rim from the upper left, glow from the eyes
        cast(&mut cv, 18.0, 14.0, 30.0, hex("#3cb0c8"), 0.16);
        cast(&mut cv, 43.0, 4.0, 22.0, hex("#9a6ad0"), 0.14);
        let eg = if a { 0.5 } else { 0.38 };
        cast(&mut cv, 28.5, 38.0, 8.0, hex("#6ae8f0"), eg * 0.5);
        cast(&mut cv, 60.0, 38.0, 7.0, hex("#6ae8f0"), eg * 0.5);
        halo(&mut cv, 45.0, 6.0, 10.0, hex("#8ae8f0"), 0.12);
        let tw: [(i32, i32, bool); 6] = if a {
            [(4, 10, true), (86, 16, false), (45, 2, true), (2, 40, false), (88, 44, true), (30, 6, false)]
        } else {
            [(6, 14, false), (84, 10, true), (44, 1, false), (3, 34, true), (87, 40, false), (60, 4, true)]
        };
        for (x, y, big) in tw {
            twinkle(&mut cv, x, y, "#ffffff", "#8ae8f0", big);
        }
        fade_rows(&mut cv, 72, 78);
        cv
    };
    vec![make(0), make(1)]
}

fn hollow_hand() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (36i32, 38i32);
        let mut g = Grid::new(w as usize, h as usize);
        let c = if a { 1.5 } else { 0.0 };
        // forearm surging up out of the void
        g.chain(&[(20.0, 38.0, 5.5), (19.0, 28.0, 4.5), (18.0, 22.0, 5.0)], 'v');
        // palm
        g.blob(16.0, 17.0, 7.0, 6.0, 'v');
        // fingers (claws reaching forward and up)
        let fingers: [[(f32, f32, f32); 4]; 4] = [
            [(11.0, 14.0, 2.3), (6.5, 10.0, 1.9), (3.5 + c, 6.0 + c, 1.3), (2.0 + c * 1.5, 3.0 + c * 1.5, 0.6)],
            [(14.0, 12.0, 2.4), (11.0, 6.5, 2.0), (9.5 + c * 0.5, 3.0 + c, 1.3), (8.5 + c, 1.0 + c * 1.5, 0.6)],
            [(18.0, 12.0, 2.3), (18.0, 6.5, 1.9), (18.5 - c * 0.3, 3.0 + c, 1.2), (19.0, 1.0 + c * 1.5, 0.6)],
            [(21.0, 14.0, 2.0), (24.5, 9.5, 1.6), (26.5 - c * 0.5, 7.0 + c, 1.0), (28.0 - c, 5.0 + c * 1.5, 0.5)],
        ];
        for (i, f) in fingers.iter().enumerate() {
            g.chain(f, if i == 3 { 'V' } else { 'v' });
            let t = f[3];
            g.setl(t.0 as i32, t.1 as i32, 'w', 0.9);
            g.setl(t.0 as i32 + if i < 2 { 1 } else { 0 }, t.1 as i32 + 1, 'w', 0.6);
        }
        g.chain(&[(12.0, 20.0, 2.6), (7.0, 20.5, 2.0), (3.5 + c * 0.5, 18.5 - c * 0.3, 1.1)], 'v');
        g.setl((3.0 + c * 0.5) as i32, (18.0 - c * 0.3) as i32, 'w', 0.9);
        // knuckle ridges + currents
        g.crack(&[(10, 15), (13, 12), (17, 11), (21, 13)], 'p');
        currents(&mut g, 'v', 't', 0.4, if a { 1.0 } else { 0.0 }, 6);
        g.speckle('t', 'v', 0.3, 4);
        starfield(&mut g, 'v', 0.05, if a { 31 } else { 32 });
        // void pool
        for y in 33..h {
            for x in 4..32 {
                let dx = (x as f32 + 0.5 - 19.0) / 14.0;
                let dy = (y as f32 + 0.5 - 35.5) / 2.6;
                if dx * dx + dy * dy <= 1.0 && g.get(x, y) == ' ' {
                    let ring = (dx * dx + dy * dy - if a { 0.55 } else { 0.35 }).abs() < 0.12;
                    g.setl(x, y, if ring { 't' } else { 'V' }, 0.35);
                }
            }
        }
        let mut cv = render(&g, &hollow_pal(a), Some(hex("#05030c")));
        cast(&mut cv, 4.0, 2.0, 22.0, hex("#3cb0c8"), 0.18);
        cast(&mut cv, 26.0, 4.0, 12.0, hex("#9a6ad0"), 0.14);
        // drips falling from the fingertips
        let drips: [(i32, i32); 3] = if a { [(4, 11), (10, 8), (27, 11)] } else { [(3, 9), (9, 6), (28, 9)] };
        for (x, y) in drips {
            cv.set(x, y, with_alpha(hex("#8ae8f0"), 0.85));
        }
        fade_rows(&mut cv, 35, 38);
        cv
    };
    vec![make(0), make(1)]
}

// ---------------------------------------------------------------------------
// Optional bosses
// ---------------------------------------------------------------------------

fn glass_matriarch() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (58i32, 50i32);
        let mut g = Grid::new(w as usize, h as usize);
        let b = if a { -1.0 } else { 0.0 };
        let gy = 48.0;
        let lift = if a { 1.5 } else { 0.0 };
        // leg: (root, knee, foot)
        let legs_far = [
            ((19.0, 28.0), (9.0, 15.0), (4.0, gy - 1.0)),
            ((22.0, 28.0), (17.0, 13.0), (14.0, gy - 1.0)),
            ((27.0, 28.0), (44.0, 9.0), (47.0, gy - 1.0)),
            ((30.0, 27.0), (54.0, 15.0), (57.0, gy - 1.0)),
        ];
        let legs_near = [
            ((16.0, 31.0), (6.0, 21.0 - lift), (1.0, gy - lift * 2.0)),
            ((19.0, 32.0), (12.0, 25.0), (9.0, gy)),
            ((26.0, 33.0), (37.0, 33.0), (42.0, gy)),
            ((29.0, 32.0), (50.0, 30.0), (55.0, gy)),
        ];
        for (r, k, f) in legs_far {
            g.chain(&[(r.0, r.1 + b, 2.4), (k.0, k.1 + b, 1.8), (f.0, f.1, 0.7)], 'O');
        }
        // abdomen: faceted black glass, studded with ember crystals
        g.gem(40.0, 24.0 + b, 13.0, 11.0, 'o', 9, 0.3);
        let shards: [(f32, f32, f32, f32); 7] = [
            (36.0, 16.0, -4.0, 12.0),
            (41.0, 14.0, 0.0, 14.0),
            (46.0, 15.0, 4.0, 11.0),
            (50.0, 19.0, 7.0, 8.0),
            (33.0, 19.0, -6.0, 7.0),
            (44.0, 18.0, 2.0, 7.0),
            (52.0, 25.0, 6.0, 5.0),
        ];
        for (i, (x, y, dx, len)) in shards.iter().enumerate() {
            let (x, y) = (*x, *y + b);
            let n = (dx * dx + len * len).sqrt();
            let (ux, uy) = (dx / n, -len / n);
            let (px, py) = (-uy, ux);
            let wd = if i < 4 { 2.4 } else { 1.6 };
            let tip = (x + dx, y - len);
            let mid = (x + ux * n * 0.35, y + uy * n * 0.35);
            // two facets: lit left half, darker right half
            g.poly(&[(x, y), (mid.0 - px * wd, mid.1 - py * wd), tip], 'g', 0.9);
            g.poly(&[(x, y), tip, (mid.0 + px * wd, mid.1 + py * wd)], 'g', 0.55);
        }
        // cephalothorax + head
        g.gem(22.0, 28.0 + b, 9.0, 7.0, 'O', 7, 0.0);
        g.gem(13.0, 28.0 + b, 6.0, 5.5, 'o', 6, 0.4);
        // chelicerae / fangs
        g.chain(&[(10.0, 31.0 + b, 2.0), (7.5, 35.0 + b, 1.4), (8.5, 37.5 + b, 0.6)], 'o');
        g.chain(&[(13.0, 32.0 + b, 1.8), (11.0, 36.0 + b, 1.2), (12.0, 38.0 + b, 0.5)], 'O');
        g.curve('o', 2.3, 0.0);
        g.curve('O', 1.9, 0.0);
        for (r, k, f) in legs_near {
            g.chain(&[(r.0, r.1 + b, 2.6), (k.0, k.1 + b, 2.0), (f.0, f.1, 0.8)], 'K');
        }
        g.curve('K', 1.9, 0.0);
        let bi = b as i32;
        // eye cluster
        g.paint(8, 25 + bi, &["y.C", ".c.c", "C.y"]);
        // ember light in the joints + glowing seams
        for (r, k, _) in legs_near.iter().chain(legs_far.iter()) {
            g.set(k.0 as i32, (k.1 + b) as i32, 'C');
            g.set(r.0 as i32, (r.1 + b) as i32 + 1, 'c');
        }
        g.crack(&[(30, 22 + bi), (38, 27 + bi), (48, 26 + bi)], 'c');
        g.crack(&[(36, 31 + bi), (44, 33 + bi)], 'c');
        g.crack(&[(18, 26 + bi), (26, 27 + bi)], 'c');
        let mut pal = ember_pal(a);
        for e in pal.iter_mut() {
            if e.0 == 'K' {
                e.1 = r5(["#07050c", "#110d1e", "#1d1832", "#2f2850", "#8c7ccc"]);
            }
        }
        let mut cv = render(&g, &pal, out());
        for (x, y, _, len) in shards.iter().take(4) {
            halo(&mut cv, x + 0.0, y - len * 0.5 + b, 5.0, hex("#ff8a20"), if a { 0.35 } else { 0.25 });
        }
        cast(&mut cv, 42.0, 14.0 + b, 14.0, hex("#ff6a14"), 0.18);
        halo(&mut cv, 9.5, 26.0 + b, 3.5, hex("#ffb040"), 0.35);
        for (r, k, _) in legs_near {
            halo(&mut cv, k.0, k.1 + b, 2.5, hex("#ff8a20"), 0.35);
            let _ = r;
        }
        let sp: [(i32, i32); 3] = if a { [(34, 1), (55, 8), (28, 6)] } else { [(37, 0), (53, 11), (30, 9)] };
        for (x, y) in sp {
            dot(&mut cv, x, y, "#ffd060");
        }
        cv
    };
    vec![make(0), make(1)]
}

fn lamp_specter() -> Vec<Canvas> {
    let make = |fr: usize| {
        let a = fr == 1;
        let (w, h) = (38i32, 50i32);
        let mut g = Grid::new(w as usize, h as usize);
        let s = if a { 1.0 } else { -1.0 };
        // tattered oilskin coat trailing into nothing
        g.poly_l(
            &[(12.0, 19.0), (25.0, 18.0), (28.0, 28.0), (30.0, 37.0), (26.0, 40.0), (13.0, 40.0), (11.0, 30.0)],
            'o',
            &|x, y| 0.72 - (x - 11.0) * 0.016 - (y - 18.0) * 0.004,
        );
        for (i, x) in [14.0f32, 18.0, 22.0, 26.0, 29.0].iter().enumerate() {
            let sw = if i % 2 == 0 { s } else { -s };
            let len = [7.0, 9.0, 8.0, 6.0, 5.0][i];
            g.chain(&[(*x, 37.0, 2.2), (x + sw * 0.8 + 1.0, 37.0 + len * 0.6, 1.4), (x + sw * 0.5 + 2.0, 37.0 + len, 0.5)], 'o');
        }
        g.crack(&[(17, 22), (16, 31), (17, 40)], 'u');
        g.crack(&[(23, 21), (25, 31), (26, 39)], 'u');
        // coat buttons
        for y in [24, 28, 32] {
            g.set(14, y, 'b');
        }
        // far arm hanging
        g.chain(&[(24.0, 20.0, 2.0), (26.0, 26.0, 1.7), (25.5, 30.0, 1.4)], 'O');
        // head: translucent pale face, frosted beard
        g.blob(16.0, 13.5, 4.2, 4.6, 'q');
        g.blob(15.5, 18.5, 3.2, 2.2, 'r');
        g.paint(12, 13, &["m..m"]);
        g.paint(12, 14, &["E.E"]);
        g.paint(12, 15, &["c"]);
        // sou'wester hat: rounded crown, brim with the long flap at the back
        g.blob(18.0, 8.0, 4.6, 3.4, 'o');
        g.poly_l(&[(10.0, 10.0), (24.0, 9.5), (29.0, 13.0), (29.5, 16.0), (25.0, 13.5), (10.5, 12.0)], 'o', &|x, _| 0.8 - (x - 10.0) * 0.02);
        // near arm reaching forward with the dead lantern
        g.chain(&[(14.0, 20.0, 2.4), (10.0, 25.0, 2.0), (8.0, 27.0, 1.8)], 'o');
        g.blob(7.0, 28.0, 1.6, 1.5, 'q');
        g.line(6, 29, 6, 31, 'm');
        g.poly(&[(4.0, 31.0), (9.0, 31.0), (10.0, 33.0), (3.0, 33.0)], 'm', 0.7);
        g.poly_l(&[(3.0, 33.0), (10.0, 33.0), (10.0, 40.0), (3.0, 40.0)], 'j', &|x, _| 0.6 - (x - 3.0) * 0.04);
        g.radial(6.5, 36.5, 2.2, 2.6, 'g', if a { 0.8 } else { 0.65 }, 0.3);
        g.crack(&[(3, 33), (3, 40)], 'm');
        g.crack(&[(10, 33), (10, 40)], 'm');
        g.poly(&[(2.0, 40.0), (11.0, 40.0), (10.0, 42.0), (3.0, 42.0)], 'm', 0.5);
        rime(&mut g, 'o', 0.1, 51);
        rime(&mut g, 'm', 0.12, 52);
        icicle(&mut g, 11, 12, 2);
        icicle(&mut g, 4, 42, 2);
        icicle(&mut g, 9, 42, 3);
        let mut pal = frost_pal(a);
        pal.push(('o', r5a(["#24263a", "#45475a", "#6e6c66", "#9c987c", "#cfcdb4"], 0.88)));
        pal.push(('O', r5a(["#181a2a", "#2c2e42", "#46485a", "#646670", "#84868e"], 0.8)));
        pal.push(('q', r5a(["#3a5a8a", "#6a90c0", "#a8cce8", "#dceefa", "#ffffff"], 0.78)));
        let mut cv = render(&g, &pal, Some(with_alpha(hex("#0e1226"), 0.9)));
        cast(&mut cv, 6.5, 36.5, 10.0, hex("#4a9ae0"), 0.22);
        halo(&mut cv, 6.5, 37.0, 7.0, hex("#7ac8ff"), if a { 0.35 } else { 0.25 });
        halo(&mut cv, 13.0, 13.0, 3.0, hex("#a8e0ff"), 0.25);
        // cold light leaking down from the lantern
        let drips: [(i32, i32); 3] = if a { [(5, 45), (8, 47), (6, 49)] } else { [(5, 44), (8, 46), (7, 48)] };
        for (x, y) in drips {
            cv.set(x, y, with_alpha(hex("#8ad0ff"), 0.85));
        }
        fade_rows(&mut cv, 42, 50);
        cv
    };
    vec![make(0), make(1)]
}
