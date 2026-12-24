//! Procedural tile art. Maps are pre-rendered into 4 animation-frame textures.
//!
//! Pipeline (see `render_canvases`):
//!   1. every cell gets a *ground char* (objects/features look at their neighbours),
//!   2. soft terrains (grass, dirt, sand, rock, cave floor, water) are classified per
//!      pixel through a domain-warped lookup, so borders between them are organic,
//!   3. ground is shaded with smooth noise + ordered dithering, then decorated,
//!   4. walls, roofs and cliffs cast soft shadows to the lower right,
//!   5. buildings / cliffs / features are painted on top,
//!   6. water (depth gradient, surf, ripples, caustics) and waterfalls are animated per frame.
use crate::engine::gfx::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Present,
    Past,
    Kelp,
    Cave,
    Shrine,
    Interior,
    Overworld,
    // Chapter 2-4 environments (see docs/chapters-2-4-design.md)
    Ember,
    EmberCave,
    Frost,
    FrostCave,
    Hollow,
    // Chapter 2-4 world maps (Overworld style and scale, era looks)
    EmberWorld,
    FrostWorld,
    HollowWorld,
}

impl Theme {
    /// The small-scale maps that connect a chapter's places.
    pub fn is_world_map(self) -> bool {
        matches!(self, Theme::Overworld | Theme::EmberWorld | Theme::FrostWorld | Theme::HollowWorld)
    }
}

// ============================================================== palettes

#[derive(Clone)]
struct Pal {
    grass: [Color; 5],
    dirt: [Color; 4],
    sand: [Color; 4],
    rock: [Color; 5],
    leaf: [Color; 5],
    water: [Color; 5],
    cave: [Color; 4],
    trunk: [Color; 4],
    moss: [Color; 3],
    stone: [Color; 5],
    foam: Color,
    ink: Color,
}

fn c5(a: [&str; 5]) -> [Color; 5] {
    a.map(hex)
}
fn c4(a: [&str; 4]) -> [Color; 4] {
    a.map(hex)
}
fn c3(a: [&str; 3]) -> [Color; 3] {
    a.map(hex)
}

fn pal(theme: Theme) -> Pal {
    let present = Pal {
        grass: c5(["#1d5236", "#2c7339", "#46963f", "#6ab64a", "#a6da66"]),
        dirt: c4(["#6e4a30", "#9a6c44", "#bc8e5c", "#d8b07a"]),
        sand: c4(["#c0a06a", "#dcc088", "#ecd6a2", "#faeec8"]),
        rock: c5(["#2a2636", "#4a4456", "#716a76", "#9c9494", "#cac2b4"]),
        leaf: c5(["#123a2c", "#1e5c36", "#33843c", "#5aab48", "#98d462"]),
        water: c5(["#66d6cc", "#3cb2d4", "#2a88c8", "#2162a8", "#1a3e7c"]),
        cave: c4(["#4a4448", "#635a5a", "#7e7470", "#9a8e86"]),
        trunk: c4(["#2e1c16", "#553424", "#7c5032", "#a2724a"]),
        moss: c3(["#2c6a3a", "#4a9440", "#80c054"]),
        stone: c5(["#3e3a44", "#625c64", "#8a8384", "#b2aaa4", "#d8d0c4"]),
        foam: hex("#f2fcff"),
        ink: hex("#1a1c2c"),
    };
    match theme {
        Theme::EmberWorld => pal(Theme::Ember),
        Theme::FrostWorld => pal(Theme::Frost),
        Theme::HollowWorld => pal(Theme::Hollow),
        Theme::Present | Theme::Interior => present,
        // ---- Chapter 2: volcanic isle (year 88)
        Theme::Ember => Pal {
            grass: c5(["#1a1418", "#2a2024", "#3c2e2e", "#54403a", "#745646"]),
            dirt: c4(["#3a1c16", "#5a2c20", "#7c402c", "#a05a3a"]),
            sand: c4(["#16161e", "#24242e", "#363642", "#50505e"]),
            rock: c5(["#0c0a10", "#1c181e", "#2e282e", "#463e42", "#6a5e5c"]),
            leaf: c5(["#3a0c10", "#681a18", "#9c2c1c", "#d04e22", "#f6943a"]),
            water: c5(["#4a8a8a", "#2a6068", "#1c4250", "#132c3a", "#0a1824"]),
            cave: c4(["#1a1416", "#282022", "#382c2c", "#4a3a36"]),
            trunk: c4(["#0a0708", "#1c1414", "#30221e", "#4a3428"]),
            moss: c3(["#3a2a22", "#5e4030", "#86603e"]),
            stone: c5(["#1a181e", "#2c2a32", "#44404a", "#625c64", "#8a8286"]),
            foam: hex("#c8d4cc"),
            ink: hex("#0a0608"),
        },
        Theme::EmberCave => Pal {
            grass: c5(["#120c0e", "#20161a", "#302224", "#44302e", "#5e4036"]),
            dirt: c4(["#2c1410", "#482218", "#683424", "#8a4a30"]),
            sand: c4(["#241e22", "#342c30", "#4a3e40", "#625456"]),
            rock: c5(["#08050a", "#181014", "#2a1e20", "#40302e", "#62483e"]),
            leaf: c5(["#3a0c10", "#681a18", "#9c2c1c", "#d04e22", "#f6943a"]),
            water: c5(["#8ae8cc", "#44b4a4", "#2a8282", "#1e5a64", "#143a46"]),
            cave: c4(["#18100f", "#261a18", "#362622", "#4a342c"]),
            trunk: c4(["#0a0708", "#1c1414", "#30221e", "#4a3428"]),
            moss: c3(["#4a2014", "#8a3a18", "#d86a24"]),
            stone: c5(["#18121a", "#2c2228", "#44363a", "#644e4c", "#8a6c62"]),
            foam: hex("#d8f8ec"),
            ink: hex("#060304"),
        },
        // ---- Chapter 3: frozen sea (year 1650)
        Theme::Frost => Pal {
            grass: c5(["#7084b4", "#98aad6", "#c0cfec", "#e2eaf8", "#ffffff"]),
            dirt: c4(["#5a5870", "#787890", "#9898b0", "#b8bccc"]),
            sand: c4(["#8094c0", "#a2b6da", "#c0d2ec", "#dce8f8"]),
            rock: c5(["#1a2448", "#2e4a82", "#5280b8", "#88b8e0", "#d2f2ff"]),
            leaf: c5(["#08201f", "#103832", "#1a5246", "#2e7058", "#529272"]),
            water: c5(["#68b4cc", "#3a7ea6", "#245884", "#173a60", "#0c2040"]),
            cave: c4(["#4a5a84", "#5e72a0", "#7a90bc", "#9ab0d4"]),
            trunk: c4(["#1a1210", "#36261e", "#56402e", "#765a40"]),
            moss: c3(["#9aaed4", "#d0dcf2", "#ffffff"]),
            stone: c5(["#363a52", "#545a76", "#78809c", "#a0a8c0", "#cad2e2"]),
            foam: hex("#f4fcff"),
            ink: hex("#121a2c"),
        },
        Theme::FrostCave => Pal {
            grass: c5(["#26305a", "#364676", "#4c6496", "#7090bc", "#a6c2e2"]),
            dirt: c4(["#2a3050", "#3e4668", "#566084", "#727e9e"]),
            sand: c4(["#44547e", "#5c6e9a", "#7a8eb8", "#9cb2d4"]),
            rock: c5(["#0a1230", "#182a5a", "#2c4e88", "#4e88bc", "#9ad2f2"]),
            leaf: c5(["#08201f", "#103832", "#1a5246", "#2e7058", "#529272"]),
            water: c5(["#5ac8e0", "#2a90b8", "#1c6290", "#123e66", "#0a2242"]),
            cave: c4(["#1c2646", "#28365e", "#384a76", "#4e6692"]),
            trunk: c4(["#1a1210", "#36261e", "#56402e", "#765a40"]),
            moss: c3(["#6688c0", "#a6c8ec", "#e8f8ff"]),
            stone: c5(["#262a46", "#40486a", "#606a8e", "#8892b2", "#b6c0d8"]),
            foam: hex("#e8fcff"),
            ink: hex("#060a18"),
        },
        // ---- Chapter 4: the Hollow, outside time
        Theme::Hollow => Pal {
            grass: c5(["#100a20", "#1a1230", "#261c44", "#36295a", "#4c3c78"]),
            dirt: c4(["#262040", "#3a325e", "#524c84", "#706ca8"]),
            sand: c4(["#342c52", "#4c4472", "#686294", "#8e8ab8"]),
            rock: c5(["#08050f", "#171024", "#281e3c", "#40355a", "#655a84"]),
            leaf: c5(["#3a4478", "#5a70a8", "#86a6d2", "#bcdcf2", "#f2fcff"]),
            water: c5(["#4e3c90", "#302468", "#1e164a", "#120c30", "#07051a"]),
            cave: c4(["#140c24", "#20163a", "#2e224e", "#403466"]),
            trunk: c4(["#44426c", "#7276a4", "#a6aed0", "#dce6f6"]),
            moss: c3(["#1a5a6a", "#30a8b8", "#8af8f4"]),
            stone: c5(["#262040", "#403860", "#625a86", "#8c86ac", "#bab6d2"]),
            foam: hex("#a8fff8"),
            ink: hex("#05030a"),
        },
        Theme::Past | Theme::Overworld | Theme::Shrine => Pal {
            grass: c5(["#144c35", "#216e37", "#3a963a", "#62bc44", "#a4e062"]),
            dirt: c4(["#6a4228", "#946238", "#b8844e", "#d6a86c"]),
            sand: c4(["#c4a468", "#e0c486", "#f0daa0", "#fcf0c8"]),
            rock: if theme == Theme::Shrine {
                c5(["#141a2c", "#283250", "#424e70", "#66749a", "#94a2c0"])
            } else {
                c5(["#32282e", "#574846", "#827262", "#ac9a82", "#d4c4a2"])
            },
            leaf: c5(["#0c3828", "#165a32", "#26863a", "#4cb444", "#8ade5a"]),
            water: if theme == Theme::Overworld {
                c5(["#6ad8d0", "#3cb6d2", "#2a8ec8", "#2266ac", "#1a4282"])
            } else {
                c5(["#5ad8c8", "#34b4c8", "#2690c0", "#1e68a4", "#174478"])
            },
            cave: c4(["#4a4040", "#655852", "#82726a", "#9e8e82"]),
            trunk: c4(["#2c1a12", "#4e3020", "#764a2c", "#9c6c42"]),
            moss: c3(["#1e6234", "#3a8c3a", "#72bc4c"]),
            stone: if theme == Theme::Shrine {
                c5(["#262c44", "#46506e", "#6c7896", "#98a4be", "#c8d0e0"])
            } else {
                c5(["#3e3430", "#64564c", "#8c7c6a", "#b4a28a", "#dccaa8"])
            },
            foam: hex("#f4fcff"),
            ink: hex("#1a1822"),
        },
        Theme::Kelp => Pal {
            grass: c5(["#0f3a3a", "#17564c", "#257a5a", "#3e9e6c", "#76ca8a"]),
            dirt: c4(["#3e3434", "#5c4c42", "#7c6854", "#9c866a"]),
            sand: c4(["#8c8a72", "#aca88c", "#c8c2a4", "#e2dcc0"]),
            rock: c5(["#1a2632", "#30404c", "#4c5e66", "#728686", "#9cb0aa"]),
            leaf: c5(["#082c32", "#0f4a48", "#1a7464", "#34a280", "#74d4a8"]),
            water: c5(["#4ad2c4", "#2eaab4", "#1e84a2", "#165e86", "#0e3a62"]),
            cave: c4(["#2e3a40", "#40505a", "#566870", "#6e828a"]),
            trunk: c4(["#1c2228", "#34403e", "#4e5e56", "#6e8070"]),
            moss: c3(["#1a5a4a", "#2e8060", "#5aae7e"]),
            stone: c5(["#22303a", "#3a4c56", "#5a6e74", "#80948e", "#a8bab0"]),
            foam: hex("#e8fff8"),
            ink: hex("#0c1a1e"),
        },
        Theme::Cave => Pal {
            grass: c5(["#0e2a34", "#163e46", "#22585a", "#347868", "#529a7c"]),
            dirt: c4(["#1e1a30", "#2a2744", "#3a3658", "#4e4a6e"]),
            sand: c4(["#3e3658", "#524a70", "#686088", "#80789e"]),
            rock: c5(["#0c0a18", "#1c1830", "#2e2a4a", "#46426a", "#68648e"]),
            leaf: c5(["#082c32", "#0f4a48", "#1a7464", "#34a280", "#70d2a6"]),
            water: c5(["#3ec6cc", "#2494b4", "#1a6896", "#124476", "#0a2850"]),
            cave: c4(["#1c1a32", "#282642", "#363354", "#48446a"]),
            trunk: c4(["#14121e", "#262236", "#3a344e", "#504a66"]),
            moss: c3(["#145048", "#22786a", "#44a68a"]),
            stone: c5(["#1c1a30", "#302c4a", "#48446a", "#66628a", "#8e8aac"]),
            foam: hex("#d8fcff"),
            ink: hex("#08070f"),
        },
    }
}

const FLOWERS: [&str; 5] = ["#fff8f0", "#ffd84a", "#ff7aa8", "#8ab8ff", "#ff5a4a"];

/// World-map themes (small-scale peaks, tree clumps, chunky coasts).
fn is_world(th: Theme) -> bool {
    matches!(th, Theme::Overworld | Theme::EmberWorld | Theme::FrostWorld | Theme::HollowWorld)
}
/// The era a world-map theme belongs to (all other themes map to themselves).
fn era_of(th: Theme) -> Theme {
    match th {
        Theme::EmberWorld => Theme::Ember,
        Theme::FrostWorld => Theme::Frost,
        Theme::HollowWorld => Theme::Hollow,
        t => t,
    }
}

fn is_ember(th: Theme) -> bool {
    matches!(th, Theme::Ember | Theme::EmberCave)
}
fn is_frost(th: Theme) -> bool {
    matches!(th, Theme::Frost | Theme::FrostCave)
}
fn is_hollow(th: Theme) -> bool {
    th == Theme::Hollow
}
/// Chapter 2-4 environments.
fn is_new(th: Theme) -> bool {
    is_ember(th) || is_frost(th) || is_hollow(th)
}

/// Flower colours per age (fire-blooms, frost-flowers, tide-light buds).
fn flowers(th: Theme) -> [Color; 5] {
    let f = match th {
        Theme::Ember | Theme::EmberCave => ["#ff6a2a", "#ffb03a", "#e8382a", "#ffe070", "#ff8a5a"],
        Theme::Frost | Theme::FrostCave => ["#ffffff", "#c8f0ff", "#8ad0ff", "#e4d8ff", "#a8ecf4"],
        Theme::Hollow => ["#7af0f0", "#c0a8ff", "#f0f0ff", "#5ad0e0", "#e8b0ff"],
        _ => FLOWERS,
    };
    f.map(hex)
}

/// Ramp for grass-like vegetation (tufts, tall grass, reeds): dead grass, frosted grass, crystal grass.
fn veg(th: Theme, p: &Pal) -> [Color; 5] {
    match th {
        Theme::Ember | Theme::EmberCave => c5(["#22150e", "#3e2a1a", "#624226", "#8a6034", "#b4854a"]),
        Theme::Frost | Theme::FrostCave => c5(["#1e2c30", "#3a4e50", "#64787a", "#a4b8c0", "#eef8ff"]),
        Theme::Hollow => c5(["#1a163a", "#302e66", "#4a5896", "#76a0d0", "#c4f4ff"]),
        _ => p.grass,
    }
}

/// Molten rock ramp, crust → white-hot.
fn lava_ramp() -> [Color; 6] {
    [hex("#2a0806"), hex("#6a1408"), hex("#b8300c"), hex("#ec6a14"), hex("#ffb436"), hex("#fff2a8")]
}

/// Glossy sea-ice ramp.
fn ice_ramp(th: Theme) -> [Color; 5] {
    if th == Theme::FrostCave {
        c5(["#1a3466", "#2e5a92", "#4c88bc", "#84bee0", "#d6f6ff"])
    } else {
        c5(["#2e5c8e", "#4a84b6", "#78b0d8", "#acd8f0", "#eafcff"])
    }
}

/// Shrine/forge-stone ramp and its (accent, dark accent) inlay colours.
fn shrine_cols(th: Theme) -> ([Color; 5], Color, Color) {
    match th {
        Theme::Ember | Theme::EmberCave => (c5(["#140e10", "#2a1e1e", "#443030", "#664840", "#8e6a54"]), hex("#ffa040"), hex("#a8401a")),
        Theme::Frost | Theme::FrostCave => (c5(["#2a3c6a", "#46649a", "#6a92c4", "#9cc4e4", "#d4f0ff"]), hex("#c4fcff"), hex("#3a8ac0")),
        Theme::Hollow => (c5(["#140e26", "#261c44", "#3c2e66", "#5c4c8c", "#8a7cb8"]), hex("#7af4f0"), hex("#2a8a9a")),
        Theme::Cave => (c5(["#2a2c48", "#444a6c", "#646c8c", "#8a92ae", "#b4bccc"]), hex("#46c8c4"), hex("#2a6a80")),
        _ => (c5(["#3a4260", "#5c6684", "#7c88a4", "#a2acc4", "#ccd2e0"]), hex("#46c8c4"), hex("#2a6a80")),
    }
}

// ============================================================== public predicates

pub fn is_water(c: char) -> bool {
    matches!(c, '~' | '=' | 'y')
}

pub fn solid(c: char) -> bool {
    matches!(
        c,
        '~' | '=' | '#' | 'T' | 'P' | 'K' | 't' | 'o' | 'H' | 'h' | 'R' | 'r' | 'n' | 'B' | '|' | 'C' | '*' | 'S' | 'I' | 'L' | 'x' | 'X' | 'Y' | 'Q' | 'u' | 'v' | '0'
            | 'l' | '@' | 'M' | 'N' | 'V' | 'y' | 'a' | 'd' | 'i' | 'O' | 'G' | 'Z' | 'A' | '1' | 'W' | '9' | 'E' | 'J' | 'U' | 'F' | '8'
            | '&' | '?' | '6'
    )
}

/// Characters drawn as tall objects (y-sorted) rather than ground.
pub fn is_object(c: char) -> bool {
    matches!(c, 'T' | 'P' | 'K' | 'I' | 'l' | 'E' | 'J' | 'U' | 'F' | '8')
}

/// Light emitted by a tile/object: (colour incl. alpha strength, radius in px).
pub fn glow(c: char) -> Option<(Color, f32)> {
    match c {
        'E' => Some((Color::new(1.0, 0.58, 0.22, 0.85), 56.0)),
        'l' => Some((Color::new(1.0, 0.86, 0.52, 0.7), 42.0)),
        '8' => Some((Color::new(1.0, 0.62, 0.32, 0.75), 38.0)),
        'G' => Some((Color::new(0.38, 0.95, 1.0, 0.7), 34.0)),
        '*' => Some((Color::new(1.0, 0.5, 0.75, 0.35), 18.0)),
        'I' => Some((Color::new(0.3, 0.9, 0.9, 0.35), 18.0)),
        'L' => Some((Color::new(1.0, 0.85, 0.45, 0.6), 40.0)),
        '&' => Some((Color::new(1.0, 0.48, 0.14, 0.8), 44.0)),
        _ => None,
    }
}

/// Theme-aware variant of [`glow`]: crystals take the colour of their age
/// (ember-orange / ice-cyan / time-violet) and forge blocks glow in the volcanic themes.
pub fn glow_themed(c: char, theme: Theme) -> Option<(Color, f32)> {
    match (c, era_of(theme)) {
        ('G', Theme::Ember | Theme::EmberCave) => Some((Color::new(1.0, 0.55, 0.2, 0.75), 34.0)),
        ('G', Theme::Hollow) => Some((Color::new(0.72, 0.5, 1.0, 0.75), 34.0)),
        ('6', Theme::Ember | Theme::EmberCave) => Some((Color::new(1.0, 0.5, 0.18, 0.7), 36.0)),
        ('7', Theme::Ember | Theme::EmberCave) => Some((Color::new(1.0, 0.45, 0.15, 0.35), 20.0)),
        // the Frost-age lighthouse is dark and frozen; the Hollow one burns with tide-light
        ('L', Theme::Frost | Theme::FrostCave) => None,
        ('L', Theme::Hollow) => Some((Color::new(0.45, 0.95, 1.0, 0.35), 36.0)),
        _ => glow(c),
    }
}

/// Height of the light source above the bottom edge of its tile, in px
/// (objects are anchored at the bottom of their tile).
pub fn glow_offset(c: char) -> f32 {
    match c {
        'E' => 21.0,
        'l' => 28.0,
        '8' => 21.0,
        'G' => 7.0,
        '*' => 6.0,
        'I' => 20.0,
        'L' => 4.0,
        '&' => 8.0,
        '6' => 12.0,
        '7' => 6.0,
        _ => 8.0,
    }
}

// ============================================================== grid

pub struct Grid {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<char>,
}

impl Grid {
    pub fn from_rows(rows: &[&str]) -> Self {
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let mut cells = vec!['0'; (w * h) as usize];
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                cells[y * w as usize + x] = c;
            }
        }
        Grid { w, h, cells }
    }
    pub fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return '\0';
        }
        self.cells[(y * self.w + x) as usize]
    }
    pub fn set(&mut self, x: i32, y: i32, c: char) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.cells[(y * self.w + x) as usize] = c;
        }
    }
}

// ============================================================== noise & drawing helpers

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let fx = fx * fx * (3.0 - 2.0 * fx);
    let fy = fy * fy * (3.0 - 2.0 * fy);
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash2(xi, yi, seed);
    let b = hash2(xi + 1, yi, seed);
    let c = hash2(xi, yi + 1, seed);
    let d = hash2(xi + 1, yi + 1, seed);
    let ab = a + (b - a) * fx;
    let cd = c + (d - c) * fx;
    ab + (cd - ab) * fy
}

fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    vnoise(x, y, seed) * 0.62 + vnoise(x * 2.03 + 5.1, y * 2.03 + 1.7, seed + 17) * 0.28 + vnoise(x * 4.1 + 2.3, y * 4.1 + 9.2, seed + 31) * 0.1
}

const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0
}

/// Pick a colour from a dark→light ramp with a narrow ordered-dither band between steps.
fn ramp(r: &[Color], v: f32, x: i32, y: i32) -> Color {
    let n = r.len() as i32;
    let v = v.clamp(0.0, (n - 1) as f32);
    let i = v.floor() as i32;
    let f = v - i as f32;
    let t = ((f - 0.32) / 0.36).clamp(0.0, 1.0);
    let j = if t > bayer(x, y) { (i + 1).min(n - 1) } else { i };
    r[j as usize]
}

fn rnd(x: i32, y: i32, s: u32) -> f32 {
    hash2(x, y, s)
}
fn rndi(x: i32, y: i32, s: u32, n: i32) -> i32 {
    ((hash2(x, y, s) * n as f32) as i32).min(n - 1).max(0)
}

/// Voronoi: (d1, d2, id, offset-x, offset-y) in units of `size`.
fn vor(x: f32, y: f32, size: f32, seed: u32) -> (f32, f32, u32, f32, f32) {
    let fx = x / size;
    let fy = y / size;
    let cx = fx.floor() as i32;
    let cy = fy.floor() as i32;
    let (mut d1, mut d2, mut id, mut ox, mut oy) = (9.0f32, 9.0f32, 0u32, 0.0, 0.0);
    for j in -1..=1 {
        for i in -1..=1 {
            let gx = cx + i;
            let gy = cy + j;
            let px = gx as f32 + 0.12 + hash2(gx, gy, seed) * 0.76;
            let py = gy as f32 + 0.12 + hash2(gx, gy, seed + 1) * 0.76;
            let dx = fx - px;
            let dy = fy - py;
            let d = (dx * dx + dy * dy).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = (gx as u32).wrapping_mul(73856093) ^ (gy as u32).wrapping_mul(19349663);
                ox = dx;
                oy = dy;
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2, id, ox, oy)
}

fn idf(id: u32) -> f32 {
    ((id.wrapping_mul(2654435761) >> 8) & 0xffff) as f32 / 65536.0
}

fn getc(c: &Canvas, x: i32, y: i32) -> Color {
    let p = c.get(x, y);
    Color::from_rgba(p[0], p[1], p[2], p[3])
}

fn opaque(c: &Canvas, x: i32, y: i32) -> bool {
    c.get(x, y)[3] > 3
}

/// Normalised radius of a bumpy ellipse (<= 1 inside).
fn blob_r(dx: f32, dy: f32, rx: f32, ry: f32, bump: f32, seed: u32) -> f32 {
    let nx = dx / rx;
    let ny = dy / ry;
    let r = (nx * nx + ny * ny).sqrt();
    if bump > 0.0 {
        let a = r.max(0.001);
        let e = 1.0 + bump * (vnoise(nx / a * 1.6 + 7.3, ny / a * 1.6 + 3.1, seed) - 0.5) * 2.0;
        r / e
    } else {
        r
    }
}

fn blob_outline(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, bump: f32, seed: u32, col: Color) {
    let (rx1, ry1) = (rx + 1.0, ry + 1.0);
    for y in (cy - ry1 * 1.4).floor() as i32..=(cy + ry1 * 1.4).ceil() as i32 {
        for x in (cx - rx1 * 1.4).floor() as i32..=(cx + rx1 * 1.4).ceil() as i32 {
            if blob_r(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy, rx1, ry1, bump, seed) <= 1.0 {
                c.set(x, y, col);
            }
        }
    }
}

fn blob_fill(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, bump: f32, seed: u32, rp: &[Color]) {
    let n = rp.len() as f32 - 1.0;
    for y in (cy - ry * 1.4).floor() as i32..=(cy + ry * 1.4).ceil() as i32 {
        for x in (cx - rx * 1.4).floor() as i32..=(cx + rx * 1.4).ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let m = blob_r(dx, dy, rx, ry, bump, seed);
            if m > 1.0 {
                continue;
            }
            let nx = dx / rx;
            let ny = dy / ry;
            let l = -(nx * 0.6 + ny * 0.8) * 0.85 + (1.0 - m * m) * 0.6;
            let mut v = ((l + 0.5) / 1.65).clamp(0.0, 1.0) * n;
            if m > 0.8 && nx * 0.6 + ny * 0.8 > 0.2 {
                v = v.min(0.6);
            }
            c.set(x, y, ramp(rp, v, x, y));
        }
    }
}

fn blob(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, bump: f32, seed: u32, rp: &[Color], ol: Color) {
    blob_outline(c, cx, cy, rx, ry, bump, seed, ol);
    blob_fill(c, cx, cy, rx, ry, bump, seed, rp);
}

/// Tiny 5-petal flower.
fn flower(c: &mut Canvas, x: i32, y: i32, col: Color, centre: Color, leaf: Color) {
    c.set(x - 1, y + 2, leaf);
    c.set(x + 1, y + 2, leaf);
    c.set(x, y + 2, shade(leaf, 0.7));
    c.set(x, y - 1, col);
    c.set(x - 1, y, col);
    c.set(x + 1, y, shade(col, 0.85));
    c.set(x, y + 1, shade(col, 0.75));
    c.set(x, y, centre);
}


// ============================================================== terrain classification

const TG: u8 = 1; // grass
const TD: u8 = 2; // dirt
const TS: u8 = 3; // sand
const TR: u8 = 4; // rocky highland
const TC: u8 = 5; // cave floor
const TI: u8 = 6; // sea ice (walkable)
const TW: u8 = 8; // shallow water (walkable)
const TWN: u8 = 9; // water
const TWD: u8 = 10; // deep water
const TL: u8 = 11; // lava
const TV: u8 = 12; // void abyss

/// Canvas alpha markers for pixels that are filled per animation frame.
const MK_WATER: u8 = 1;
const MK_LAVA: u8 = 2;
const MK_VOID: u8 = 3;

fn is_land_soft(t: u8) -> bool {
    t > 0 && t < TW
}

fn terr_of(ch: char, theme: Theme) -> u8 {
    match ch {
        '.' | ',' | ';' | 'f' => TG,
        ':' | '5' => TD,
        '_' | '2' => TS,
        '%' => TR,
        'c' => TC,
        '$' => TI,
        '&' => TL,
        '?' => TV,
        '~' | '=' | 'y' if theme == Theme::EmberCave => TL,
        'w' => TW,
        '~' | 'y' => TWN,
        '=' => TWD,
        '#' if is_world(theme) => TR,
        _ => 0,
    }
}

fn ground_char(g: &Grid, x: i32, y: i32, theme: Theme) -> char {
    let ch = g.at(x, y);
    match ch {
        '.' | ',' | ';' | ':' | '_' | '+' | 'c' | 's' | 'e' | 'p' | 'b' | '%' | 'm' | 'f' | '5' | '2' | '~' | '=' | 'w' | '^' | '0' | '$' | '&' | '?' => ch,
        '#' if is_world(theme) => '#',
        'y' => '~',
        _ => underlay(g, x, y, theme),
    }
}

/// What ground lies beneath an object/feature tile.
fn underlay(g: &Grid, x: i32, y: i32, theme: Theme) -> char {
    // man-made floors next to the feature win (barrels on piers, tables on rugs)
    for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
        let n = g.at(x + dx, y + dy);
        if matches!(n, 'p' | 'm' | '+' | 'e' | 's') {
            return n;
        }
    }
    for r in 1..=2 {
        for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let n = g.at(x + dx * r, y + dy * r);
            match n {
                '.' | ',' | ';' | 'f' | '5' => return '.',
                ':' | '_' | '+' | 'c' | 's' | 'e' | 'p' | '%' | 'm' => return n,
                '2' => return '_',
                _ => {}
            }
        }
    }
    match theme {
        Theme::Cave | Theme::EmberCave | Theme::FrostCave => 'c',
        Theme::Shrine => 's',
        Theme::Interior => '+',
        _ => '.',
    }
}

fn chamfer(src: &[bool], w: i32, h: i32) -> Vec<f32> {
    let big = 1e4f32;
    let mut d: Vec<f32> = src.iter().map(|&s| if s { 0.0 } else { big }).collect();
    let s2 = std::f32::consts::SQRT_2;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                let j = i - w as usize;
                v = v.min(d[j] + 1.0);
                if x > 0 {
                    v = v.min(d[j - 1] + s2);
                }
                if x < w - 1 {
                    v = v.min(d[j + 1] + s2);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = (y * w + x) as usize;
            let mut v = d[i];
            if x < w - 1 {
                v = v.min(d[i + 1] + 1.0);
            }
            if y < h - 1 {
                let j = i + w as usize;
                v = v.min(d[j] + 1.0);
                if x < w - 1 {
                    v = v.min(d[j + 1] + s2);
                }
                if x > 0 {
                    v = v.min(d[j - 1] + s2);
                }
            }
            d[i] = v;
        }
    }
    d
}

// ============================================================== renderer state

struct R<'a> {
    g: &'a Grid,
    th: Theme,
    /// world-map style (Overworld and the chapter 2-4 world themes); `th` is then the era theme
    world: bool,
    p: Pal,
    pw: i32,
    ph: i32,
    gch: Vec<char>,
    ct: Vec<u8>,
    terr: Vec<u8>,
    wet: Vec<bool>,
    dl: Vec<f32>,
    dlf: Vec<f32>,
    dw: Vec<f32>,
    dd: Vec<f32>,
    shade: Vec<f32>,
    /// lava: distance inside (to its shore) and outside (heat halo); empty when the map has none
    lv_in: Vec<f32>,
    lv_out: Vec<f32>,
    /// void abyss: distance inside and outside
    vd_in: Vec<f32>,
    vd_out: Vec<f32>,
}

fn dget(v: &[f32], i: usize) -> f32 {
    if v.is_empty() { 99.0 } else { v[i] }
}

fn is_cliff(c: char) -> bool {
    matches!(c, '#' | 'W')
}
fn is_hwall(c: char) -> bool {
    matches!(c, 'H' | 'n' | 'D')
}

impl<'a> R<'a> {
    fn t(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.pw || y >= self.ph {
            return 0;
        }
        self.terr[(y * self.pw + x) as usize]
    }
    fn at(&self, x: i32, y: i32) -> char {
        self.g.at(x, y)
    }
    fn gc(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.g.w || y >= self.g.h {
            return '\0';
        }
        self.gch[(y * self.g.w + x) as usize]
    }
    fn dwat(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= self.pw || y >= self.ph {
            return 99.0;
        }
        self.dw[(y * self.pw + x) as usize]
    }
    fn shade_at(&mut self, x: i32, y: i32, f: f32) {
        if x < 0 || y < 0 || x >= self.pw || y >= self.ph {
            return;
        }
        let i = (y * self.pw + x) as usize;
        self.shade[i] = self.shade[i].min(f);
    }
    fn shade_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, f: f32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let r = (dx * dx + dy * dy).sqrt();
                if r > 1.0 {
                    continue;
                }
                if r > 0.78 && bayer(x, y) < (r - 0.78) / 0.22 {
                    continue;
                }
                self.shade_at(x, y, f);
            }
        }
    }
    fn is_cave_like(&self) -> bool {
        matches!(self.th, Theme::Cave | Theme::EmberCave | Theme::FrostCave)
    }

    // ---------------------------------------------------------- soft ground shaders

    fn grass_v(&self, x: i32, y: i32) -> (f32, f32) {
        let s = if self.world { 0.55 } else { 1.0 };
        let (xf, yf) = (x as f32, y as f32);
        let n1 = fbm(xf / (34.0 * s), yf / (26.0 * s), 11);
        let n2 = vnoise(xf / (6.0 * s), yf / (5.0 * s), 12);
        let amp = if self.world { 2.0 } else { 3.0 };
        (2.05 + (n1 - 0.5) * amp + (n2 - 0.5) * 0.7, n1)
    }
    fn grass_px(&self, x: i32, y: i32) -> Color {
        if is_new(self.th) {
            return self.ground_new(x, y);
        }
        let (v, _) = self.grass_v(x, y);
        ramp(&self.p.grass, v.clamp(0.9, 3.35), x, y)
    }
    /// '.' ground of the chapter 2-4 themes: ash fields, snow, void-glass.
    fn ground_new(&self, x: i32, y: i32) -> Color {
        // world maps: same materials at a smaller scale
        let (xf, yf) = if self.world { (x as f32 * 1.7, y as f32 * 1.7) } else { (x as f32, y as f32) };
        let p = &self.p;
        match self.th {
            Theme::Ember | Theme::EmberCave => {
                // wind-combed ash dunes over cinder, cracked here and there
                let n1 = fbm(xf / 30.0, yf / 22.0, 811);
                let n2 = vnoise(xf / 5.0, yf / 4.0, 812);
                let dune = ((yf * 0.33 + xf * 0.08 + vnoise(xf / 18.0, yf / 18.0, 813) * 7.0).sin() * 0.5 + 0.5).powf(3.0);
                let mut v = 1.75 + (n1 - 0.5) * 2.6 + (n2 - 0.5) * 0.5 + dune * 0.55;
                let (d1, d2, ..) = vor(xf, yf * 1.2, 13.0, 814);
                let crack = (d2 - d1) * 13.0;
                if crack < 0.7 && vnoise(xf / 9.0, yf / 9.0, 815) > 0.55 {
                    v = 0.2;
                }
                let mut col = ramp(&p.grass, v.clamp(0.0, 4.0), x, y);
                if crack < 0.7 && vnoise(xf / 9.0, yf / 9.0, 815) > 0.84 && vnoise(xf / 40.0, yf / 40.0, 817) > 0.55 {
                    col = if crack < 0.35 { hex("#ff8a2a") } else { hex("#a8341a") };
                }
                // ember specks
                let h = hash2(x, y, 816);
                if h > 0.9965 {
                    col = if h > 0.9988 { hex("#ffd25a") } else { hex("#ff7a26") };
                } else if h > 0.992 {
                    col = mix(col, hex("#8a3a24"), 0.6);
                }
                col
            }
            Theme::Frost | Theme::FrostCave => {
                // soft snow: big rolling drifts with blue shadows, wind ripples, sparkle
                let n1 = fbm(xf / 36.0, yf / 26.0, 821);
                let n2 = vnoise(xf / 7.0, yf / 6.0, 822);
                let mut v = 2.55 + (n1 - 0.5) * 2.4 + (n2 - 0.5) * 0.45;
                // drift lips: bright crest with a shadow just below
                let w = yf * 0.11 + vnoise(xf / 26.0, yf / 20.0, 823) * 5.5 + (xf * 0.04).sin();
                let r = (w * TAU).sin();
                let on = vnoise(xf / 20.0, yf / 14.0, 825) > 0.55;
                if on && r > 0.93 {
                    v += 0.4;
                } else if on && r < -0.6 && r > -0.8 {
                    v -= 0.3;
                }
                if self.th == Theme::FrostCave {
                    v -= 0.4;
                }
                let mut col = ramp(&p.grass, v.clamp(0.3, 4.0), x, y);
                let h = hash2(x, y, 824);
                if h > 0.995 && v > 2.2 {
                    col = if h > 0.998 { WHITE } else { hex("#d8f4ff") };
                }
                col
            }
            _ => {
                // black-violet glass in faceted plates, with faint cyan tide-light veins
                let (d1, d2, id, vx, vy) = vor(xf, yf * 1.25, 15.0, 831);
                let e = (d2 - d1) * 15.0;
                let n = fbm(xf / 26.0, yf / 20.0, 832);
                let mut v = 1.4 + (n - 0.5) * 1.8 + idf(id) * 0.7;
                // glossy diagonal sheen inside each plate
                let sheen = ((vx - vy) * 6.0 + idf(id) * 9.0).sin();
                if sheen > 0.93 {
                    v += 0.9;
                }
                if e < 0.6 {
                    v = 0.25;
                } else if e < 1.4 && vx + vy < -0.05 {
                    v += 0.8;
                }
                let mut col = ramp(&p.grass, v.clamp(0.0, 4.0), x, y);
                let vein = (vnoise(xf / 23.0, yf / 17.0, 833) - 0.5).abs() + (vnoise(xf / 5.0, yf / 5.0, 834) - 0.5) * 0.02;
                let lit = vnoise(xf / 40.0, yf / 40.0, 836) > 0.5;
                if vein < 0.005 && lit {
                    col = p.moss[2];
                } else if vein < 0.011 {
                    col = mix(col, p.moss[1], if lit { 0.5 } else { 0.25 });
                }
                if hash2(x, y, 835) > 0.997 {
                    col = hex("#e8e0ff");
                }
                col
            }
        }
    }
    /// Sea ice: glossy plates of blue ice over dark water, cracked, with frosted patches.
    fn ice_px(&self, x: i32, y: i32, dw: f32) -> Color {
        let (xf, yf) = (x as f32, y as f32);
        let ir = ice_ramp(self.th);
        let n = fbm(xf / 22.0, yf / 16.0, 841);
        let mut v = 2.1 + (n - 0.5) * 2.2;
        // dark water shows through thin ice
        let thin = vnoise(xf / 14.0, yf / 11.0, 842);
        if thin < 0.3 {
            v -= (0.3 - thin) * 6.0;
        }
        // glossy diagonal streaks
        let st = ((xf + yf * 1.6) * 0.21 + vnoise(xf / 10.0, yf / 10.0, 843) * 3.0).sin();
        if st > 0.96 {
            v += 1.3;
        } else if st > 0.88 {
            v += 0.5;
        }
        // frosted (snowy) patches
        let fr = fbm(xf / 12.0, yf / 9.0, 844);
        let mut col = ramp(&ir, v.clamp(0.0, 4.0), x, y);
        if fr > 0.66 {
            col = mix(col, hex("#e8f2fc"), ((fr - 0.66) * 6.0).min(0.85));
        }
        // cracks: a sharp dark line with a bright lip
        let (d1, d2, ..) = vor(xf, yf, 19.0, 845);
        let e = (d2 - d1) * 19.0;
        if e < 0.55 {
            col = ir[0];
        } else if e < 1.2 {
            col = mix(col, WHITE, 0.45);
        }
        let fine = (vnoise(xf / 7.0, yf / 7.0, 846) - 0.5).abs();
        if fine < 0.012 {
            col = mix(col, ir[1], 0.7);
        }
        // ice edge against open water: bright broken rim
        if dw < 1.5 {
            col = ir[4];
        } else if dw < 3.0 {
            col = mix(col, ir[0], 0.5);
        }
        if hash2(x, y, 847) > 0.996 {
            col = WHITE;
        }
        col
    }
    fn dirt_px(&self, x: i32, y: i32, dd: f32) -> Color {
        let (xf, yf) = (x as f32, y as f32);
        let n = fbm(xf / 11.0, yf / 9.0, 21);
        let mut v = 1.15 + (n - 0.5) * 1.4 + smoothstep(1.5, 7.5, dd) * 1.1;
        if is_frost(self.th) {
            // trodden snow: sled ruts / footprints
            let rut = (xf * 0.5 + vnoise(xf / 9.0, yf / 9.0, 22) * 3.0).sin();
            if dd > 3.0 && rut > 0.9 {
                v -= 0.6;
            }
            if hash2(x / 3, y / 2, 23) > 0.93 && dd > 2.0 {
                v -= 0.5;
            }
        } else if is_hollow(self.th) {
            // pale glass flagstones
            let (d1, d2, ..) = vor(xf, yf, 7.0, 24);
            if (d2 - d1) * 7.0 < 0.7 {
                return mix(self.p.dirt[0], self.p.moss[0], 0.6);
            }
            v += 0.3;
        }
        let col = ramp(&self.p.dirt, v, x, y);
        if is_ember(self.th) && hash2(x, y, 25) > 0.994 {
            return hex("#ff7a2a");
        }
        col
    }
    fn sand_px(&self, x: i32, y: i32, dw: f32) -> Color {
        let (xf, yf) = (x as f32, y as f32);
        let n = fbm(xf / 16.0, yf / 12.0, 31);
        let mut v = 1.95 + (n - 0.5) * 1.2;
        let w = yf * 0.62 + (xf * 0.13).sin() * 2.2 + vnoise(xf / 14.0, yf / 14.0, 33) * 6.0;
        let r = w.sin();
        if r > 0.94 {
            v += 0.9;
        } else if r < -0.93 {
            v -= 0.55;
        }
        if dw < 9.0 {
            v -= (1.0 - dw / 9.0).powf(1.3) * 1.7;
        }
        let mut c = ramp(&self.p.sand, v, x, y);
        if dw < 3.0 {
            c = mix(c, self.p.water[2], 0.12);
        }
        match self.th {
            Theme::Ember | Theme::EmberCave => {
                // black sand glints (olivine / obsidian grains)
                let h = hash2(x, y, 34);
                if h > 0.993 {
                    c = hex("#7a8a7a");
                } else if h > 0.985 {
                    c = hex("#4a5a5a");
                }
            }
            Theme::Hollow => {
                if hash2(x, y, 35) > 0.992 {
                    c = hex("#e8e4ff");
                }
            }
            _ => {}
        }
        c
    }
    fn rocky_px(&self, x: i32, y: i32) -> Color {
        let (xf, yf) = (x as f32, y as f32);
        let moss = fbm(xf / 14.0, yf / 12.0, 46) + (vnoise(xf / 4.0, yf / 4.0, 47) - 0.5) * 0.12;
        if moss > 0.6 && is_new(self.th) {
            if !self.is_cave_like() {
                return self.ground_new(x, y);
            }
        } else if moss > 0.6 && self.th != Theme::Cave {
            return ramp(&self.p.grass, 1.3 + (moss - 0.6) * 9.0, x, y);
        }
        let (d1, d2, id, ox, oy) = vor(xf, yf * 1.3, 10.0, 45);
        let e = (d2 - d1) * 10.0;
        let mut v = 2.3 + idf(id) * 0.6 + (vnoise(xf / 5.0, yf / 5.0, 48) - 0.5) * 0.4;
        if e < 1.0 {
            v = 1.4;
        } else if e < 2.2 {
            if ox + oy < -0.05 {
                v += 0.7;
            } else if ox + oy > 0.1 {
                v -= 0.6;
            }
        }
        let _ = d1;
        ramp(&self.p.rock, v, x, y)
    }
    fn cave_px(&self, x: i32, y: i32) -> Color {
        let (xf, yf) = (x as f32, y as f32);
        let n = fbm(xf / 20.0, yf / 15.0, 41);
        let mut v = 1.5 + (n - 0.5) * 2.2;
        let cr = (vnoise(xf / 11.0, yf / 9.0, 43) - 0.5).abs();
        if cr < 0.014 {
            v -= 1.0;
        } else if cr < 0.03 {
            v += 0.4;
        }
        let col = ramp(&self.p.cave, v, x, y);
        match self.th {
            Theme::EmberCave => {
                // glowing fissures in the forge floor
                let gl = (vnoise(xf / 34.0, yf / 24.0, 44) - 0.5).abs() + (vnoise(xf / 6.0, yf / 6.0, 48) - 0.5) * 0.01;
                let hot = vnoise(xf / 31.0, yf / 31.0, 49);
                if gl < 0.005 && hot > 0.6 {
                    return hex("#ffb040");
                } else if gl < 0.011 && hot > 0.6 {
                    return hex("#c8401a");
                } else if gl < 0.024 && hot > 0.6 {
                    return mix(col, hex("#6a1a0c"), 0.6);
                }
                if hash2(x, y, 50) > 0.996 {
                    return hex("#ff7a2a");
                }
                col
            }
            Theme::FrostCave => {
                // frost bloom on the floor
                let fr = fbm(xf / 10.0, yf / 8.0, 51);
                if fr > 0.62 {
                    return mix(col, hex("#c8e4f8"), ((fr - 0.62) * 5.0).min(0.7));
                }
                if hash2(x, y, 52) > 0.995 {
                    return hex("#e8f8ff");
                }
                col
            }
            Theme::Hollow => {
                if (vnoise(xf / 19.0, yf / 15.0, 53) - 0.5).abs() < 0.008 {
                    return self.p.moss[1];
                }
                col
            }
            _ => col,
        }
    }
}

// ============================================================== main render

/// Render the static+animated ground of a map into 4 frame canvases.
pub fn render_canvases(g: &Grid, theme: Theme) -> Vec<Canvas> {
    let pw = g.w * 16;
    let ph = g.h * 16;
    let n = (pw * ph) as usize;
    let mut gch = Vec::with_capacity((g.w * g.h) as usize);
    let mut ct = Vec::with_capacity((g.w * g.h) as usize);
    for y in 0..g.h {
        for x in 0..g.w {
            let c = ground_char(g, x, y, theme);
            gch.push(c);
            ct.push(terr_of(c, theme));
        }
    }
    let world = is_world(theme);
    let theme = era_of(theme);
    let mut r = R {
        g,
        world,
        th: theme,
        p: pal(theme),
        pw,
        ph,
        gch,
        ct,
        terr: vec![0; n],
        wet: vec![false; n],
        dl: vec![],
        dlf: vec![],
        dw: vec![],
        dd: vec![],
        shade: vec![1.0; n],
        lv_in: vec![],
        lv_out: vec![],
        vd_in: vec![],
        vd_out: vec![],
    };
    build_terrain(&mut r);
    let mut c = Canvas::new(pw as usize, ph as usize);
    paint_soft_ground(&mut r, &mut c);
    paint_ground_edges(&r, &mut c);
    paint_ground_stamps(&r, &mut c);
    for y in 0..g.h {
        for x in 0..g.w {
            paint_hard(&r, &mut c, x, y);
        }
    }
    for y in 0..g.h {
        for x in 0..g.w {
            paint_decor(&r, &mut c, x, y);
        }
    }
    paint_hazard_edges(&r, &mut c);
    compute_shadows(&mut r);
    apply_shade(&r, &mut c);
    // structures
    for y in 0..g.h {
        for x in 0..g.w {
            let ch = g.at(x, y);
            match ch {
                '#' | 'W' if !world => draw_cliff(&r, &mut c, x, y, false),
                'C' => draw_cliff(&r, &mut c, x, y, true),
                'H' | 'n' | 'D' | 'h' | 'L' | 'B' | 'S' => draw_wall(&r, &mut c, x, y, ch),
                _ => {}
            }
        }
    }
    if world {
        for y in 0..g.h {
            for x in 0..g.w {
                if g.at(x, y) == '#' {
                    draw_mountain(&r, &mut c, x, y);
                }
            }
        }
    }
    for y in 0..g.h {
        for x in 0..g.w {
            let ch = g.at(x, y);
            if ch == 'R' || ch == 'r' {
                draw_roof(&r, &mut c, x, y, ch);
            }
        }
    }
    for y in 0..g.h {
        for x in 0..g.w {
            if g.at(x, y) == 'D' && !solid(g.at(x, y + 1)) && g.at(x, y + 1) != '\0' {
                draw_step(&r, &mut c, x, y + 1);
            }
        }
    }
    if is_hollow(theme) {
        // echoes of other ages
        for y in 0..g.h {
            for x in 0..g.w {
                let ch = g.at(x, y);
                if matches!(ch, 'H' | 'n' | 'D' | 'h' | 'R' | 'r' | 'L' | 'B') {
                    ghost_grade(&mut c, x * 16, y * 16, 16, 16);
                    if (ch == 'R' || ch == 'r' || ch == 'L') && !matches!(g.at(x, y - 1), 'R' | 'r' | 'L') {
                        ghost_grade(&mut c, x * 16, y * 16 - 10, 16, 10);
                    }
                }
            }
        }
    }
    let snowy = theme == Theme::Frost;
    let echo = |ch: char| matches!(ch, 'p' | 'b' | '+' | 'm' | 'M' | '9' | 'x' | 'X' | 'Y' | 'Q' | 'u' | 'v' | '|' | '@' | 'N' | 'A' | '1' | 'Z' | 'd' | 'i' | 'z');
    for y in 0..g.h {
        for x in 0..g.w {
            let ch = g.at(x, y);
            let cap = (snowy && matches!(ch, 't' | 'o' | 'O' | 'd' | 'i' | '|' | '9' | '@' | 'A' | '1' | 'Z' | 'M' | 'N' | 'u' | 'v' | '6' | 'a' | 'z' | 'V'))
                || (theme == Theme::FrostCave && matches!(ch, 'o' | 'O' | '6' | 'd' | '9'));
            if cap {
                let (x0, y0) = (x * 16 - 2, y * 16 - 10);
                let before = snap(&c, x0, y0, 20, 26);
                draw_feature(&r, &mut c, x, y);
                snow_on_changes(&mut c, &before, x0, y0, 20, 26, 2, theme == Theme::FrostCave);
            } else {
                draw_feature(&r, &mut c, x, y);
            }
            if is_hollow(theme) && echo(ch) {
                ghost_grade(&mut c, x * 16, y * 16, 16, 16);
            }
        }
    }
    // ---------------- animated layers
    let mut wpx: Vec<(u32, f32, f32, f32, f32, bool)> = vec![];
    let denom = match theme {
        _ if world => 30.0,
        Theme::Cave | Theme::Shrine | Theme::Kelp => 11.0,
        _ => 20.0,
    };
    let kd_cell = |cx: i32, cy: i32| -> f32 {
        let cx = cx.clamp(0, g.w - 1);
        let cy = cy.clamp(0, g.h - 1);
        match r.ct[(cy * g.w + cx) as usize] {
            TW => 0.14,
            TWN => 0.62,
            TWD => 1.0,
            _ => {
                if matches!(g.at(cx, cy), 'p' | 'b') {
                    0.5
                } else {
                    0.1
                }
            }
        }
    };
    // lava & void pixels: (index, distance inside, distance below land)
    let mut lpx: Vec<(u32, f32)> = vec![];
    let mut vpx: Vec<(u32, f32, f32)> = vec![];
    for (i, px) in c.px.iter().enumerate() {
        if px[3] == MK_LAVA {
            lpx.push((i as u32, dget(&r.lv_in, i)));
        } else if px[3] == MK_VOID {
            let x = i as i32 % pw;
            let y = i as i32 / pw;
            let mut up = 99.0;
            for d in 1..=18 {
                let q = c.get(x, y - d);
                if q[3] != MK_VOID {
                    if q[3] > 3 {
                        up = d as f32 - 1.0;
                    }
                    break;
                }
            }
            vpx.push((i as u32, dget(&r.vd_in, i), up));
        }
    }
    for (i, px) in c.px.iter().enumerate() {
        if px[3] == MK_WATER {
            let x = i as i32 % pw;
            let y = i as i32 / pw;
            let fx = (x as f32 - 8.0) / 16.0;
            let fy = (y as f32 - 8.0) / 16.0;
            let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
            let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
            let a = kd_cell(x0, y0) + (kd_cell(x0 + 1, y0) - kd_cell(x0, y0)) * tx;
            let b = kd_cell(x0, y0 + 1) + (kd_cell(x0 + 1, y0 + 1) - kd_cell(x0, y0 + 1)) * tx;
            let kd = a + (b - a) * ty;
            let dl = r.dl[i];
            let depth = kd.min(0.04 + dl / denom);
            let shallow = r.terr[i] == TW;
            wpx.push((i as u32, depth, dl, r.dlf[i], r.shade[i], shallow));
        }
    }
    let mut frames = Vec::with_capacity(4);
    for f in 0..4 {
        let mut fc = Canvas { w: c.w, h: c.h, px: c.px.clone() };
        for &(i, depth, dl, dlf, sh, shallow) in &wpx {
            let x = i as i32 % pw;
            let y = i as i32 / pw;
            let mut col = water_col(&r, x, y, depth, dl, dlf, shallow, f);
            if sh < 1.0 {
                col = shadow_col(col, sh);
            }
            fc.px[i as usize] = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, 255];
        }
        for &(i, din) in &lpx {
            let col = lava_col(i as i32 % pw, i as i32 / pw, din, f);
            fc.px[i as usize] = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, 255];
        }
        for &(i, din, up) in &vpx {
            let col = void_col(&r, i as i32 % pw, i as i32 / pw, din, up, f);
            fc.px[i as usize] = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, 255];
        }
        for y in 0..g.h {
            for x in 0..g.w {
                match g.at(x, y) {
                    'W' => draw_waterfall(&r, &mut fc, x, y, f),
                    '7' => draw_steam(&mut fc, x, y, f, theme),
                    _ => {}
                }
            }
        }
        for p in fc.px.iter_mut() {
            p[3] = 255;
        }
        frames.push(fc);
    }
    frames
}

/// Render the static+animated ground of a map into 4 frame textures.
pub fn render_map(g: &Grid, theme: Theme) -> Vec<Texture2D> {
    render_canvases(g, theme).iter().map(|c| c.to_texture()).collect()
}

fn build_terrain(r: &mut R) {
    let (pw, ph) = (r.pw, r.ph);
    let g = r.g;
    let gw = g.w;
    for py in 0..ph {
        for px in 0..pw {
            let cx = px / 16;
            let cy = py / 16;
            let i = (py * pw + px) as usize;
            let t0 = r.ct[(cy * gw + cx) as usize];
            if t0 == 0 {
                continue;
            }
            let (xf, yf) = (px as f32, py as f32);
            let nx = vnoise(xf / 7.0, yf / 7.0, 501) - 0.5 + (vnoise(xf / 3.0, yf / 3.0, 503) - 0.5) * 0.35;
            let ny = vnoise(xf / 7.0, yf / 7.0, 502) - 0.5 + (vnoise(xf / 3.0, yf / 3.0, 504) - 0.5) * 0.35;
            let samp = |amp: f32| {
                let sx = ((xf + nx * amp).floor() as i32).clamp(0, pw - 1) / 16;
                let sy = ((yf + ny * amp).floor() as i32).clamp(0, ph - 1) / 16;
                (sx, sy)
            };
            let (mut sx, mut sy) = samp(10.0);
            let tb = r.ct[(sy * gw + sx) as usize];
            if tb >= TW || t0 >= TW {
                (sx, sy) = samp(6.0);
            } else if tb == TD || t0 == TD {
                (sx, sy) = samp(5.0);
            }
            let t1 = r.ct[(sy * gw + sx) as usize];
            let (mut t, src) = if t1 != 0 { (t1, (sx, sy)) } else { (t0, (cx, cy)) };
            if t == TD && r.gch[(src.1 * gw + src.0) as usize] == '5' {
                // organic dirt patch inside grass
                let mut f = 0.0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (qx, qy) = (cx + dx, cy + dy);
                        if g.at(qx, qy) == '5' {
                            let ddx = xf + 0.5 - (qx * 16 + 8) as f32;
                            let ddy = yf + 0.5 - (qy * 16 + 8) as f32;
                            f += smoothstep(12.5, 3.0, (ddx * ddx + ddy * ddy).sqrt());
                        }
                    }
                }
                f += (vnoise(xf / 4.0, yf / 4.0, 505) - 0.5) * 0.5;
                if f < 0.42 {
                    t = TG;
                }
            }
            r.terr[i] = t;
        }
    }
    // wetness (pier/bridge cells count as water so no foam hugs them)
    for py in 0..ph {
        for px in 0..pw {
            let i = (py * pw + px) as usize;
            let t = r.terr[i];
            let ch = g.at(px / 16, py / 16);
            let mut wet = (TW..=TWD).contains(&t);
            if matches!(ch, 'p' | 'b') {
                let (cx, cy) = (px / 16, py / 16);
                let land = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| {
                    let n = g.at(cx + dx, cy + dy);
                    let tt = if n == '\0' { 0 } else { r.ct[((cy + dy) * gw + cx + dx) as usize] };
                    is_land_soft(tt) || matches!(n, 'e' | ':' | '_' | '.')
                });
                wet = !land;
            }
            if ch == 'W' {
                wet = true;
            }
            r.wet[i] = wet;
        }
    }
    let land: Vec<bool> = r.wet.iter().map(|w| !w).collect();
    r.dl = chamfer(&land, pw, ph);
    let foamland: Vec<bool> = (0..(pw * ph) as usize)
        .map(|i| {
            let (px, py) = (i as i32 % pw, i as i32 / pw);
            land[i] && !matches!(g.at(px / 16, py / 16), 's' | 'S' | 'm' | 'e' | '+' | 'B' | 'h' | 'H' | 'n' | 'D' | 'L' | 'I' | 'V' | '^' | '0')
        })
        .collect();
    r.dlf = chamfer(&foamland, pw, ph);
    r.dw = chamfer(&r.wet, pw, ph);
    let nd: Vec<bool> = r.terr.iter().map(|&t| t != TD).collect();
    r.dd = chamfer(&nd, pw, ph);
    if r.terr.contains(&TL) {
        let m: Vec<bool> = r.terr.iter().map(|&t| t == TL).collect();
        let inv: Vec<bool> = m.iter().map(|b| !b).collect();
        r.lv_in = chamfer(&inv, pw, ph);
        r.lv_out = chamfer(&m, pw, ph);
    }
    if r.terr.contains(&TV) {
        let m: Vec<bool> = r.terr.iter().map(|&t| t == TV).collect();
        let inv: Vec<bool> = m.iter().map(|b| !b).collect();
        r.vd_in = chamfer(&inv, pw, ph);
        r.vd_out = chamfer(&m, pw, ph);
    }
}

fn paint_soft_ground(r: &mut R, c: &mut Canvas) {
    for py in 0..r.ph {
        for px in 0..r.pw {
            let i = (py * r.pw + px) as usize;
            let t = r.terr[i];
            let col = match t {
                0 => continue,
                TG => r.grass_px(px, py),
                TD => r.dirt_px(px, py, r.dd[i]),
                TS => r.sand_px(px, py, r.dw[i]),
                TR => r.rocky_px(px, py),
                TC => r.cave_px(px, py),
                TI => r.ice_px(px, py, r.dw[i]),
                TL => {
                    c.px[i] = [0, 0, 0, MK_LAVA];
                    continue;
                }
                TV => {
                    c.px[i] = [0, 0, 0, MK_VOID];
                    continue;
                }
                _ => {
                    c.px[i] = [0, 0, 0, MK_WATER];
                    continue;
                }
            };
            c.px[i] = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, 255];
        }
    }
}

fn paint_ground_edges(r: &R, c: &mut Canvas) {
    let p = &r.p;
    for py in 0..r.ph {
        for px in 0..r.pw {
            let i = (py * r.pw + px) as usize;
            let t = r.terr[i];
            if !is_land_soft(t) {
                continue;
            }
            let dw = r.dw[i];
            let dark = match t {
                TD => p.dirt[0],
                TS => p.sand[0],
                TR => p.rock[1],
                TC => p.cave[0],
                _ => p.grass[0],
            };
            if t == TI {
                // snow drifting onto the ice: bright lip, soft blue shadow below it
                let up = r.t(px, py - 1);
                let up2 = r.t(px, py - 2);
                if is_land_soft(up) && up != TI {
                    c.set(px, py, p.grass[3]);
                } else if is_land_soft(up2) && up2 != TI {
                    c.set(px, py, mix(getc(c, px, py), p.grass[0], 0.5));
                } else if (r.t(px - 1, py) == TG || r.t(px + 1, py) == TG) && is_frost(r.th) {
                    c.set(px, py, p.grass[2]);
                }
                continue;
            }
            if t == TG {
                // shore bank
                let nt = is_new(r.th);
                if dw <= 1.0 {
                    let bank = match r.th {
                        Theme::Ember | Theme::EmberCave => p.sand[0],
                        Theme::Frost | Theme::FrostCave => hex("#e8f6ff"),
                        Theme::Hollow => p.moss[2],
                        _ => p.dirt[1],
                    };
                    c.set(px, py, bank);
                    continue;
                } else if dw <= 2.5 {
                    let bank = match r.th {
                        Theme::Ember | Theme::EmberCave => p.grass[0],
                        Theme::Frost | Theme::FrostCave => p.grass[1],
                        Theme::Hollow => p.moss[0],
                        _ if r.th == Theme::Kelp || r.th == Theme::Cave => p.dirt[0],
                        _ => mix(p.dirt[0], p.grass[0], 0.4),
                    };
                    c.set(px, py, bank);
                    continue;
                }
                if nt {
                    // new grounds: only a soft step where a different ground begins above
                    let up = r.t(px, py - 1);
                    if is_land_soft(up) && up != TG && up != TI && !is_hollow(r.th) {
                        c.set(px, py, mix(getc(c, px, py), p.grass[4], 0.5));
                    }
                    continue;
                }
                let up = r.t(px, py - 1);
                if is_land_soft(up) && up != TG {
                    c.set(px, py, p.grass[4]);
                } else {
                    let up2 = r.t(px, py - 2);
                    if is_land_soft(up2) && up2 != TG && rnd(px, py, 91) < 0.5 {
                        c.set(px, py, p.grass[3]);
                    }
                }
                continue;
            }
            if t == TC && dw <= 1.5 {
                c.set(px, py, p.cave[0]);
                continue;
            }
            let up1 = r.t(px, py - 1) == TG;
            let up2 = r.t(px, py - 2) == TG;
            if up1 {
                c.set(px, py, if rnd(px, 0, 90) < 0.45 { p.grass[1] } else { dark });
            } else if up2 && rnd(px, py, 92) < 0.75 {
                c.set(px, py, dark);
            } else if r.t(px - 1, py) == TG || r.t(px + 1, py) == TG {
                c.set(px, py, mix(getc(c, px, py), dark, 0.6));
            }
        }
    }
}

fn paint_ground_stamps(r: &R, c: &mut Canvas) {
    let p = &r.p;
    let ow = r.world;
    // grass tufts
    let (bw, bh) = if ow { (6, 5) } else { (7, 6) };
    if is_new(r.th) {
        paint_new_stamps(r, c);
    }
    let tufts = !is_new(r.th);
    for by in 0..if tufts { r.ph / bh + 1 } else { 0 } {
        for bx in 0..r.pw / bw + 1 {
            if rnd(bx, by, 15) < 0.42 {
                continue;
            }
            let tx = bx * bw + rndi(bx, by, 16, bw + 2) - 1 + (by % 2) * 3;
            let ty = by * bh + rndi(bx, by, 17, bh) + 1;
            if r.t(tx, ty) != TG || r.t(tx - 2, ty) != TG || r.t(tx + 2, ty) != TG || r.t(tx, ty - 3) != TG || r.t(tx, ty + 1) != TG {
                continue;
            }
            if r.dwat(tx, ty) < 4.0 {
                continue;
            }
            let cell = r.at(tx / 16, ty / 16);
            if matches!(cell, ';' | 'f') {
                continue;
            }
            let (_, n1) = r.grass_v(tx, ty);
            let light = n1 > 0.52;
            let (base, mid, tip) = if light { (p.grass[1], p.grass[3], p.grass[4]) } else { (p.grass[0], p.grass[2], p.grass[3]) };
            if ow {
                c.set(tx, ty, base);
                c.set(tx, ty - 1, mid);
                continue;
            }
            let hs = [2 + rndi(bx, by, 18, 2), 3 + rndi(bx, by, 19, 2), 2 + rndi(bx, by, 20, 2)];
            for (k, dx) in [-2i32, 0, 2].iter().enumerate() {
                let h = hs[k];
                for j in 0..h {
                    let lean = if j == h - 1 && *dx != 0 { dx.signum() } else { 0 };
                    let col = if j == 0 { base } else if j == h - 1 { tip } else { mid };
                    c.set(tx + dx + lean, ty - j, col);
                }
            }
            c.set(tx - 1, ty, base);
            c.set(tx + 1, ty, base);
        }
    }
    // the odd tiny flower on lawns
    if matches!(r.th, Theme::Present | Theme::Past) {
        for by in 0..r.ph / 16 {
            for bx in 0..r.pw / 16 {
                if rnd(bx, by, 25) < 0.8 || r.at(bx, by) != '.' {
                    continue;
                }
                let fx = bx * 16 + 3 + rndi(bx, by, 26, 10);
                let fy = by * 16 + 3 + rndi(bx, by, 27, 10);
                if r.t(fx, fy) == TG && r.t(fx, fy + 2) == TG {
                    let col = hex(FLOWERS[rndi(bx, by, 28, 5) as usize]);
                    c.set(fx, fy, col);
                    c.set(fx, fy + 1, p.grass[1]);
                }
            }
        }
    }
    // pebbles on dirt, sand and cave floor
    for by in 0..r.ph / 5 + 1 {
        for bx in 0..r.pw / 5 + 1 {
            let x = bx * 5 + rndi(bx, by, 31, 4);
            let y = by * 5 + rndi(bx, by, 32, 4);
            let t = r.t(x, y);
            let h = rnd(bx, by, 33);
            let (lo, hi, sh, prob) = match t {
                TD => {
                    let dd = r.dd[(y * r.pw + x) as usize];
                    (p.stone[2], p.stone[4], p.dirt[0], if dd > 1.0 && dd < 4.0 { 0.55 } else { 0.9 })
                }
                TS if is_frost(r.th) => continue,
                TS => (p.sand[0], p.sand[3], shade(p.sand[0], 0.9), 0.95),
                TC => (p.cave[2], p.cave[3], p.cave[0], 0.93),
                _ => continue,
            };
            if h < prob {
                continue;
            }
            if r.t(x + 2, y + 1) != t || r.t(x - 1, y - 1) != t {
                continue;
            }
            let big = rnd(bx, by, 34) < 0.4;
            c.set(x, y, hi);
            c.set(x + 1, y, lo);
            if big {
                c.set(x + 2, y, lo);
                c.set(x, y + 1, lo);
                c.set(x + 1, y + 1, lo);
                c.set(x + 2, y + 1, sh);
                c.set(x, y + 2, sh);
                c.set(x + 1, y + 2, sh);
            } else {
                c.set(x, y + 1, sh);
                c.set(x + 1, y + 1, sh);
            }
        }
    }
}

// ============================================================== hard ground tiles

fn cobble_ramp(th: Theme) -> [Color; 5] {
    match th {
        Theme::Past | Theme::Overworld => c5(["#4a3a32", "#72604e", "#9a8468", "#bea888", "#dccaa8"]),
        Theme::Kelp => c5(["#2a3a3e", "#46585a", "#687c78", "#8ca296", "#b0c4b4"]),
        Theme::Cave | Theme::Shrine => c5(["#22253a", "#3c4260", "#5a6282", "#7e88a6", "#a8b2c8"]),
        Theme::Ember | Theme::EmberCave => c5(["#161214", "#2a2224", "#40363a", "#5c5052", "#807270"]),
        Theme::Frost | Theme::FrostCave => c5(["#465070", "#667294", "#8a96b4", "#b2bcd4", "#dce4f2"]),
        Theme::Hollow => c5(["#1c1632", "#322a52", "#4c4478", "#6e68a0", "#9894c6"]),
        _ => c5(["#3e3840", "#686064", "#8e8684", "#b4aaa2", "#d6cec2"]),
    }
}

fn wood_ramp() -> [Color; 5] {
    c5(["#4e2c1c", "#764628", "#985e34", "#b47844", "#cc9258"])
}

fn paint_hard(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ch = r.gc(x, y);
    let ox = x * 16;
    let oy = y * 16;
    let p = &r.p;
    match ch {
        'e' => {
            let cr = cobble_ramp(r.th);
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let (_, d2, id, vx, vy) = vor(gx as f32, gy as f32 * 1.15, 6.2, 61);
                    let (d1, ..) = vor(gx as f32, gy as f32 * 1.15, 6.2, 61);
                    let e = (d2 - d1) * 6.2;
                    let col = if e < 0.85 {
                        if vnoise(gx as f32 / 7.0, gy as f32 / 7.0, 62) > 0.7 && r.th != Theme::Cave { p.grass[1] } else { cr[0] }
                    } else {
                        let mut v = 1.75 + idf(id) * 1.0 + (vnoise(gx as f32 / 3.0, gy as f32 / 3.0, 64) - 0.5) * 0.4;
                        if e < 2.0 {
                            if vx + vy < -0.05 {
                                v += 0.9;
                            } else if vx + vy > 0.12 {
                                v -= 0.85;
                            }
                        }
                        ramp(&cr, v, gx, gy)
                    };
                    c.set(gx, gy, col);
                }
            }
            // grass creeping in from soft neighbours
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let nt = r.ct.get(((y + dy) * r.g.w + x + dx) as usize).copied().unwrap_or(0);
                if x + dx < 0 || x + dx >= r.g.w || y + dy < 0 || y + dy >= r.g.h || nt != TG {
                    continue;
                }
                for i in 0..16 {
                    let (bx, by) = match (dx, dy) {
                        (0, -1) => (ox + i, oy),
                        (0, 1) => (ox + i, oy + 15),
                        (-1, 0) => (ox, oy + i),
                        _ => (ox + 15, oy + i),
                    };
                    let depth = (vnoise(bx as f32 / 3.0, by as f32 / 3.0, 63) * 4.0) as i32;
                    for d in 0..depth {
                        let (qx, qy) = (bx - dx * d, by - dy * d);
                        let col = if d == depth - 1 { p.grass[1] } else { r.grass_px(qx, qy) };
                        c.set(qx, qy, col);
                    }
                }
            }
        }
        '+' => {
            let wr = wood_ramp();
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let row = gy.div_euclid(4);
                    let ry = gy.rem_euclid(4);
                    let off = rndi(row, 0, 81, 24);
                    let bid = (gx + off).div_euclid(24);
                    let bx = (gx + off).rem_euclid(24);
                    let mut v = 2.0 + (rnd(bid, row, 82) - 0.5) * 0.9;
                    v += (vnoise(gx as f32 / 12.0, gy as f32 * 1.5, 83) - 0.5) * 0.3;
                    if ry == 0 {
                        v += 0.5;
                    }
                    let col = if ry == 3 || bx == 0 {
                        wr[0]
                    } else if (bx == 2 || bx == 21) && ry == 1 {
                        wr[1]
                    } else {
                        ramp(&wr, v, gx, gy)
                    };
                    c.set(gx, gy, col);
                }
            }
        }
        'p' => {
            let pr = c5(["#3a281e", "#5e4432", "#806248", "#a08262", "#c0a27e"]);
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let row = gy.div_euclid(4);
                    let ry = gy.rem_euclid(4);
                    let off = rndi(row, 1, 84, 32);
                    let bid = (gx + off).div_euclid(32);
                    let bx = (gx + off).rem_euclid(32);
                    let mut v = 2.3 + (rnd(bid, row, 85) - 0.5) * 1.3 + (vnoise(gx as f32 / 6.0, gy as f32 * 2.0, 86) - 0.5) * 0.8;
                    if ry == 0 {
                        v += 0.6;
                    }
                    let col = if ry == 3 {
                        pr[0]
                    } else if bx == 0 {
                        pr[1]
                    } else if (bx == 2 || bx == 29) && ry == 1 {
                        pr[0]
                    } else {
                        ramp(&pr, v, gx, gy)
                    };
                    c.set(gx, gy, col);
                }
            }
            let below = r.at(x, y + 1);
            if below != 'p' && below != '\0' {
                c.rect(ox, oy + 13, 16, 3, pr[1]);
                c.rect(ox, oy + 13, 16, 1, pr[3]);
                c.rect(ox, oy + 15, 16, 1, pr[0]);
                if is_water(r.at(x, y + 1)) || r.at(x, y + 1) == 'w' {
                    for px in [ox + 1, ox + 12] {
                        c.rect(px, oy + 13, 3, 7, pr[0]);
                        c.rect(px, oy + 13, 1, 7, pr[2]);
                        c.rect(px + 1, oy + 13, 1, 7, pr[1]);
                    }
                }
            }
            if r.at(x - 1, y) != 'p' && is_water(r.at(x - 1, y)) {
                c.rect(ox, oy, 1, 16, pr[0]);
            }
            if r.at(x + 1, y) != 'p' && is_water(r.at(x + 1, y)) {
                c.rect(ox + 15, oy, 1, 16, pr[0]);
            }
        }
        'b' => {
            let pr = c5(["#3a241a", "#5e3c28", "#82583a", "#a2764e", "#c09468"]);
            let liquid = |c: char| is_water(c) || matches!(c, '&' | '?' | '$');
            let lw = r.at(x - 1, y);
            let rw = r.at(x + 1, y);
            let horiz = !(liquid(lw) || lw == '\0') || !(liquid(rw) || rw == '\0') || lw == 'b' && rw == 'b';
            let vert_run = r.at(x, y - 1) == 'b' || r.at(x, y + 1) == 'b';
            let horiz = horiz && !(vert_run && !(lw == 'b' || rw == 'b'));
            for yy in 0..16 {
                for xx in 0..16 {
                    let (a, b) = if horiz { (xx, yy) } else { (yy, xx) };
                    let pl = (if horiz { ox } else { oy } + a).div_euclid(4);
                    let pa = (if horiz { ox } else { oy } + a).rem_euclid(4);
                    let mut v = 2.2 + (rnd(pl, 3, 87) - 0.5) * 1.4;
                    if pa == 0 {
                        v += 0.6;
                    }
                    let col = if pa == 3 { pr[0] } else if (b == 3 || b == 12) && pa == 1 { pr[1] } else { ramp(&pr, v, ox + xx, oy + yy) };
                    c.set(ox + xx, oy + yy, col);
                }
            }
            // rails along both sides
            let rope = hex("#d8c090");
            for i in 0..16 {
                let (x1, y1, x2, y2) = if horiz { (ox + i, oy, ox + i, oy + 14) } else { (ox, oy + i, ox + 14, oy + i) };
                c.set(x1, y1, pr[1]);
                c.set(x2, y2, pr[1]);
                if horiz {
                    c.set(x1, y1 + 1, rope);
                    c.set(x2, y2 + 1, pr[0]);
                } else {
                    c.set(x1 + 1, y1, rope);
                    c.set(x2 + 1, y2, pr[0]);
                }
            }
            for (px, py) in if horiz { [(ox, oy), (ox, oy + 13)] } else { [(ox, oy), (ox + 13, oy)] } {
                c.rect(px, py, 3, 3, pr[0]);
                c.set(px, py, pr[3]);
            }
        }
        's' => paint_shrine_floor(r, c, x, y),
        'm' => paint_carpet(r, c, x, y),
        '^' => {
            let base = match r.th {
                Theme::Cave => r.p.rock[3],
                Theme::Interior => hex("#9a6a3a"),
                Theme::Shrine => r.p.stone[3],
                _ if is_new(r.th) => r.p.stone[3],
                _ => hex("#a8a4a8"),
            };
            c.rect(ox, oy, 16, 16, shade(base, 0.35));
            for i in 0..4 {
                let inset = 3 - i;
                let ty = oy + i * 4;
                let lit = 0.62 + i as f32 * 0.13;
                c.rect(ox + inset, ty, 16 - inset * 2, 3, shade(base, lit + 0.1));
                c.rect(ox + inset, ty, 16 - inset * 2, 1, mix(shade(base, lit), WHITE, 0.25));
                c.rect(ox + inset, ty + 3, 16 - inset * 2, 1, shade(base, lit * 0.6));
            }
            c.rect(ox, oy, 2, 16, shade(base, 0.45));
            c.rect(ox + 14, oy, 2, 16, shade(base, 0.4));
        }
        '0' => {
            for yy in 0..16 {
                for xx in 0..16 {
                    let v = vnoise((ox + xx) as f32 / 9.0, (oy + yy) as f32 / 9.0, 95);
                    c.set(ox + xx, oy + yy, mix(hex("#05050c"), hex("#10101e"), v));
                }
            }
        }
        _ => {}
    }
}

fn paint_shrine_floor(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ox = x * 16;
    let oy = y * 16;
    let (sr, teal, teal_d) = shrine_cols(r.th);
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let mut v = 2.3 + (vnoise(gx as f32 / 13.0, gy as f32 / 13.0, 121) - 0.5) * 0.8;
            let vein = (vnoise(gx as f32 / 7.0, gy as f32 / 5.0, 122) - 0.5).abs();
            if vein < 0.02 {
                v += 0.8;
            }
            if xx == 0 || yy == 0 {
                v = 3.6;
            } else if xx == 15 || yy == 15 {
                v = 0.6;
            } else if xx == 14 || yy == 14 {
                v -= 0.5;
            }
            c.set(gx, gy, ramp(&sr, v, gx, gy));
        }
    }
    // 32x32 inlaid wave medallions centred on every other 2x2 group corner
    let gx0 = (x / 2) * 2;
    let gy0 = (y / 2) * 2;
    let slab_tone = (rnd(x, y, 125) - 0.5) * 0.12;
    if slab_tone.abs() > 0.03 {
        for yy in 1..15 {
            for xx in 1..15 {
                let cc = getc(c, ox + xx, oy + yy);
                c.set(ox + xx, oy + yy, shade(cc, 1.0 + slab_tone));
            }
        }
    }
    if (x / 2) % 2 == 0 && (y / 2) % 2 == 0 {
        let cx = (gx0 * 16 + 16) as f32;
        let cy = (gy0 * 16 + 16) as f32;
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let dx = gx as f32 + 0.5 - cx;
                let dy = gy as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx);
                let ring = (d - 11.0).abs() < 0.8;
                let ring2 = (d - 8.5).abs() < 0.5;
                let wave = d < 7.0 && (dy - (dx * 0.7).sin() * 2.2).abs() < 0.7;
                let petals = d > 8.5 && d < 11.0 && ((ang * 8.0).sin() > 0.6);
                if ring {
                    c.set(gx, gy, if dx + dy < 0.0 { teal } else { teal_d });
                } else if wave {
                    c.set(gx, gy, teal);
                    c.set(gx, gy + 1, teal_d);
                } else if ring2 || petals {
                    c.set(gx, gy, sr[1]);
                }
            }
        }
    } else if (x + y) % 2 == 0 {
        // small corner diamond
        for d in 0..3 {
            c.set(ox + 8 - d, oy + 5 + d, teal_d);
            c.set(ox + 8 + d, oy + 5 + d, teal_d);
            c.set(ox + 8 - d, oy + 11 - d, teal_d);
            c.set(ox + 8 + d, oy + 11 - d, teal_d);
        }
        c.set(ox + 8, oy + 8, teal);
    }
}

fn paint_carpet(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ox = x * 16;
    let oy = y * 16;
    let g = r.g;
    let isr = |c: char| c == 'm' || c == 'X';
    let mut l = x;
    while isr(g.at(l - 1, y)) {
        l -= 1;
    }
    let mut rr = x;
    while isr(g.at(rr + 1, y)) {
        rr += 1;
    }
    let mut t = y;
    while isr(g.at(x, t - 1)) {
        t -= 1;
    }
    let mut b = y;
    while isr(g.at(x, b + 1)) {
        b += 1;
    }
    let (x0, y0, x1, y1) = (l * 16, t * 16, rr * 16 + 15, b * 16 + 15);
    let (field, field_d, border, gold, gold_d) = if matches!(r.th, Theme::Shrine | Theme::Cave) {
        (hex("#24386e"), hex("#1a2850"), hex("#2a8a9a"), hex("#e8c860"), hex("#a07830"))
    } else {
        (hex("#a8323a"), hex("#7c2230"), hex("#2a4a7a"), hex("#ecc25a"), hex("#a8782c"))
    };
    let cxm = (x0 + x1) as f32 / 2.0;
    let cym = (y0 + y1) as f32 / 2.0;
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let e = (gx - x0).min(x1 - gx).min(gy - y0).min(y1 - gy);
            let col = if e == 0 {
                field_d
            } else if e == 1 {
                gold
            } else if e <= 3 {
                if (gx + gy) % 4 == 0 { gold_d } else { border }
            } else if e == 4 {
                gold_d
            } else {
                let dx = (gx as f32 + 0.5 - cxm).abs();
                let dy = (gy as f32 + 0.5 - cym).abs();
                let dm = dx + dy;
                let lat = ((gx - x0) + (gy - y0)).rem_euclid(8) == 0 || ((gx - x0) - (gy - y0)).rem_euclid(8) == 0;
                if (dm - 7.0).abs() < 0.8 || (dm < 3.0) {
                    gold
                } else if (dm - 9.0).abs() < 0.6 {
                    gold_d
                } else if lat {
                    field_d
                } else {
                    field
                }
            };
            c.set(gx, gy, col);
        }
    }
}

// ============================================================== ground decor (walkable + flat)

fn paint_decor(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ch = r.at(x, y);
    let ox = x * 16;
    let oy = y * 16;
    let pv;
    let p = if is_new(r.th) {
        pv = Pal { grass: veg(r.th, &r.p), ..r.p.clone() };
        &pv
    } else {
        &r.p
    };
    let fl = flowers(r.th);
    let cave = r.is_cave_like();
    match ch {
        ',' => {
            let n = 4 + rndi(x, y, 200, 3);
            for i in 0..n {
                let fx = ox + 2 + rndi(x * 7 + i, y, 201, 12);
                let fy = oy + 2 + rndi(x, y * 7 + i, 202, 11);
                let col = fl[rndi(x + i, y, 203, 5) as usize];
                let centre = if col == fl[1] { hex("#c86a20") } else { hex("#ffe070") };
                flower(c, fx, fy, col, centre, p.grass[1]);
            }
        }
        'f' => {
            // lush patch: darker leaves underneath, then many flowers in two tones
            for i in 0..14 {
                let lx = ox - 1 + rndi(x * 13 + i, y, 210, 17);
                let ly = oy + rndi(x, y * 13 + i, 211, 16);
                c.set(lx, ly, p.grass[1]);
                c.set(lx + 1, ly, p.grass[2]);
                c.set(lx, ly - 1, p.grass[3]);
            }
            let main = rndi(x, y, 212, 5) as usize;
            let alt = (main + 2) % 5;
            for i in 0..12 {
                let fx = ox + rndi(x * 11 + i, y, 213, 16);
                let fy = oy + 1 + rndi(x, y * 11 + i, 214, 14);
                let col = fl[if i % 3 == 0 { alt } else { main }];
                if i % 4 == 3 {
                    c.set(fx, fy, col);
                    c.set(fx, fy + 1, p.grass[1]);
                } else {
                    flower(c, fx, fy, col, if main == 1 { hex("#d06a24") } else { hex("#ffe070") }, p.grass[1]);
                }
            }
        }
        ';' => {
            for row in 0..4 {
                let base_y = oy + 4 + row * 4;
                for k in 0..9 {
                    let x0 = ox + k * 2 - 1 + (row % 2);
                    let h = 5 + rndi(x0, base_y, 220, 4);
                    let lean = rndi(x0, base_y, 221, 3) - 1;
                    for j in 0..h {
                        let px = x0 + (j * lean) / 3;
                        let py = base_y - j + 2;
                        let col = if j == 0 {
                            p.grass[0]
                        } else if j == h - 1 {
                            p.grass[4]
                        } else if j > h / 2 {
                            p.grass[3]
                        } else if k % 2 == 0 {
                            p.grass[1]
                        } else {
                            p.grass[2]
                        };
                        c.set(px, py, col);
                    }
                }
            }
        }
        'j' => {
            let (cap, capd, spot) = if is_ember(r.th) {
                (hex("#ff8a2a"), hex("#a8341a"), hex("#fff0a0"))
            } else if is_frost(r.th) {
                (hex("#8ac8f0"), hex("#3a6aa8"), hex("#ffffff"))
            } else if is_hollow(r.th) {
                (hex("#7af0f0"), hex("#2a7a9a"), hex("#e8ffff"))
            } else if cave {
                (hex("#5ae0e8"), hex("#2a8ab0"), hex("#e8ffff"))
            } else if rnd(x, y, 230) < 0.5 {
                (hex("#e04a3a"), hex("#982a2a"), hex("#fff4e0"))
            } else {
                (hex("#c8945a"), hex("#86603a"), hex("#f0d8a8"))
            };
            let stem = hex("#efe4cc");
            for i in 0..4 {
                let mx = ox + 3 + rndi(x * 5 + i, y, 231, 10);
                let my = oy + 6 + rndi(x, y * 5 + i, 232, 8);
                let s = if i == 0 { 3.0 } else { 2.0 };
                c.ellipse(mx as f32 + 1.5, my as f32 + 2.5, s, 1.2, with_alpha(p.ink, 0.25));
                c.rect(mx, my, 2, 3, stem);
                c.set(mx + 1, my + 2, shade(stem, 0.7));
                c.ellipse(mx as f32 + 1.0, my as f32, s + 0.6, s * 0.7, shade(capd, 0.7));
                c.ellipse(mx as f32 + 1.0, my as f32 - 0.5, s, s * 0.6, cap);
                c.set(mx, my - 1, spot);
                c.set(mx + 2, my, capd);
            }
        }
        'q' => {
            let stalk = [p.grass[1], p.grass[2], p.grass[3]];
            for i in 0..8 {
                let sx = ox + 1 + rndi(x * 9 + i, y, 240, 14);
                let h = 8 + rndi(x, y * 9 + i, 241, 7);
                let base = oy + 14 + rndi(x + i, y, 242, 2);
                let lean = rndi(x * 3 + i, y, 243, 3) - 1;
                for j in 0..h {
                    let px = sx + (j * lean) / 6;
                    c.set(px, base - j, stalk[(j * 3 / h) as usize % 3]);
                }
                let tx = sx + (h * lean) / 6;
                if i % 2 == 0 {
                    c.rect(tx, base - h - 3, 2, 4, hex("#6a3e22"));
                    c.set(tx, base - h - 3, hex("#9a6034"));
                    c.set(tx, base - h - 4, p.grass[3]);
                } else {
                    // arching leaf
                    for j in 0..4 {
                        c.set(px_leaf(sx, j, lean), base - h / 2 - j / 2, p.grass[3]);
                    }
                }
            }
            c.rect(ox + 1, oy + 15, 14, 1, p.grass[0]);
        }
        '2' => {
            let shell = match r.th {
                Theme::Ember | Theme::EmberCave => [hex("#6a6878"), hex("#2a2834"), hex("#0e0c14")],
                Theme::Frost | Theme::FrostCave => [hex("#ffffff"), hex("#c8e8f8"), hex("#7ab0d8")],
                Theme::Hollow => [hex("#f0e8ff"), hex("#b8a0f0"), hex("#6a50b0")],
                _ => [hex("#f8e8dc"), hex("#f0b8a8"), hex("#c88878")],
            };
            for i in 0..2 {
                let sx = ox + 2 + rndi(x * 3 + i, y, 250, 10);
                let sy = oy + 3 + rndi(x, y * 3 + i, 251, 9);
                for k in 0..3 {
                    c.set(sx + k, sy, shell[0]);
                    c.set(sx + k, sy + 1, if k == 1 { shell[2] } else { shell[1] });
                }
                c.set(sx + 1, sy - 1, shell[0]);
                c.set(sx + 1, sy + 2, shell[2]);
                c.set(sx + 3, sy + 1, p.sand[0]);
            }
            // starfish
            let sx = ox + 4 + rndi(x, y, 252, 8);
            let sy = oy + 4 + rndi(x, y, 253, 8);
            let st = match r.th {
                Theme::Ember | Theme::EmberCave => hex("#ff7a2a"),
                Theme::Frost | Theme::FrostCave => hex("#8aa8d8"),
                Theme::Hollow => hex("#7af0f0"),
                _ if rnd(x, y, 254) < 0.5 => hex("#f0703a"),
                _ => hex("#e85a6a"),
            };
            let sd = shade(st, 0.7);
            for (dx, dy) in [(0, -2), (0, -1), (-2, 0), (-1, 0), (1, 0), (2, 0), (-1, 1), (-2, 2), (1, 1), (2, 2), (0, 0)] {
                c.set(sx + dx, sy + dy, st);
            }
            c.set(sx, sy, mix(st, WHITE, 0.4));
            c.set(sx + 1, sy + 1, sd);
            c.set(sx + 2, sy + 3, p.sand[0]);
            c.set(sx - 2, sy + 3, p.sand[0]);
        }
        '3' => {
            // moss blob + scattered fallen leaves
            let (m0, m1, m2) = (p.moss[0], p.moss[1], p.moss[2]);
            for yy in -2..18 {
                for xx in -2..18 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let dx = (xx as f32 - 7.5) / 8.5;
                    let dy = (yy as f32 - 8.0) / 7.0;
                    let d = (dx * dx + dy * dy).sqrt() + (vnoise(gx as f32 / 3.0, gy as f32 / 3.0, 260) - 0.5) * 0.6;
                    if d < 0.85 {
                        let v = vnoise(gx as f32 / 2.5, gy as f32 / 2.5, 261);
                        c.set(gx, gy, if d > 0.72 { m0 } else if v > 0.62 { m2 } else { m1 });
                    }
                }
            }
            if is_new(r.th) {
                let lc = match r.th {
                    Theme::Ember | Theme::EmberCave => [hex("#ffcf5a"), hex("#ff7a26"), hex("#c8401a"), hex("#5a1e12")],
                    Theme::Frost | Theme::FrostCave => [WHITE, hex("#e8f4ff"), hex("#c8dcf2"), hex("#a8c0e4")],
                    _ => [p.moss[2], hex("#c8b0ff"), WHITE, p.moss[1]],
                };
                for i in 0..7 {
                    let lx = ox + 1 + rndi(x * 7 + i, y, 262, 14);
                    let ly = oy + 1 + rndi(x, y * 7 + i, 263, 14);
                    c.set(lx, ly, lc[rndi(x + i, y, 264, 4) as usize]);
                }
            } else if !cave {
                let lc = [hex("#e07a2a"), hex("#c84a2a"), hex("#e8b23a"), hex("#9a5a2a")];
                for i in 0..7 {
                    let lx = ox + 1 + rndi(x * 7 + i, y, 262, 14);
                    let ly = oy + 1 + rndi(x, y * 7 + i, 263, 14);
                    let col = lc[rndi(x + i, y, 264, 4) as usize];
                    c.set(lx, ly, col);
                    c.set(lx + 1, ly, col);
                    c.set(lx + 1, ly + 1, shade(col, 0.7));
                }
            } else {
                for i in 0..4 {
                    let lx = ox + 2 + rndi(x * 7 + i, y, 262, 12);
                    let ly = oy + 2 + rndi(x, y * 7 + i, 263, 12);
                    c.set(lx, ly, hex("#a0fff0"));
                }
            }
        }
        '4' => {
            let ir = ice_ramp(r.th);
            let wc = if is_frost(r.th) { [ir[1], ir[2], ir[3], WHITE] } else if cave { [p.water[4], p.water[3], p.water[2], p.water[1]] } else { [p.water[3], p.water[2], p.water[1], hex("#c8f0ff")] };
            for yy in 0..16 {
                for xx in -1..17 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let dx = (xx as f32 - 7.5) / 7.0;
                    let dy = (yy as f32 - 8.5) / 4.8;
                    let d = (dx * dx + dy * dy).sqrt() + (vnoise(gx as f32 / 4.0, gy as f32 / 3.0, 270) - 0.5) * 0.5;
                    if d < 1.15 && d >= 0.85 {
                        let cc = getc(c, gx, gy);
                        c.set(gx, gy, shade(cc, 0.78));
                    } else if d < 0.85 {
                        let v = (gy - oy) as f32 / 16.0;
                        let col = if v < 0.42 { wc[0] } else if v < 0.62 { wc[1] } else { wc[2] };
                        c.set(gx, gy, col);
                    }
                }
            }
            c.rect(ox + 5, oy + 7, 4, 1, wc[3]);
            c.rect(ox + 10, oy + 9, 2, 1, wc[3]);
            c.rect(ox + 4, oy + 5, 6, 1, shade(wc[0], 0.8));
        }
        'g' => {
            let sr = if cave { [p.cave[1], p.cave[2], p.cave[3], p.rock[4]] } else { [p.stone[1], p.stone[2], p.stone[3], p.stone[4]] };
            let sh = shade(getc(c, ox + 8, oy + 8), 0.7);
            for i in 0..7 {
                let sx = ox + 1 + rndi(x * 7 + i, y, 280, 13);
                let sy = oy + 1 + rndi(x, y * 7 + i, 281, 13);
                let big = i < 3;
                let tone = rndi(x + i, y, 282, 2) as usize;
                if big {
                    c.rect(sx, sy + 1, 4, 2, sh);
                    c.rect(sx, sy, 3, 2, sr[1 + tone]);
                    c.set(sx, sy, sr[3]);
                    c.set(sx + 2, sy + 1, sr[0]);
                } else {
                    c.set(sx + 1, sy + 1, sh);
                    c.set(sx, sy, sr[2 + tone.min(1)]);
                }
            }
        }
        'z' => {
            let sr = cobble_ramp(r.th);
            for i in 0..5 {
                let sx = ox + rndi(x * 5 + i, y, 290, 11);
                let sy = oy + 1 + rndi(x, y * 5 + i, 291, 10);
                let w = 3 + rndi(x + i, y, 292, 3);
                let h = 2 + rndi(x, y + i, 293, 2);
                c.rect(sx + 1, sy + h + 1, w, 1, with_alpha(p.ink, 0.35));
                c.rect(sx, sy, w, h + 1, sr[1]);
                c.rect(sx, sy, w, h, sr[2]);
                c.rect(sx, sy, w, 1, sr[4]);
                c.set(sx + w - 1, sy, sr[3]);
                if rnd(x + i, y, 294) < 0.4 {
                    c.set(sx + 1, sy, p.moss[1]);
                }
            }
        }
        '7' => paint_vent(r, c, x, y),
        'k' => {
            let lr = [shade(p.leaf[0], 0.8), p.leaf[1], p.leaf[2], p.leaf[3], p.leaf[4]];
            for s in 0..3 {
                let bx = ox + 3 + s * 5 + rndi(x + s, y, 300, 2);
                let h = 11 + rndi(x, y + s, 301, 5);
                let ph0 = s as f32 * 1.7 + x as f32;
                for j in 0..h {
                    let wob = ((j as f32 * 0.45 + ph0).sin() * 1.5).round() as i32;
                    let py = oy + 15 - j;
                    c.set(bx + wob - 1, py, lr[0]);
                    c.set(bx + wob, py, lr[2]);
                    c.set(bx + wob + 1, py, lr[0]);
                    if j % 3 == 1 && j < h - 2 {
                        let side = if (j / 3 + s) % 2 == 0 { -1 } else { 1 };
                        for k in 1..=3 {
                            c.set(bx + wob + side * k, py - k / 2, if k == 3 { lr[4] } else { lr[3] });
                            c.set(bx + wob + side * k, py - k / 2 + 1, lr[1]);
                        }
                    }
                }
                let ty = oy + 15 - h;
                c.rect(bx - 1, ty - 1, 3, 2, hex("#8a8a30"));
                c.set(bx - 1, ty - 1, hex("#e0e080"));
            }
        }
        _ => {}
    }
}

fn px_leaf(sx: i32, j: i32, lean: i32) -> i32 {
    sx + if lean >= 0 { j } else { -j }
}

// ============================================================== shadows

fn cast_len(ch: char, world: bool) -> i32 {
    match ch {
        'H' | 'n' | 'D' => 6,
        'R' | 'r' => 9,
        'L' => 11,
        'h' => 4,
        '#' | 'W' => {
            if world {
                5
            } else {
                7
            }
        }
        'C' => 5,
        'B' => 4,
        'S' => 5,
        'Q' => 2,
        '6' => 4,
        _ => 0,
    }
}

fn compute_shadows(r: &mut R) {
    let g = r.g;
    let world = r.world;
    let cl: Vec<i32> = g.cells.iter().map(|&c| cast_len(c, world)).collect();
    let gw = g.w;
    let castat = |x: i32, y: i32| -> i32 {
        if x < 0 || y < 0 || x >= r.pw || y >= r.ph {
            return 0;
        }
        cl[((y / 16) * gw + x / 16) as usize]
    };
    let mut sh = vec![1.0f32; (r.pw * r.ph) as usize];
    for y in 0..r.ph {
        for x in 0..r.pw {
            if castat(x, y) > 0 {
                continue;
            }
            for d in 1..=11 {
                let l = castat(x - d, y - (d + 1) / 2);
                if l >= d {
                    let edge = d >= l - 1;
                    if !edge || bayer(x, y) < 0.5 {
                        sh[(y * r.pw + x) as usize] = 0.66;
                    }
                    break;
                }
            }
        }
    }
    for (i, v) in sh.into_iter().enumerate() {
        r.shade[i] = r.shade[i].min(v);
    }
    // trees, objects and features
    let ow = r.world;
    for y in 0..g.h {
        for x in 0..g.w {
            let ch = g.at(x, y);
            let (fx, fy) = ((x * 16) as f32, (y * 16) as f32);
            match ch {
                'T' | 'K' => {
                    if ow {
                        r.shade_ellipse(fx + 10.0, fy + 13.5, 8.0, 3.5, 0.7);
                    } else {
                        r.shade_ellipse(fx + 11.0, fy + 12.0, 14.0, 6.5, 0.64);
                    }
                }
                'P' => {
                    if ow {
                        r.shade_ellipse(fx + 10.0, fy + 13.5, 7.0, 3.0, 0.7);
                    } else {
                        r.shade_ellipse(fx + 11.0, fy + 13.0, 10.0, 4.5, 0.64);
                    }
                }
                'F' => r.shade_ellipse(fx + 10.0, fy + 13.0, 11.0, 4.5, 0.68),
                'l' | '8' | 'E' | 'U' | 'I' | 'J' => r.shade_ellipse(fx + 10.0, fy + 14.0, 6.0, 2.6, 0.66),
                't' => r.shade_ellipse(fx + 10.0, fy + 13.5, 8.0, 3.5, 0.66),
                'o' | 'i' => r.shade_ellipse(fx + 10.0, fy + 13.5, 7.5, 3.0, 0.66),
                'O' => r.shade_ellipse(fx + 10.0, fy + 13.5, 9.5, 4.0, 0.64),
                'u' | 'v' | '9' | 'Z' | '@' | 'N' | 'V' | 'G' => r.shade_ellipse(fx + 10.0, fy + 14.0, 8.0, 3.0, 0.68),
                'd' | '1' | 'A' | 'M' | 'X' | 'x' => r.shade_ellipse(fx + 9.0, fy + 14.5, 9.0, 2.8, 0.7),
                _ => {}
            }
        }
    }
    // forest floor: dappled darkness under dense canopy
    for y in 0..g.h {
        for x in 0..g.w {
            let mut n = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if matches!(g.at(x + dx, y + dy), 'T' | 'K' | 'P') {
                        n += 1;
                    }
                }
            }
            if n >= 4 {
                for yy in 0..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (x * 16 + xx, y * 16 + yy);
                        let dap = vnoise(gx as f32 / 5.0, gy as f32 / 4.0, 700);
                        if dap < 0.68 || n >= 7 {
                            r.shade_at(gx, gy, if n >= 7 { 0.6 } else { 0.72 });
                        }
                    }
                }
            }
        }
    }
    // piers shade the water just below them
    for y in 0..g.h {
        for x in 0..g.w {
            if g.at(x, y) == 'p' && is_water(g.at(x, y + 1)) {
                for yy in 0..4 {
                    for xx in 0..16 {
                        r.shade_at(x * 16 + xx + 2, (y + 1) * 16 + yy, 0.6);
                    }
                }
            }
        }
    }
}

fn shadow_col(c: Color, s: f32) -> Color {
    Color::new(c.r * s * 0.94 + (1.0 - s) * 0.03, c.g * s * 0.97 + (1.0 - s) * 0.05, c.b * s + (1.0 - s) * 0.16, 1.0)
}

fn apply_shade(r: &R, c: &mut Canvas) {
    for (i, p) in c.px.iter_mut().enumerate() {
        let s = r.shade[i];
        if s < 1.0 && p[3] > 3 {
            let col = shadow_col(Color::from_rgba(p[0], p[1], p[2], 255), s);
            *p = [(col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8, 255];
        }
    }
}

// ============================================================== cliffs & mountains

fn draw_cliff(r: &R, c: &mut Canvas, x: i32, y: i32, cave: bool) {
    let g = r.g;
    let p = &r.p;
    let isc = |ch: char| if cave { ch == 'C' } else { is_cliff(ch) };
    let isc_oob = |ch: char| ch == '\0' || isc(ch);
    let ox = x * 16;
    let oy = y * 16;
    let mut below = 0;
    while isc(g.at(x, y + 1 + below)) {
        below += 1;
    }
    let mut above = 0;
    while above < 4 && isc_oob(g.at(x, y - 1 - above)) {
        above += 1;
    }
    let face_n = 2;
    let run = above + 1 + below;
    let is_face = below < face_n;
    let face_top_row = if run >= face_n { y + below - (face_n - 1) } else { y - above };
    let seed = if cave { 401 } else { 403 };
    let rk = &p.rock;
    let left_open = !isc_oob(g.at(x - 1, y));
    let right_open = !isc_oob(g.at(x + 1, y));
    if is_face {
        let fy0 = face_top_row * 16;
        let fh = ((y + below) * 16 + 16 - fy0) as f32;
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let fy = (gy - fy0) as f32 / fh; // 0 top of face .. 1 bottom
                let (d1, d2, id, vx, vy) = vor(gx as f32, gy as f32 * 0.3, 5.5, seed);
                let e = (d2 - d1) * 5.5;
                let mut v = 2.2 + idf(id) * 0.8 - fy * 1.2;
                if e < 0.8 {
                    v = 0.45;
                } else if vx < -0.14 {
                    v += 0.95;
                } else if vx > 0.16 {
                    v -= 0.85;
                }
                // strata
                let sy = gy as f32 + vnoise(gx as f32 / 7.0, (id % 7) as f32, seed + 5) * 3.0;
                let sr = sy.rem_euclid(10.0);
                if sr < 1.0 && e >= 0.8 {
                    v = v.min(0.9);
                } else if sr < 2.0 && e >= 0.8 {
                    v += 0.5;
                }
                let _ = (d1, vy);
                let mut col = ramp(rk, v, gx, gy);
                if is_new(r.th) {
                    col = face_new(r, gx, gy, fy, col);
                } else if cave && e >= 0.8 && vx < -0.14 && rnd(gx, gy / 2, 409) < 0.18 {
                    col = mix(col, hex("#9af0ff"), 0.45);
                }
                c.set(gx, gy, col);
            }
        }
        // ends of the face round off into shadow
        for yy in 0..16 {
            if left_open {
                c.set(ox, oy + yy, rk[0]);
                c.set(ox + 1, oy + yy, mix(getc(c, ox + 1, oy + yy), rk[3], 0.4));
            }
            if right_open {
                c.set(ox + 15, oy + yy, rk[0]);
                c.set(ox + 14, oy + yy, rk[1]);
                c.set(ox + 13, oy + yy, mix(getc(c, ox + 13, oy + yy), rk[0], 0.4));
            }
        }
        // base: dark contact line where the face meets the ground
        let over_void = g.at(x, y + 1) == '?';
        if below == 0 && over_void {
            // floating rock: the face ends in a jagged underside hanging over the abyss
            for xx in 0..16 {
                let gx = ox + xx;
                let cut = 11 + (vnoise(gx as f32 / 2.5, y as f32, seed + 9) * 6.0) as i32;
                for yy in cut..16 {
                    c.px[((oy + yy) * r.pw + gx) as usize] = [0, 0, 0, MK_VOID];
                }
                if cut < 16 {
                    c.set(gx, oy + cut - 1, p.ink);
                }
            }
        } else if below == 0 {
            for xx in 0..16 {
                let h = 1 + (vnoise((ox + xx) as f32 / 3.0, 0.0, seed + 7) * 2.5) as i32;
                for k in 0..h {
                    c.set(ox + xx, oy + 15 - k, if k == 0 { rk[0] } else { rk[1] });
                }
            }
        }
        // moss & hanging vines from the lip (not in caves; caves get wet drips)
        if y == face_top_row {
            for xx in 0..16 {
                let gx = ox + xx;
                let hv = vnoise(gx as f32 / 3.0, 3.0, seed + 11);
                if is_new(r.th) {
                    face_hangings(r, c, gx, oy, hv, cave);
                } else if !cave {
                    let len = if hv > 0.55 { ((hv - 0.55) * 30.0) as i32 } else { 0 } + rndi(gx, 0, seed + 12, 2);
                    for k in 0..len.min(14) {
                        let col = if k == len - 1 { p.moss[0] } else if (k + gx) % 3 == 0 { p.moss[2] } else { p.moss[1] };
                        c.set(gx, oy + k, col);
                    }
                    if len > 4 && gx % 3 == 0 {
                        c.set(gx + 1, oy + len / 2, p.moss[2]);
                    }
                } else if hv > 0.62 {
                    let len = ((hv - 0.62) * 20.0) as i32 + 2;
                    for k in 0..len {
                        c.set(gx, oy + 1 + k, if k == len - 1 { hex("#6ae0f0") } else { p.rock[3] });
                    }
                }
            }
            // lip on top if there is no plateau above
            if run < face_n + 1 || !isc_oob(g.at(x, y - 1)) {
                draw_lip(r, c, x, y, cave, 0);
            }
        }
        // crystal seams in cave walls
        if (cave || is_hollow(r.th)) && rnd(x, y, 155) < 0.22 {
            let px = ox + 3 + rndi(x, y, 156, 9);
            let py = oy + 4 + rndi(x, y, 157, 7);
            let cr = crystal_cols(r.th);
            for k in 0..4 {
                c.set(px, py + k, cr[1]);
                c.set(px + 1, py + k - 1, cr[2]);
                c.set(px + 2, py + k, cr[0]);
            }
            c.set(px + 1, py - 2, cr[3]);
            c.set(px - 1, py + 2, cr[2]);
            c.set(px - 1, py + 3, cr[1]);
        }
    } else {
        // plateau top
        let depth = below - (face_n - 1); // 1 = directly above face
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let col = if cave {
                    let n = fbm(gx as f32 / 12.0, gy as f32 / 12.0, 411);
                    let dpx = (depth - 1) as f32 * 16.0 + (16 - yy) as f32;
                    let v = 2.2 + (n - 0.5) * 1.4 - (dpx / 24.0).min(2.0);
                    ramp(&[p.ink, rk[0], rk[1], rk[2], rk[3]], v + 0.6, gx, gy)
                } else if is_new(r.th) {
                    let rocky = vnoise(gx as f32 / 7.0, gy as f32 / 7.0, 412);
                    if rocky > 0.7 && !is_frost(r.th) { r.rocky_px(gx, gy) } else { shade(r.ground_new(gx, gy), 0.9) }
                } else {
                    let v = r.grass_v(gx, gy).0 - 0.35;
                    let rocky = vnoise(gx as f32 / 7.0, gy as f32 / 7.0, 412);
                    if rocky > 0.68 {
                        r.rocky_px(gx, gy)
                    } else {
                        ramp(&p.grass, v.clamp(0.8, 3.2), gx, gy)
                    }
                };
                c.set(gx, gy, col);
            }
        }
        if depth == 1 {
            draw_lip(r, c, x, y + 1, cave, 1);
        }
        // side rims
        let top_open = !isc_oob(g.at(x, y - 1));
        for i in 0..16 {
            if left_open {
                c.set(ox, oy + i, rk[0]);
                c.set(ox + 1, oy + i, rk[2]);
                c.set(ox + 2, oy + i, if cave { rk[1] } else { p.grass[1] });
            }
            if right_open {
                c.set(ox + 15, oy + i, rk[0]);
                c.set(ox + 14, oy + i, rk[1]);
                c.set(ox + 13, oy + i, if cave { rk[1] } else { p.grass[0] });
            }
            if top_open {
                c.set(ox + i, oy, rk[0]);
                c.set(ox + i, oy + 1, rk[3]);
                c.set(ox + i, oy + 2, if cave { rk[2] } else { p.grass[4] });
            }
        }
    }
}

/// Grass/rock overhang along the top of a cliff face (drawn at the top of cell (x,y);
/// `up` = 1 means the lip belongs to the plateau cell above and is drawn at its bottom).
fn draw_lip(r: &R, c: &mut Canvas, x: i32, y: i32, cave: bool, up: i32) {
    let p = &r.p;
    let ox = x * 16;
    let oy = y * 16;
    for xx in 0..16 {
        let gx = ox + xx;
        let d = 2 + (vnoise(gx as f32 / 2.5, y as f32 * 3.0, 153) * 3.0) as i32;
        if is_frost(r.th) {
            // heavy snow overhang
            let d = d + 1;
            for k in 0..d {
                c.set(gx, oy - up * 3 + k, if k == 0 { hex("#ffffff") } else if k < d - 1 { p.grass[3] } else { p.grass[1] });
            }
            c.set(gx, oy - up * 3 + d, p.rock[0]);
        } else if is_hollow(r.th) && !cave {
            for k in 0..d {
                c.set(gx, oy - up * 3 + k, if k == 0 { p.moss[2] } else if k == 1 { p.grass[4] } else { p.grass[3] });
            }
            c.set(gx, oy - up * 3 + d, p.ink);
        } else if cave {
            for k in 0..d {
                c.set(gx, oy - up * 2 + k, if k == 0 { p.rock[3] } else { p.rock[2] });
            }
            c.set(gx, oy - up * 2 + d, p.rock[0]);
        } else {
            for k in 0..d {
                c.set(gx, oy - up * 3 + k, if k == 0 { p.grass[4] } else if k == 1 { p.grass[3] } else { p.grass[2] });
            }
            c.set(gx, oy - up * 3 + d, p.grass[0]);
            c.set(gx, oy - up * 3 + d + 1, mix(p.grass[0], p.rock[0], 0.6));
        }
    }
}

fn draw_mountain(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let g = r.g;
    let p = &r.p;
    let rk = &p.rock;
    let inner = [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().all(|(dx, dy)| matches!(g.at(x + dx, y + dy), '#' | '\0'));
    for k in 0..2 {
        let cx = x as f32 * 16.0 + 4.0 + k as f32 * 8.0 + (rnd(x, y + k, 801) - 0.5) * 4.0;
        let base = y as f32 * 16.0 + 12.0 + k as f32 * 4.0;
        let hgt = 15.0 + rnd(x + k, y, 802) * 8.0 + if inner { 5.0 } else { 0.0 };
        let hw = 8.0 + rnd(x, y + k, 803) * 3.0;
        let apex = base - hgt;
        let ridge_seed = 810 + (x * 7 + y * 13 + k) as u32;
        for yy in apex.floor() as i32..=base as i32 {
            let t = (yy as f32 - apex) / hgt;
            let w = hw * t.powf(0.8);
            for xx in (cx - w - 1.0).floor() as i32..=(cx + w + 1.0).ceil() as i32 {
                let dx = xx as f32 + 0.5 - cx;
                if dx.abs() > w {
                    continue;
                }
                let ridge = (vnoise(yy as f32 / 3.0, 0.0, ridge_seed) - 0.5) * 3.0 * t;
                let lit = dx < ridge;
                let rel = (dx - ridge) / w.max(1.0);
                let mut v = if lit { 3.0 - rel.abs() * 0.4 } else { 1.2 - rel * 0.3 };
                // crease lines
                let cre = ((dx * 0.9 + yy as f32 * 0.5) * 0.55).sin();
                if cre > 0.93 && t > 0.3 {
                    v -= 0.9;
                }
                v -= t * 0.5;
                let cap_t = match r.th {
                    Theme::Frost => 0.55,
                    Theme::Ember => 0.3,
                    Theme::Hollow => 0.0,
                    _ => 0.38,
                };
                let snow = (inner || r.th == Theme::Frost) && t < cap_t + (vnoise(xx as f32 / 2.0, 1.0, 820) - 0.5) * 0.2;
                let col = if dx.abs() > w - 1.0 {
                    rk[0]
                } else if snow && r.th == Theme::Ember && hash2(x, y + k, 822) > 0.25 {
                    // ash-grey summit
                    if lit { hex("#8a8088") } else { hex("#4e464e") }
                } else if snow && r.th == Theme::Ember {
                    // glowing crater rim and lava running down the lit face
                    if t < 0.1 { hex("#ffd060") } else if (dx - ridge * 0.5).abs() < 1.0 + t { hex("#ff7a20") } else { ramp(&lava_ramp(), 1.5 + (1.0 - t / 0.3) * 1.5, xx, yy) }
                } else if snow {
                    if lit { hex("#f8fcff") } else { hex("#a8bcd8") }
                } else if r.th == Theme::Hollow && lit && rel.abs() > 0.8 {
                    r.p.moss[2]
                } else if r.th == Theme::Hollow && t > 0.85 {
                    mix(ramp(rk, v, xx, yy), r.p.moss[0], 0.5)
                } else {
                    let mut col = ramp(rk, v, xx, yy);
                    if r.th == Theme::Ember && !lit && hash2(xx, yy, 821) > 0.97 && t > 0.5 {
                        col = hex("#c8401a");
                    }
                    col
                };
                c.set(xx, yy, col);
            }
        }
    }
}

// ============================================================== walls

fn draw_step(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ox = x * 16;
    let oy = y * 16;
    let s = cobble_ramp(r.th);
    c.rect(ox + 2, oy, 12, 4, s[0]);
    c.rect(ox + 2, oy, 12, 3, s[2]);
    c.rect(ox + 2, oy, 12, 1, s[4]);
    c.rect(ox + 3, oy + 1, 10, 1, s[3]);
    c.rect(ox + 3, oy + 4, 12, 1, with_alpha(r.p.ink, 0.3));
}

fn draw_wall(r: &R, c: &mut Canvas, x: i32, y: i32, ch: char) {
    let g = r.g;
    let th = r.th;
    let ox = x * 16;
    let oy = y * 16;
    let p = &r.p;
    match ch {
        'H' | 'n' | 'D' => {
            if ch == 'D' && (g.at(x - 1, y) == 'L' || g.at(x + 1, y) == 'L') {
                draw_lighthouse(r, c, x, y, true);
                draw_door(r, c, x, y, true);
                return;
            }
            if ch == 'D' && (g.at(x - 1, y) == 'S' || g.at(x + 1, y) == 'S') {
                // a door set into a hall / tower wall
                draw_inner_wall(r, c, x, y, true);
                draw_door(r, c, x, y, true);
                return;
            }
            if is_ember(th) || is_frost(th) {
                draw_house_wall_new(r, c, x, y, ch);
                return;
            }
            let left_end = !is_hwall(g.at(x - 1, y));
            let right_end = !is_hwall(g.at(x + 1, y));
            let top = !is_hwall(g.at(x, y - 1));
            let bottom = !is_hwall(g.at(x, y + 1));
            let mut lx = x;
            while is_hwall(g.at(lx - 1, y)) {
                lx -= 1;
            }
            let past = th == Theme::Past;
            let beam = c4(["#2e1c14", "#4e3020", "#6e4a2e", "#8e6640"]);
            if past {
                // horizontal log wall
                let lr = c5(["#3a2416", "#5c3a22", "#7e5430", "#a07040", "#bc8c58"]);
                for yy in 0..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (ox + xx, oy + yy);
                        let ly = gy.rem_euclid(5);
                        let mut v = match ly {
                            0 => 3.4,
                            1 => 2.6,
                            2 => 2.2,
                            3 => 1.5,
                            _ => 0.3,
                        };
                        v += (vnoise(gx as f32 / 6.0, gy as f32 / 5.0 * 3.0, 161) - 0.5) * 0.8;
                        c.set(gx, gy, ramp(&lr, v, gx, gy));
                    }
                }
                for (end, ex) in [(left_end, ox), (right_end, ox + 12)] {
                    if end {
                        for ly in (0..16).step_by(5) {
                            let cy = oy + ly + 2;
                            c.ellipse(ex as f32 + 2.0, cy as f32, 2.5, 2.2, lr[0]);
                            c.ellipse(ex as f32 + 2.0, cy as f32, 1.6, 1.4, hex("#c8a070"));
                            c.set(ex + 2, cy, hex("#8a6040"));
                        }
                    }
                }
            } else {
                let pl = c4(["#c0ae90", "#d8c8a8", "#ecdec0", "#faf0d8"]);
                for yy in 0..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (ox + xx, oy + yy);
                        let v = 2.1 + (fbm(gx as f32 / 6.0, gy as f32 / 6.0, 162) - 0.5) * 1.4;
                        c.set(gx, gy, ramp(&pl, v, gx, gy));
                    }
                }
                // diagonal braces in upper rows
                if !bottom && ch == 'H' {
                    let flip = (x - lx) % 2 == 1;
                    for i in 2..14 {
                        let bx = if flip { ox + 15 - i } else { ox + i };
                        c.set(bx, oy + i, beam[2]);
                        c.set(bx, oy + i + 1, beam[1]);
                    }
                }
                // posts every third column
                if !left_end && (x - lx) % 3 == 0 {
                    c.rect(ox, oy, 2, 16, beam[2]);
                    c.set(ox, oy, beam[3]);
                    c.rect(ox + 2, oy, 1, 16, beam[0]);
                }
                if !bottom {
                    c.rect(ox, oy + 14, 16, 2, beam[2]);
                    c.rect(ox, oy + 14, 16, 1, beam[3]);
                }
                if left_end {
                    c.rect(ox, oy, 3, 16, beam[2]);
                    c.rect(ox, oy, 1, 16, beam[3]);
                    c.rect(ox + 3, oy, 1, 16, beam[0]);
                }
                if right_end {
                    c.rect(ox + 13, oy, 3, 16, beam[1]);
                    c.rect(ox + 12, oy, 1, 16, beam[0]);
                }
            }
            if top {
                // eave shadow + top beam
                c.rect(ox, oy, 16, 3, beam[1]);
                c.rect(ox, oy + 2, 16, 1, beam[0]);
                for yy in 3..6 {
                    for xx in 0..16 {
                        if (yy == 5 && bayer(ox + xx, oy + yy) < 0.5) || yy < 5 {
                            let cc = getc(c, ox + xx, oy + yy);
                            c.set(ox + xx, oy + yy, shade(cc, 0.78));
                        }
                    }
                }
            }
            if bottom {
                // stone foundation
                let s = cobble_ramp(th);
                for yy in 12..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (ox + xx, oy + yy);
                        let row = (gy - oy - 12) / 2;
                        let bx = (gx + row * 3).rem_euclid(6);
                        let v = if bx == 0 || (gy - oy) % 2 == 1 && yy == 15 { 0.4 } else if (gy - oy) == 12 { 3.5 } else { 2.0 + rnd((gx + row * 3) / 6, row, 163) };
                        c.set(gx, gy, ramp(&s, v, gx, gy));
                    }
                }
            }
            if ch == 'n' {
                draw_window(r, c, x, y, past);
            }
            if ch == 'D' {
                draw_door(r, c, x, y, false);
            }
        }
        'h' => {
            let s = cobble_ramp(th);
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let row = gy.div_euclid(5);
                    let ry = gy.rem_euclid(5);
                    let off = if row % 2 == 0 { 0 } else { 4 };
                    let bxi = (gx + off).div_euclid(8);
                    let bx = (gx + off).rem_euclid(8);
                    let mut v = 1.7 + rnd(bxi, row, 171) * 1.1 + (vnoise(gx as f32 / 4.0, gy as f32 / 4.0, 172) - 0.5) * 0.5;
                    if ry == 0 || bx == 0 {
                        v += 0.9;
                    }
                    if ry == 4 || bx == 7 {
                        v = 0.3;
                    }
                    c.set(gx, gy, ramp(&s, v, gx, gy));
                }
            }
            if g.at(x, y - 1) != 'h' {
                c.rect(ox, oy, 16, 3, s[3]);
                c.rect(ox, oy, 16, 1, s[4]);
                c.rect(ox, oy + 3, 16, 1, s[0]);
                for xx in 0..16 {
                    if vnoise((ox + xx) as f32 / 3.0, y as f32, 173) > 0.6 {
                        c.set(ox + xx, oy + 1, p.moss[1]);
                        c.set(ox + xx, oy + 4, p.moss[0]);
                    }
                }
            }
            if g.at(x, y + 1) != 'h' {
                c.rect(ox, oy + 15, 16, 1, s[0]);
            }
        }
        'L' => draw_lighthouse(r, c, x, y, false),
        'B' => draw_inner_wall(r, c, x, y, false),
        'S' => draw_inner_wall(r, c, x, y, true),
        _ => {}
    }
}

fn draw_window(r: &R, c: &mut Canvas, x: i32, y: i32, past: bool) {
    let ox = x * 16;
    let oy = y * 16;
    let frame = hex("#4e3020");
    if past {
        c.rect(ox + 3, oy + 4, 10, 8, frame);
        c.rect(ox + 4, oy + 5, 8, 6, hex("#2a1a14"));
        c.rect(ox + 4, oy + 9, 8, 2, hex("#a8642a"));
        c.rect(ox + 5, oy + 10, 6, 1, hex("#f0b050"));
        // reed blind rolled at top
        c.rect(ox + 4, oy + 5, 8, 2, hex("#c8a060"));
        c.rect(ox + 4, oy + 6, 8, 1, hex("#8a6a38"));
        c.rect(ox + 2, oy + 12, 12, 1, hex("#6e4a2e"));
        return;
    }
    let shutter = hex("#3a8a7a");
    let shutter_d = hex("#266058");
    // shutters
    for sx in [ox, ox + 13] {
        c.rect(sx, oy + 3, 3, 10, shutter);
        for k in 0..4 {
            c.rect(sx, oy + 4 + k * 2, 3, 1, shutter_d);
        }
    }
    c.rect(ox + 3, oy + 2, 10, 11, frame);
    for yy in 0..8 {
        for xx in 0..8 {
            let t = yy as f32 / 8.0;
            let mut col = mix(hex("#c4ecff"), hex("#3a62a8"), t * 1.1);
            if (xx as i32 - yy as i32 + 1).abs() <= 1 && yy < 6 || xx + yy == 9 {
                col = mix(col, WHITE, 0.5);
            }
            c.set(ox + 4 + xx, oy + 3 + yy, col);
        }
    }
    c.rect(ox + 7, oy + 3, 2, 8, frame);
    c.rect(ox + 4, oy + 6, 8, 1, frame);
    // flower box
    c.rect(ox + 2, oy + 12, 12, 3, hex("#7a4a2a"));
    c.rect(ox + 2, oy + 12, 12, 1, hex("#a06a3a"));
    c.rect(ox + 2, oy + 15, 12, 1, hex("#3a2216"));
    let fl = [hex(FLOWERS[2]), hex(FLOWERS[4]), hex(FLOWERS[1]), hex(FLOWERS[0])];
    for i in 0..6 {
        let fx = ox + 3 + i * 2;
        c.set(fx, oy + 11, r.p.leaf[3]);
        c.set(fx + 1, oy + 11, r.p.leaf[2]);
        c.set(fx, oy + 10 - (i % 2), fl[((x + i) % 4) as usize]);
    }
}

fn draw_door(r: &R, c: &mut Canvas, x: i32, y: i32, stone: bool) {
    let ox = x * 16;
    let oy = y * 16;
    let past = r.th == Theme::Past && !stone;
    if past {
        // dark doorway with a woven curtain
        c.rect(ox + 2, oy + 1, 12, 15, hex("#2e1c14"));
        c.rect(ox + 3, oy + 2, 10, 14, hex("#1a1010"));
        for xx in 0..10 {
            let col = if (xx / 2) % 2 == 0 { hex("#c85a3a") } else { hex("#e8c070") };
            for yy in 0..10 {
                if yy < 8 + (xx % 3) {
                    c.set(ox + 3 + xx, oy + 2 + yy, if yy % 4 == 3 { shade(col, 0.75) } else { col });
                }
            }
        }
        c.rect(ox + 2, oy + 1, 12, 1, hex("#6e4a2e"));
        return;
    }
    let fr = if stone { c4(["#5a5458", "#8a8284", "#b4aca8", "#dcd4cc"]) } else { c4(["#2e1c14", "#4e3020", "#6e4a2e", "#8e6640"]) };
    // arched frame
    for yy in 0..16 {
        for xx in 1..15 {
            let dx = xx as f32 - 7.5;
            let arch = yy as f32 >= 4.0 - (16.0 - dx * dx).max(0.0).sqrt() * 0.9 + 0.0;
            if arch {
                c.set(ox + xx, oy + yy, fr[1]);
            }
        }
    }
    let door = c4(["#3e2214", "#6a3c22", "#8c5430", "#a86c3e"]);
    for yy in 2..16 {
        for xx in 3..13 {
            let dx = xx as f32 - 7.5;
            if (yy as f32) < 5.0 - (12.0 - dx * dx).max(0.0).sqrt() * 0.9 {
                continue;
            }
            let plank = (xx - 3) % 3 == 2;
            let v = if plank { 0.3 } else if xx == 3 { 2.8 } else { 2.0 + rnd(xx / 3, x, 164) * 0.6 };
            c.set(ox + xx, oy + yy, ramp(&door, v, ox + xx, oy + yy));
        }
    }
    for by in [oy + 5, oy + 12] {
        c.rect(ox + 3, by, 10, 1, hex("#2a2a34"));
        c.set(ox + 4, by, hex("#6a6a78"));
    }
    c.rect(ox + 10, oy + 9, 2, 2, hex("#f0c850"));
    c.set(ox + 11, oy + 10, hex("#a07020"));
    c.rect(ox + 1, oy + 15, 14, 1, fr[0]);
}

fn draw_lighthouse(r: &R, c: &mut Canvas, x: i32, y: i32, _door: bool) {
    let g = r.g;
    let isl = |ch: char| ch == 'L' || ch == 'D';
    let ox = x * 16;
    let oy = y * 16;
    let mut left = x;
    while isl(g.at(left - 1, y)) {
        left -= 1;
    }
    let mut right = x;
    while isl(g.at(right + 1, y)) {
        right += 1;
    }
    let mut top = y;
    while isl(g.at(x, top - 1)) {
        top -= 1;
    }
    let span = ((right - left + 1) * 16) as f32;
    let is_top = y == top;
    let red = c5(["#5a1a22", "#8a2a2e", "#b83a3a", "#d8584a", "#f07a62"]);
    let white = c5(["#6a6670", "#9c98a0", "#cac6c4", "#ece6dc", "#fffaf0"]);
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let u = ((x - left) * 16 + xx) as f32 / span;
            // taper: tower narrows towards the top
            let rows_from_top = (gy - top * 16) as f32;
            let taper = (1.0 - rows_from_top / 80.0).max(0.0) * 0.12;
            if u < taper || u > 1.0 - taper {
                continue;
            }
            let uu = (u - taper) / (1.0 - taper * 2.0);
            let cyl = (PI * uu).sin();
            let mut v = 0.6 + cyl * 3.2 - (uu - 0.35).max(0.0) * 2.4;
            if (uu - 0.28).abs() < 0.04 {
                v += 0.8;
            }
            let band = ((gy - top * 16) / 14) % 2 == 1;
            if gy.rem_euclid(5) == 4 {
                v -= 0.6;
            }
            let rp = if band { &red } else { &white };
            c.set(gx, gy, ramp(rp, v, gx, gy));
            if uu < 0.03 || uu > 0.97 {
                c.set(gx, gy, r.p.ink);
            }
        }
    }
    // small windows
    if !is_top && (y - top) % 2 == 0 && x == (left + right) / 2 + 1 && g.at(x, y + 1) == 'L' {
        c.rect(ox + 2, oy + 4, 4, 6, hex("#2a2a3a"));
        c.rect(ox + 3, oy + 5, 2, 4, if is_frost(r.th) { hex("#3a4a6a") } else { hex("#ffd870") });
    }
    if is_top {
        // gallery deck, lantern room, dome — the room pokes up into the tile above
        let gl = if is_frost(r.th) { c4(["#141c30", "#22304c", "#34466a", "#4e648a"]) } else { c4(["#ffb040", "#ffd060", "#ffe890", "#fffce0"]) };
        let before = if is_frost(r.th) { Some(snap(c, ox, oy - 12, 16, 16)) } else { None };
        let iron = c3(["#1a1a28", "#2e2e40", "#4a4a5e"]);
        for yy in -10..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let u = ((x - left) * 16 + xx) as f32 / span;
                let cyl = (PI * u).sin();
                if yy >= 11 {
                    if u > 0.04 && u < 0.96 {
                        let col = if yy == 11 { iron[2] } else if yy == 15 { iron[0] } else if (gx % 3) == 0 { iron[0] } else { mix(iron[1], iron[2], cyl) };
                        c.set(gx, gy, col);
                    }
                } else if yy >= 2 && u > 0.2 && u < 0.8 {
                    let mull = (((u - 0.2) * span) as i32) % 6 == 0;
                    let col = if mull { iron[0] } else { ramp(&gl, 1.0 + cyl * 2.4 - (u - 0.5).max(0.0) * 3.0, gx, gy) };
                    c.set(gx, gy, col);
                } else if yy < 2 && u > 0.15 && u < 0.85 {
                    let dome_u = (u - 0.5).abs() / 0.35;
                    let dome_h = (1.0 - dome_u * dome_u).max(0.0).sqrt() * 9.0;
                    if (2 - yy) as f32 <= dome_h {
                        let v = 1.0 + cyl * 2.8 - (u - 0.45).max(0.0) * 3.0;
                        c.set(gx, gy, if (2 - yy) as f32 > dome_h - 1.0 { red[0] } else { ramp(&red, v, gx, gy) });
                    }
                }
            }
        }
        if let Some(b) = before {
            snow_on_changes(c, &b, ox, oy - 12, 16, 16, 2, false);
        }
    }
    if is_frost(r.th) && !is_top && y - 1 == top {
        // icicles under the gallery
        for xx in 0..16 {
            let u = ((x - left) * 16 + xx) as f32 / span;
            if u > 0.06 && u < 0.94 && (ox + xx) % 2 == 0 {
                let len = 2 + rndi(ox + xx, y, 948, 5);
                for k in 0..len {
                    c.set(ox + xx, oy + k, if k == len - 1 { hex("#a8d8f0") } else { hex("#e4f6ff") });
                }
            }
        }
    }
    if is_frost(r.th) && !is_top {
        // rime crusting the lower tower
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                if c.get(gx, gy)[3] > 3 && vnoise(gx as f32 / 3.0, gy as f32 / 2.0, 949) > 0.64 {
                    let cc = getc(c, gx, gy);
                    c.set(gx, gy, mix(cc, hex("#e0f0ff"), 0.7));
                }
            }
        }
    }
}

fn draw_inner_wall(r: &R, c: &mut Canvas, x: i32, y: i32, shrine: bool) {
    let g = r.g;
    let ox = x * 16;
    let oy = y * 16;
    let me = if shrine { 'S' } else { 'B' };
    let isw = |ch: char| ch == me || (!shrine && ch == 'Q') || (shrine && ch == 'D' && (g.at(x - 1, y + 1) == 'S' || g.at(x + 1, y + 1) == 'S' || g.at(x - 1, y) == 'S' || g.at(x + 1, y) == 'S'));
    let floorish = |ch: char| ch != '\0' && !isw(ch) && ch != 'C' && ch != '#';
    let below = g.at(x, y + 1);
    let kind = if floorish(below) {
        1 // lower face
    } else if isw(below) && floorish(g.at(x, y + 2)) && !(isw(g.at(x - 1, y + 1)) && isw(g.at(x + 1, y + 1)) && false) {
        2 // upper face
    } else {
        0 // wall top
    };
    if shrine {
        let st = &r.p.stone;
        let sr = if is_new(r.th) {
            shrine_cols(r.th).0.map(|c| shade(c, 0.82))
        } else if r.th == Theme::Cave {
            c5(["#1a1a30", "#2e2e4e", "#4a4a70", "#6a6a92", "#9494b8"])
        } else {
            c5(["#1e2440", "#36405e", "#525e80", "#7884a4", "#a4aec8"])
        };
        let _ = st;
        let (_, teal, teal_dk) = if is_new(r.th) { shrine_cols(r.th) } else { (sr, hex("#4ad8d0"), hex("#1e7a88")) };
        match kind {
            0 => {
                for yy in 0..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (ox + xx, oy + yy);
                        let bx = gx.rem_euclid(16);
                        let by = gy.rem_euclid(16);
                        let mut v = 1.25 + (fbm(gx as f32 / 10.0, gy as f32 / 10.0, 181) - 0.5) * 0.6;
                        if bx == 0 || by == 0 {
                            v = 0.2;
                        } else if bx == 1 || by == 1 {
                            v += 0.9;
                        } else if bx == 15 || by == 15 {
                            v -= 0.6;
                        }
                        let dm = (bx - 8).abs() + (by - 8).abs();
                        if dm == 4 {
                            v += 0.8;
                        } else if dm == 5 {
                            v -= 0.5;
                        }
                        let col = if dm == 0 { teal_dk } else { ramp(&sr, v, gx, gy) };
                        c.set(gx, gy, col);
                    }
                }
                // rim where the top meets open floor
                for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    let n = g.at(x + dx, y + dy);
                    if !floorish(n) {
                        continue;
                    }
                    for i in 0..16 {
                        let (a, b, cc) = match (dx, dy) {
                            (0, 1) => ((ox + i, oy + 15), (ox + i, oy + 14), (ox + i, oy + 13)),
                            (1, 0) => ((ox + 15, oy + i), (ox + 14, oy + i), (ox + 13, oy + i)),
                            (-1, 0) => ((ox, oy + i), (ox + 1, oy + i), (ox + 2, oy + i)),
                            _ => ((ox + i, oy), (ox + i, oy + 1), (ox + i, oy + 2)),
                        };
                        c.set(a.0, a.1, sr[0]);
                        c.set(b.0, b.1, sr[4]);
                        c.set(cc.0, cc.1, sr[3]);
                    }
                }
            }
            _ => {
                for yy in 0..16 {
                    for xx in 0..16 {
                        let (gx, gy) = (ox + xx, oy + yy);
                        let row = gy.div_euclid(8);
                        let ry = gy.rem_euclid(8);
                        let off = if row % 2 == 0 { 0 } else { 8 };
                        let bx = (gx + off).rem_euclid(16);
                        let mut v = 2.2 + rnd((gx + off).div_euclid(16), row, 182) * 0.8 + (vnoise(gx as f32 / 5.0, gy as f32 / 5.0, 183) - 0.5) * 0.5;
                        if ry == 0 || bx == 0 {
                            v += 0.9;
                        }
                        if ry == 7 || bx == 15 {
                            v = 0.5;
                        }
                        c.set(gx, gy, ramp(&sr, v, gx, gy));
                    }
                }
                if kind == 1 {
                    // carved wave frieze + base
                    c.rect(ox, oy + 5, 16, 7, sr[1]);
                    c.rect(ox, oy + 5, 16, 1, sr[4]);
                    c.rect(ox, oy + 11, 16, 1, sr[0]);
                    for xx in 0..16 {
                        let gx = ox + xx;
                        let wy = 8.0 + ((gx as f32) * PI / 8.0).sin() * 2.0;
                        c.set(gx, oy + wy.round() as i32, teal);
                        c.set(gx, oy + wy.round() as i32 + 1, teal_dk);
                        if (gx % 8) == 4 {
                            c.set(gx, oy + 6, teal);
                        }
                    }
                    c.rect(ox, oy + 12, 16, 4, sr[2]);
                    c.rect(ox, oy + 12, 16, 1, sr[3]);
                    c.rect(ox, oy + 15, 16, 1, sr[0]);
                } else if rnd(x, y, 184) < 0.35 {
                    // glowing rune
                    let rx = ox + 6;
                    let ry = oy + 3;
                    let glyph = [(1, 0), (1, 1), (0, 2), (2, 2), (1, 3), (1, 4), (0, 5), (2, 5), (1, 6), (1, 7)];
                    for (gx, gy) in glyph {
                        c.set(rx + gx + 1, ry + gy, teal_dk);
                        c.set(rx + gx, ry + gy, teal);
                    }
                }
            }
        }
        return;
    }
    // interior (B)
    if is_ember(r.th) || is_frost(r.th) {
        draw_inner_b_new(r, c, x, y, kind, &floorish);
        return;
    }
    match kind {
        0 => {
            let tr = c4(["#24140e", "#3a2418", "#5a3a26", "#7a5434"]);
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let v = 1.0 + (vnoise(gx as f32 / 8.0, gy as f32 * 0.8, 185) - 0.5) * 0.8;
                    c.set(gx, gy, ramp(&tr, v, gx, gy));
                }
            }
            for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                let n = g.at(x + dx, y + dy);
                if !floorish(n) {
                    continue;
                }
                for i in 0..16 {
                    let (a, b) = match (dx, dy) {
                        (0, 1) => ((ox + i, oy + 15), (ox + i, oy + 14)),
                        (1, 0) => ((ox + 15, oy + i), (ox + 14, oy + i)),
                        (-1, 0) => ((ox, oy + i), (ox + 1, oy + i)),
                        _ => ((ox + i, oy), (ox + i, oy + 1)),
                    };
                    c.set(a.0, a.1, tr[0]);
                    c.set(b.0, b.1, tr[3]);
                }
            }
        }
        _ => {
            // wallpaper with a small damask motif
            let paper = c4(["#8a6a5a", "#b49276", "#cfb08c", "#e4caa4"]);
            for yy in 0..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let mx = gx.rem_euclid(8) - 4;
                    let my = gy.rem_euclid(8) - 4;
                    let d = mx.abs() + my.abs();
                    let mut v = if (gx / 8 + gy / 8) % 2 == 0 && d == 2 { 1.4 } else if d == 0 { 1.2 } else { 2.3 };
                    v += (vnoise(gx as f32 / 12.0, gy as f32 / 12.0, 186) - 0.5) * 0.5;
                    c.set(gx, gy, ramp(&paper, v, gx, gy));
                }
            }
            if kind == 2 {
                c.rect(ox, oy, 16, 2, hex("#5a3a26"));
                c.rect(ox, oy + 2, 16, 1, hex("#2e1c14"));
                // occasional framed picture or window
                let h = rnd(x, y, 187);
                if h < 0.14 {
                    c.rect(ox + 3, oy + 4, 10, 9, hex("#6a4022"));
                    c.rect(ox + 3, oy + 4, 10, 1, hex("#e0b050"));
                    c.rect(ox + 4, oy + 5, 8, 7, hex("#7ab0d8"));
                    c.rect(ox + 4, oy + 9, 8, 3, hex("#4a8a4a"));
                    c.rect(ox + 7, oy + 7, 3, 2, hex("#e8e0d0"));
                    c.rect(ox + 3, oy + 13, 10, 1, hex("#3a2216"));
                } else if h < 0.27 {
                    c.rect(ox + 3, oy + 3, 10, 11, hex("#5a3a26"));
                    for yy in 0..9 {
                        for xx in 0..8 {
                            let col = mix(hex("#d0f0ff"), hex("#5a8ad0"), yy as f32 / 9.0);
                            c.set(ox + 4 + xx, oy + 4 + yy, if xx == yy || xx == yy + 1 { mix(col, WHITE, 0.4) } else { col });
                        }
                    }
                    c.rect(ox + 7, oy + 4, 2, 9, hex("#5a3a26"));
                    c.rect(ox + 4, oy + 8, 8, 1, hex("#5a3a26"));
                    c.rect(ox + 2, oy + 13, 12, 2, hex("#8a5a34"));
                }
            } else {
                // wainscoting
                let wr = c4(["#3a2216", "#5e3a24", "#7e5232", "#a06c42"]);
                c.rect(ox, oy + 6, 16, 10, wr[2]);
                c.rect(ox, oy + 6, 16, 1, wr[3]);
                c.rect(ox, oy + 7, 16, 1, wr[0]);
                for px in [ox + 2, ox + 10] {
                    c.rect(px, oy + 9, 5, 5, wr[1]);
                    c.rect(px, oy + 9, 5, 1, wr[0]);
                    c.rect(px, oy + 9, 1, 5, wr[0]);
                    c.rect(px + 1, oy + 13, 4, 1, wr[3]);
                }
                c.rect(ox, oy + 14, 16, 2, wr[0]);
                c.rect(ox, oy + 14, 16, 1, wr[1]);
                for xx in 0..16 {
                    for yy in 0..3 {
                        if yy < 2 || bayer(ox + xx, oy + yy) < 0.5 {
                            let cc = getc(c, ox + xx, oy + yy);
                            c.set(ox + xx, oy + yy, shade(cc, 0.8));
                        }
                    }
                }
            }
        }
    }
}

// ============================================================== roofs

fn draw_roof(r: &R, c: &mut Canvas, x: i32, y: i32, ch: char) {
    let g = r.g;
    let th = r.th;
    let ox = x * 16;
    let oy = y * 16;
    let same = |n: char| n == ch;
    let mut l = x;
    while same(g.at(l - 1, y)) {
        l -= 1;
    }
    let mut rr = x;
    while same(g.at(rr + 1, y)) {
        rr += 1;
    }
    let mut t = y;
    while same(g.at(x, t - 1)) {
        t -= 1;
    }
    let mut b = y;
    while same(g.at(x, b + 1)) {
        b += 1;
    }
    let (x0, y0, x1, y1) = (l * 16, t * 16, rr * 16 + 16, b * 16 + 16);
    let rh = (y1 - y0) as f32;
    let rw = (x1 - x0) as f32;
    let thatch = th == Theme::Past;
    if is_frost(th) {
        draw_snow_roof(r, c, x, y, ch, (l, rr, t, b));
        return;
    }
    let slate_only = is_ember(th);
    let rp: [Color; 5] = match (ch, thatch) {
        ('R', _) if slate_only => c5(["#22100e", "#3e1c16", "#622c20", "#8a422c", "#b05e3c"]),
        (_, _) if slate_only => c5(["#121016", "#201e26", "#322f3a", "#4a4654", "#686474"]),
        ('R', true) => c5(["#5a3a1c", "#86602e", "#b08a44", "#d2ae5e", "#ecd088"]),
        (_, true) => c5(["#3e3a2c", "#5e5640", "#7e7454", "#a09468", "#c4b888"]),
        ('R', false) => c5(["#5a1e1e", "#8a2e28", "#b84634", "#d8664a", "#f08e6a"]),
        _ => c5(["#1e2840", "#2e4064", "#46608a", "#6684aa", "#8eaac8"]),
    };
    let hip = (rh * 0.55).min(rw * 0.3);
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let lx = (gx - x0) as f32;
            let ly = (gy - y0) as f32;
            let tv = ly / rh;
            let in_left = lx < hip * (1.0 - tv) + 0.5;
            let in_right = (rw - lx) < hip * (1.0 - tv) + 0.5;
            let mut v;
            if thatch {
                let row = (gy - y0).div_euclid(5);
                let ry = (gy - y0).rem_euclid(5);
                let strand = vnoise(gx as f32 / 1.3, row as f32 * 3.0, 191);
                v = 2.3 + (strand - 0.5) * 1.8 - ry as f32 * 0.15;
                let fringe = ry == 4 && rnd(gx, row, 192) < 0.7;
                if fringe {
                    v = 0.7;
                }
            } else if ch == 'R' && !slate_only {
                // clay pan tiles: columns of rounded tiles, rows of 4px
                let row = (gy - y0).div_euclid(4);
                let ry = (gy - y0).rem_euclid(4);
                let off = if row % 2 == 0 { 0 } else { 2 };
                let cx = (gx - x0 + off).rem_euclid(4);
                v = 2.4;
                if cx == 0 {
                    v = 1.2;
                } else if cx == 1 {
                    v = 3.2;
                }
                if ry == 3 {
                    v = 0.6;
                } else if ry == 0 {
                    v += 0.4;
                }
                v += (rnd((gx - x0 + off) / 4, row, 193) - 0.5) * 0.6;
            } else {
                // slates
                let row = (gy - y0).div_euclid(4);
                let ry = (gy - y0).rem_euclid(4);
                let off = if row % 2 == 0 { 0 } else { 3 };
                let sx = (gx - x0 + off).rem_euclid(6);
                v = 2.2 + (rnd((gx - x0 + off) / 6, row, 194) - 0.5) * 1.0;
                if ry == 3 || sx == 0 {
                    v = 0.7;
                } else if ry == 0 {
                    v += 0.5;
                }
            }
            // light falls on the upper slope, eaves darker
            v += 0.5 - tv * 0.9;
            if in_left {
                v += 0.7;
                if lx >= hip * (1.0 - tv) - 0.5 {
                    v = 4.0;
                }
            } else if in_right {
                v -= 1.1;
                if (rw - lx) >= hip * (1.0 - tv) - 0.5 {
                    v = 0.2;
                }
            }
            c.set(gx, gy, ramp(&rp, v, gx, gy));
        }
    }
    // ridge cap
    if y == t {
        for xx in 0..16 {
            let gx = ox + xx;
            let lx = (gx - x0) as f32;
            if lx < hip || (rw - lx) < hip {
                continue;
            }
            c.set(gx, oy, rp[0]);
            c.set(gx, oy + 1, rp[4]);
            c.set(gx, oy + 2, rp[3]);
            c.set(gx, oy + 3, rp[1]);
            if !thatch && (gx - x0) % 4 == 0 {
                c.set(gx, oy + 2, rp[2]);
            }
        }
        // outline the top edge of the hips
        for xx in 0..16 {
            let gx = ox + xx;
            c.set(gx, oy, rp[0]);
        }
    }
    // eaves
    if y == b {
        if thatch {
            for xx in 0..16 {
                let gx = ox + xx;
                let d = 2 + rndi(gx, y, 195, 3);
                for k in 0..d {
                    c.set(gx, oy + 13 + k, if k == d - 1 { rp[0] } else { rp[1] });
                }
            }
        } else {
            c.rect(ox, oy + 13, 16, 1, rp[3]);
            c.rect(ox, oy + 14, 16, 1, rp[1]);
            c.rect(ox, oy + 15, 16, 1, r.p.ink);
        }
    }
    if x == l {
        for yy in 0..16 {
            c.set(ox, oy + yy, rp[0]);
        }
    }
    if x == rr {
        for yy in 0..16 {
            c.set(ox + 15, oy + yy, rp[0]);
        }
    }
    // chimney (Present-day roofs, one per roof, near the right of the ridge)
    // must match the smoke emitter in fx.rs (second row, second column, not in the Past)
    if !thatch && same(g.at(x, y - 1)) && !same(g.at(x, y - 2)) && same(g.at(x - 1, y)) && !same(g.at(x - 2, y)) {
        let cx = ox + 8;
        let s = cobble_ramp(th);
        c.rect(cx - 1, oy - 7, 8, 12, r.p.ink);
        for yy in 0..10 {
            for xx in 0..6 {
                let v = if xx == 0 { 3.5 } else if xx >= 4 { 1.0 } else { 2.3 } - if (yy % 3) == 2 { 0.8 } else { 0.0 };
                c.set(cx + xx, oy - 6 + yy, ramp(&s, v, cx + xx, oy - 6 + yy));
            }
        }
        c.rect(cx - 1, oy - 7, 8, 2, s[3]);
        c.rect(cx, oy - 6, 6, 1, s[0]);
        if slate_only {
            // forge flue: glowing throat
            c.rect(cx, oy - 6, 6, 1, hex("#ff8a2a"));
            c.rect(cx + 1, oy - 6, 3, 1, hex("#ffd060"));
        }
    }
}

// ============================================================== features (solid ground-layer things)

fn draw_feature(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let g = r.g;
    let ch = g.at(x, y);
    let ox = x * 16;
    let oy = y * 16;
    let fx = ox as f32;
    let fy = oy as f32;
    let p = &r.p;
    let k = p.ink;
    let wood = c5(["#3a2216", "#5e3a24", "#845432", "#a87244", "#c8925c"]);
    let seed = (x * 31 + y * 17) as u32;
    match ch {
        't' => {
            let leaf: Vec<Color> = p.leaf.to_vec();
            let ol = shade(p.leaf[0], 0.7);
            let lobes = [(5.0, 9.0, 4.8, 4.2), (11.0, 9.0, 4.8, 4.2), (8.0, 6.5, 5.5, 4.5), (8.0, 10.5, 6.5, 4.5)];
            for (bx, by, rx, ry) in lobes {
                blob_outline(c, fx + bx, fy + by, rx, ry, 0.2, seed, ol);
            }
            for (bx, by, rx, ry) in lobes {
                blob_fill(c, fx + bx, fy + by, rx, ry, 0.2, seed, &leaf);
            }
            if (!is_new(r.th) && r.th != Theme::Kelp && r.th != Theme::Cave || is_frost(r.th)) && rnd(x, y, 201) < 0.5 {
                let bc = if rnd(x, y, 202) < 0.5 || is_frost(r.th) { hex("#e8304a") } else { hex("#f0f0ff") };
                for (bx, by) in [(5, 6), (10, 5), (12, 10), (6, 11), (8, 8)] {
                    c.set(ox + bx, oy + by, bc);
                    c.set(ox + bx + 1, oy + by + 1, shade(bc, 0.6));
                }
            }
        }
        'o' => {
            let rk: Vec<Color> = p.rock[1..].to_vec();
            blob(c, fx + 8.0, fy + 9.5, 6.8, 5.6, 0.18, seed, &rk, k);
            c.line(ox + 9, oy + 8, ox + 11, oy + 12, p.rock[1]);
            if matches!(r.th, Theme::Past | Theme::Kelp) {
                for xx in 3..11 {
                    if vnoise((ox + xx) as f32 / 2.0, 0.0, seed) > 0.4 {
                        c.set(ox + xx, oy + 5, p.moss[2]);
                        c.set(ox + xx, oy + 6, p.moss[1]);
                    }
                }
            }
        }
        'O' => {
            let rk: Vec<Color> = p.rock[1..].to_vec();
            blob(c, fx + 8.0, fy + 8.0, 8.0, 7.6, 0.15, seed, &rk, k);
            blob_fill(c, fx + 11.5, fy + 11.0, 3.5, 3.0, 0.1, seed + 3, &rk);
            c.line(ox + 3, oy + 10, ox + 7, oy + 12, p.rock[1]);
            // moss cap
            for yy in -1..10 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    if !opaque(c, gx, gy) || getc(c, gx, gy) == k {
                        continue;
                    }
                    let dx = (xx as f32 - 7.5) / 8.0;
                    let lim = 2.5 + (1.0 - dx * dx) * 3.0 + (vnoise(gx as f32 / 2.0, 0.0, seed + 7) - 0.5) * 4.0;
                    if (yy as f32) < lim {
                        let v = vnoise(gx as f32 / 2.0, gy as f32 / 2.0, seed + 8);
                        c.set(gx, gy, if (yy as f32) > lim - 1.0 { p.moss[0] } else if v > 0.6 || yy < 1 { p.moss[2] } else { p.moss[1] });
                    }
                }
            }
        }
        '|' => {
            let horiz = matches!(g.at(x - 1, y), '|') || matches!(g.at(x + 1, y), '|') || !(matches!(g.at(x, y - 1), '|') || matches!(g.at(x, y + 1), '|'));
            if horiz {
                for ry in [5, 10] {
                    c.rect(ox, oy + ry, 16, 2, wood[3]);
                    c.rect(ox, oy + ry, 16, 1, wood[4]);
                    c.rect(ox, oy + ry + 2, 16, 1, wood[0]);
                }
                for px in [ox + 1, ox + 11] {
                    c.rect(px, oy + 2, 4, 13, k);
                    c.rect(px + 1, oy + 3, 2, 11, wood[2]);
                    c.set(px + 1, oy + 3, wood[4]);
                    c.rect(px + 1, oy + 3, 2, 1, wood[4]);
                    c.rect(px + 2, oy + 4, 1, 10, wood[1]);
                }
            } else {
                c.rect(ox + 6, oy, 4, 16, k);
                c.rect(ox + 7, oy, 2, 16, wood[3]);
                c.rect(ox + 8, oy, 1, 16, wood[1]);
                c.rect(ox + 5, oy + 6, 6, 4, k);
                c.rect(ox + 6, oy + 6, 4, 3, wood[2]);
                c.rect(ox + 6, oy + 6, 4, 1, wood[4]);
            }
        }
        '*' => {
            let cols = [
                c4(["#7a2a4a", "#c04a6a", "#f07a8a", "#ffc0c8"]),
                c4(["#8a3a1a", "#d0602a", "#f09a50", "#ffd890"]),
                c4(["#4a2a7a", "#8a4ac0", "#c07ae0", "#f0c0ff"]),
                c4(["#1a5a6a", "#2a9aa0", "#5ad8c8", "#c0fff0"]),
            ];
            let ncols = match r.th {
                Theme::Ember | Theme::EmberCave => Some(c4(["#5a1408", "#c8401a", "#ff9a30", "#fff0a0"])),
                Theme::Frost | Theme::FrostCave => Some(c4(["#3a6aa8", "#8ac8f0", "#d8f4ff", "#ffffff"])),
                Theme::Hollow => Some(c4(["#3a1a6a", "#7a4ac0", "#7af0f0", "#ffffff"])),
                _ => None,
            };
            let cr = ncols.unwrap_or(cols[rndi(x, y, 211, 4) as usize]);
            // rocky base
            c.ellipse(fx + 8.0, fy + 14.0, 6.5, 2.2, p.rock[1]);
            c.ellipse(fx + 7.5, fy + 13.5, 5.0, 1.5, p.rock[2]);
            // branching fan coral
            fn branch(c: &mut Canvas, x: f32, y: f32, ang: f32, len: f32, depth: i32, cr: &[Color; 4], s: u32) {
                let steps = len as i32;
                let (mut px, mut py) = (x, y);
                for i in 0..steps {
                    px += ang.cos();
                    py += ang.sin();
                    let t = i as f32 / steps as f32;
                    c.set(px.round() as i32 + 1, py.round() as i32, cr[0]);
                    c.set(px.round() as i32, py.round() as i32, if t > 0.7 && depth == 0 { cr[2] } else { cr[1] });
                }
                if depth > 0 {
                    let spread = 0.5 + hash2(s as i32, depth, 5) * 0.3;
                    branch(c, px, py, ang - spread, len * 0.7, depth - 1, cr, s * 3 + 1);
                    branch(c, px, py, ang + spread, len * 0.7, depth - 1, cr, s * 3 + 2);
                } else {
                    c.set(px.round() as i32, py.round() as i32 - 1, cr[3]);
                    c.set(px.round() as i32, py.round() as i32, cr[3]);
                }
            }
            branch(c, fx + 7.5, fy + 14.0, -PI / 2.0 + (rnd(x, y, 212) - 0.5) * 0.4, 5.5, 2, &cr, seed);
            branch(c, fx + 4.0, fy + 14.0, -PI / 2.0 - 0.5, 3.5, 1, &cr, seed + 7);
            branch(c, fx + 11.0, fy + 14.0, -PI / 2.0 + 0.5, 3.5, 1, &cr, seed + 9);
            if rnd(x, y, 213) < 0.6 {
                let cr2 = ncols.unwrap_or(cols[rndi(x, y, 214, 4) as usize]);
                for i in 0..3 {
                    c.circle(fx + 3.0 + i as f32 * 4.5, fy + 12.5 - (i % 2) as f32, 1.6, cr2[1]);
                    c.set(ox + 3 + i * 4, oy + 11 - (i % 2), cr2[3]);
                }
            }
        }
        'x' | 'X' => {
            let top_c = if ch == 'X' { c4(["#5a3420", "#8a5a34", "#b07c48", "#cc9a62"]) } else { c4(["#4a2a1a", "#7a4a2a", "#9c663a", "#bc8650"]) };
            let l_open = g.at(x - 1, y) != ch;
            let r_open = g.at(x + 1, y) != ch;
            let tth = if ch == 'X' { 9 } else { 7 };
            c.rect(ox, oy + 1, 16, tth, top_c[2]);
            c.rect(ox, oy + 1, 16, 1, top_c[3]);
            for xx in 0..16 {
                if (ox + xx) % 7 == 0 {
                    c.rect(ox + xx, oy + 2, 1, tth - 1, top_c[1]);
                }
            }
            c.rect(ox, oy + 1 + tth, 16, 1, top_c[0]);
            if ch == 'x' {
                c.rect(ox, oy + 2 + tth, 16, 6, top_c[1]);
                for px in [ox + 2, ox + 9] {
                    c.rect(px, oy + 10, 5, 4, top_c[0]);
                    c.rect(px + 1, oy + 11, 3, 2, top_c[2]);
                }
                c.rect(ox, oy + 15, 16, 1, k);
            } else {
                c.rect(ox, oy + 2 + tth, 16, 2, top_c[1]);
                if l_open {
                    c.rect(ox + 1, oy + 12, 2, 4, top_c[0]);
                }
                if r_open {
                    c.rect(ox + 13, oy + 12, 2, 4, top_c[0]);
                }
            }
            if l_open {
                c.rect(ox, oy + 1, 1, tth + 1, k);
            }
            if r_open {
                c.rect(ox + 15, oy + 1, 1, tth + 1, k);
            }
            c.rect(ox, oy, 16, 1, k);
            // items
            let h = rnd(x, y, 221);
            if ch == 'X' {
                if h < 0.35 {
                    c.ellipse(fx + 6.0, fy + 5.0, 3.5, 2.0, hex("#f0ece0"));
                    c.ellipse(fx + 6.0, fy + 5.0, 2.0, 1.0, hex("#c86a3a"));
                } else if h < 0.65 {
                    c.rect(ox + 9, oy + 2, 3, 4, hex("#e8e0d0"));
                    c.set(ox + 10, oy + 1, hex("#ffd060"));
                    c.set(ox + 10, oy, hex("#fff0a0"));
                    c.rect(ox + 4, oy + 4, 3, 3, hex("#8a8aa0"));
                    c.set(ox + 4, oy + 4, hex("#d0d0e0"));
                } else {
                    c.rect(ox + 3, oy + 3, 4, 4, hex("#6a3a2a"));
                    c.rect(ox + 3, oy + 3, 4, 1, hex("#a06040"));
                }
            } else if h < 0.45 {
                c.rect(ox + 3, oy - 1, 4, 5, hex("#5aa0c0"));
                c.rect(ox + 3, oy - 1, 4, 1, hex("#b0e0f0"));
                c.set(ox + 6, oy, hex("#2a6080"));
            } else if h < 0.7 {
                c.rect(ox + 9, oy + 1, 4, 3, hex("#d0a040"));
                c.rect(ox + 9, oy + 1, 4, 1, hex("#f0d070"));
            }
        }
        'Y' => {
            let up = g.at(x, y - 1) == 'Y';
            let down = g.at(x, y + 1) == 'Y';
            let blanket = c4(["#24406e", "#3a62a0", "#5a88c8", "#8ab4e8"]);
            c.rect(ox + 1, oy, 14, 16, k);
            c.rect(ox + 2, oy + if up { 0 } else { 1 }, 12, if down { 16 } else { 14 }, wood[2]);
            if !up {
                c.rect(ox + 1, oy, 14, 3, wood[1]);
                c.rect(ox + 1, oy, 14, 1, wood[3]);
                c.rect(ox + 3, oy + 3, 10, 4, hex("#f4f0e8"));
                c.rect(ox + 3, oy + 6, 10, 1, hex("#c8c0b8"));
                c.rect(ox + 4, oy + 3, 3, 1, WHITE);
            }
            let by = if up { oy } else { oy + 7 };
            let bh = if down { oy + 16 - by } else { oy + 14 - by };
            for yy in 0..bh {
                for xx in 0..12 {
                    let v = 2.0 + if xx == 0 { 1.0 } else if xx > 9 { -1.0 } else { 0.0 } + if (by + yy) % 6 == 0 { -0.8 } else { 0.0 };
                    c.set(ox + 2 + xx, by + yy, ramp(&blanket, v, ox + 2 + xx, by + yy));
                }
            }
            if !up {
                c.rect(ox + 2, oy + 7, 12, 1, blanket[3]);
            }
            if !down {
                c.rect(ox + 1, oy + 13, 14, 3, wood[1]);
                c.rect(ox + 1, oy + 13, 14, 1, wood[3]);
            }
        }
        'Q' => {
            c.rect(ox, oy, 16, 16, wood[1]);
            c.rect(ox, oy, 16, 1, wood[3]);
            c.rect(ox, oy, 1, 16, wood[2]);
            c.rect(ox + 15, oy, 1, 16, wood[0]);
            let bc = [hex("#b83a3a"), hex("#3a5ab0"), hex("#3a9a5a"), hex("#c8a03a"), hex("#7a3aa0"), hex("#d8d0c0")];
            for shelf in 0..3 {
                let sy = oy + 1 + shelf * 5;
                c.rect(ox + 1, sy, 14, 4, wood[0]);
                let mut bx = ox + 1;
                let mut i = 0;
                while bx < ox + 14 {
                    let bw = 1 + rndi(x * 9 + i, y + shelf, 231, 2);
                    let bh = 3 + rndi(x + i, y * 3 + shelf, 232, 2) - 1;
                    let col = bc[rndi(x * 7 + i, y + shelf, 233, 6) as usize];
                    if rnd(x + i, shelf, 234) < 0.85 {
                        c.rect(bx, sy + 4 - bh, bw, bh, col);
                        c.set(bx, sy + 4 - bh, mix(col, WHITE, 0.35));
                    }
                    bx += bw;
                    i += 1;
                }
                c.rect(ox, sy + 4, 16, 1, wood[3]);
            }
        }
        'u' => {
            let br = c5(["#3a2216", "#6a4026", "#925a32", "#b47a44", "#d09a60"]);
            c.ellipse(fx + 8.0, fy + 9.0, 6.5, 7.0, k);
            for yy in 3..16 {
                for xx in 2..14 {
                    let dx = (xx as f32 + 0.5 - 8.0) / 5.6;
                    let dy = (yy as f32 + 0.5 - 9.0) / 6.0;
                    if dx * dx + dy * dy * 0.4 > 1.0 || yy > 14 {
                        continue;
                    }
                    let v = 2.4 - dx * 1.6 + if (ox + xx) % 3 == 0 { -0.5 } else { 0.0 };
                    c.set(ox + xx, oy + yy, ramp(&br, v, ox + xx, oy + yy));
                }
            }
            for hy in [6, 12] {
                c.rect(ox + 3, oy + hy, 10, 1, hex("#3a3a48"));
                c.set(ox + 4, oy + hy, hex("#8a8a9a"));
            }
            c.ellipse(fx + 8.0, fy + 4.0, 5.0, 1.8, br[1]);
            c.ellipse(fx + 8.0, fy + 3.8, 4.0, 1.2, br[3]);
            c.rect(ox + 3, oy + 15, 10, 1, k);
        }
        'v' => {
            let cr = c5(["#4a3018", "#7a5228", "#a87a40", "#c89a58", "#e0ba78"]);
            c.rect(ox + 1, oy + 2, 14, 14, k);
            c.rect(ox + 2, oy + 3, 12, 4, cr[3]);
            c.rect(ox + 2, oy + 3, 12, 1, cr[4]);
            c.rect(ox + 2, oy + 7, 12, 8, cr[2]);
            c.rect(ox + 2, oy + 7, 12, 1, cr[1]);
            c.rect(ox + 2, oy + 7, 2, 8, cr[1]);
            c.rect(ox + 12, oy + 7, 2, 8, cr[1]);
            c.line(ox + 4, oy + 8, ox + 11, oy + 14, cr[1]);
            c.line(ox + 4, oy + 14, ox + 11, oy + 8, cr[1]);
            c.rect(ox + 2, oy + 14, 12, 1, cr[0]);
        }
        '@' => {
            let s = cobble_ramp(r.th);
            // posts and little roof
            c.rect(ox + 1, oy - 3, 2, 12, wood[1]);
            c.rect(ox + 13, oy - 3, 2, 12, wood[0]);
            c.ellipse(fx + 8.0, fy + 10.0, 7.8, 5.5, k);
            for yy in 4..16 {
                for xx in 0..16 {
                    let dx = (xx as f32 + 0.5 - 8.0) / 7.0;
                    let dy = (yy as f32 + 0.5 - 10.0) / 4.8;
                    if dx * dx + dy * dy > 1.0 {
                        continue;
                    }
                    let row = (oy + yy) / 3;
                    let bx = (ox + xx + row * 2) % 5;
                    let v = if bx == 0 || (oy + yy) % 3 == 0 { 0.6 } else { 2.2 - dx * 0.9 };
                    c.set(ox + xx, oy + yy, ramp(&s, v, ox + xx, oy + yy));
                }
            }
            c.ellipse(fx + 8.0, fy + 8.5, 5.0, 2.6, s[0]);
            c.ellipse(fx + 8.0, fy + 9.0, 4.0, 1.8, hex("#1a3a6a"));
            c.rect(ox + 6, oy + 8, 3, 1, hex("#5a9ad0"));
            // rope + bucket
            c.rect(ox + 8, oy - 2, 1, 8, hex("#c8b080"));
            c.rect(ox + 7, oy + 5, 3, 3, wood[2]);
            c.rect(ox + 7, oy + 5, 3, 1, wood[4]);
            // roof
            let rf = if r.th == Theme::Past {
                c4(["#5a3a1c", "#86602e", "#b08a44", "#d2ae5e"])
            } else if is_ember(r.th) {
                c4(["#121016", "#24222a", "#3a3642", "#565260"])
            } else {
                c4(["#5a1e1e", "#8a2e28", "#b84634", "#d8664a"])
            };
            for i in 0..5 {
                c.rect(ox - 1 + i, oy - 7 + i, 18 - i * 2, 1, rf[(3 - i.min(3)) as usize]);
            }
            c.rect(ox - 1, oy - 3, 18, 1, rf[0]);
            c.rect(ox + 6, oy - 8, 4, 1, rf[3]);
        }
        'M' => {
            let l_open = g.at(x - 1, y) != 'M';
            let r_open = g.at(x + 1, y) != 'M';
            let (aw1, aw2) = if r.th == Theme::Past { (hex("#e8d8a8"), hex("#3a8a5a")) } else { (hex("#f4ece0"), hex("#c8383a")) };
            // counter
            c.rect(ox, oy + 8, 16, 8, k);
            c.rect(ox, oy + 9, 16, 6, wood[2]);
            c.rect(ox, oy + 9, 16, 1, wood[4]);
            c.rect(ox, oy + 12, 16, 3, wood[1]);
            // goods
            let goods = [hex("#e8403a"), hex("#f0c040"), hex("#7ac040"), hex("#f08a3a"), hex("#a0d0e0")];
            for i in 0..4 {
                let gc = goods[((i + x) as usize + rndi(x, y, 240, 5) as usize) % 5];
                c.circle(fx + 3.0 + i as f32 * 3.4, fy + 8.6, 1.7, shade(gc, 0.7));
                c.circle(fx + 2.6 + i as f32 * 3.4, fy + 8.2, 1.2, gc);
                c.set(ox + 2 + i * 3, oy + 7, mix(gc, WHITE, 0.5));
            }
            // posts
            if l_open {
                c.rect(ox, oy - 4, 2, 12, wood[1]);
            }
            if r_open {
                c.rect(ox + 14, oy - 4, 2, 12, wood[0]);
            }
            // awning with scalloped edge
            for xx in 0..16 {
                let gx = ox + xx;
                let stripe = (gx / 4) % 2 == 0;
                let col = if stripe { aw1 } else { aw2 };
                for yy in -6..3 {
                    let v = if yy < -4 { 1.08 } else if yy > 0 { 0.82 } else { 1.0 };
                    c.set(gx, oy + yy, shade(col, v));
                }
                let sc = (gx % 4) as f32 - 1.5;
                if sc.abs() < 1.6 {
                    c.set(gx, oy + 3, shade(col, 0.72));
                }
                c.set(gx, oy - 7, shade(col, 0.6));
            }
            for xx in 0..16 {
                c.set(ox + xx, oy + 4 + ((ox + xx) % 4 == 0) as i32, with_alpha(k, 0.35));
            }
        }
        'N' => {
            c.rect(ox + 7, oy + 8, 2, 8, wood[1]);
            c.rect(ox + 7, oy + 8, 1, 8, wood[3]);
            c.rect(ox + 1, oy + 1, 14, 8, k);
            c.rect(ox + 2, oy + 2, 11, 6, wood[3]);
            c.rect(ox + 2, oy + 2, 11, 1, wood[4]);
            c.rect(ox + 13, oy + 3, 1, 4, wood[3]);
            c.set(ox + 14, oy + 4, wood[2]);
            c.set(ox + 14, oy + 5, wood[2]);
            c.rect(ox + 4, oy + 4, 7, 1, wood[0]);
            c.rect(ox + 4, oy + 6, 5, 1, wood[0]);
        }
        'V' => {
            let sr = r.p.stone;
            c.rect(ox + 2, oy + 3, 12, 13, k);
            c.rect(ox + 3, oy + 6, 10, 9, sr[2]);
            c.rect(ox + 3, oy + 6, 2, 9, sr[3]);
            c.rect(ox + 11, oy + 6, 2, 9, sr[1]);
            c.rect(ox + 1, oy + 2, 14, 4, k);
            c.rect(ox + 2, oy + 2, 12, 3, sr[3]);
            c.rect(ox + 2, oy + 2, 12, 1, sr[4]);
            c.rect(ox + 2, oy + 13, 12, 2, sr[1]);
            let (_, acc, _) = shrine_cols(r.th);
            c.rect(ox + 7, oy + 8, 2, 4, acc);
            c.set(ox + 7, oy + 8, mix(acc, WHITE, 0.6));
        }
        '6' => draw_machine(r, c, x, y),
        // ---------------- new solid decor
        'y' => {
            let lp = match r.th {
                Theme::Ember => c4(["#1a1618", "#3a3234", "#5e5452", "#867a74"]),
                Theme::EmberCave => c4(["#0e0808", "#24140e", "#3a2016", "#5a3020"]),
                Theme::Frost | Theme::FrostCave => c4(["#6a9ac8", "#a8d0ec", "#e0f4ff", "#ffffff"]),
                Theme::Hollow => c4(["#3a2a6a", "#6a5aa8", "#a8a0e0", "#e0dcff"]),
                _ => c4(["#1e5a2a", "#2e7e34", "#4aa444", "#7ccc5a"]),
            };
            let pads = [(4.5, 5.0, 3.8, 2.6), (11.0, 9.5, 4.4, 3.0), (5.0, 12.0, 3.0, 2.0)];
            for (i, (px, py, rx, ry)) in pads.iter().enumerate() {
                let (cx, cy) = (fx + px, fy + py);
                let notch_a = rnd(x + i as i32, y, 251) * TAU;
                for yy in (cy - ry - 1.0) as i32..=(cy + ry + 1.0) as i32 {
                    for xx in (cx - rx - 1.0) as i32..=(cx + rx + 1.0) as i32 {
                        let dx = (xx as f32 + 0.5 - cx) / rx;
                        let dy = (yy as f32 + 0.5 - cy) / ry;
                        let d = dx * dx + dy * dy;
                        if d > 1.0 {
                            continue;
                        }
                        let a = dy.atan2(dx);
                        let da = ((a - notch_a + PI).rem_euclid(TAU) - PI).abs();
                        if da < 0.3 && d > 0.05 {
                            continue;
                        }
                        let v = if d > 0.7 && dx + dy > 0.0 { 0 } else if d > 0.75 { 1 } else if (dx - dy * 0.5).abs() < 0.08 { 3 } else { 2 };
                        c.set(xx, yy, lp[v]);
                    }
                }
            }
            if rnd(x, y, 252) < 0.6 && (!is_new(r.th) || is_hollow(r.th)) {
                let (bx, by) = (ox + 11, oy + 8);
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 0)] {
                    c.set(bx + dx, by + dy, hex("#ffb0d0"));
                }
                c.set(bx, by, hex("#ffe070"));
                c.set(bx + 1, by + 1, hex("#e06a9a"));
            }
        }
        'a' => {
            let rk: Vec<Color> = p.rock[1..].to_vec();
            // pool water
            for yy in 0..16 {
                for xx in 0..16 {
                    let dx = (xx as f32 + 0.5 - 8.0) / 6.0;
                    let dy = (yy as f32 + 0.5 - 8.5) / 4.6;
                    let d = dx * dx + dy * dy;
                    if d < 1.0 {
                        let col = if dy < -0.4 { p.water[2] } else if d < 0.4 { p.water[1] } else { mix(p.water[0], p.sand[1], 0.4) };
                        c.set(ox + xx, oy + yy, col);
                    }
                }
            }
            c.rect(ox + 5, oy + 7, 3, 1, p.foam);
            c.set(ox + 9, oy + 10, hex("#f0703a"));
            c.set(ox + 10, oy + 10, hex("#f0703a"));
            c.set(ox + 9, oy + 11, hex("#c8502a"));
            c.set(ox + 6, oy + 10, hex("#e85a9a"));
            // ring of stones
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU + rnd(x, y, 253) * 0.6;
                let sx = fx + 8.0 + a.cos() * 7.0;
                let sy = fy + 8.5 + a.sin() * 5.4;
                let rr = 1.8 + rnd(x + i, y, 254) * 1.3;
                blob(c, sx, sy, rr, rr * 0.8, 0.0, seed + i as u32, &rk, k);
            }
        }
        'd' => {
            let sandy = matches!(r.gc(x, y), '_') || r.th == Theme::Present && rnd(x, y, 260) < 0.0;
            let lr = if sandy { c5(["#4a4038", "#7a6c5e", "#a09080", "#c4b8a4", "#e0d6c4"]) } else { c5(["#2e1c12", "#4e3020", "#6e4a2e", "#8e6640", "#ae8456"]) };
            c.rect(ox, oy + 5, 16, 9, k);
            for yy in 6..13 {
                for xx in 0..16 {
                    let t = (yy - 6) as f32 / 6.0;
                    let v = 3.3 - t * 2.8 + if (ox + xx + yy * 3) % 7 == 0 { -0.8 } else { 0.0 } + (vnoise((ox + xx) as f32 / 4.0, yy as f32, seed) - 0.5);
                    c.set(ox + xx, oy + yy, ramp(&lr, v, ox + xx, oy + yy));
                }
            }
            // end grain
            let ex = if rnd(x, y, 261) < 0.5 { ox } else { ox + 12 };
            if g.at(x - 1, y) != 'd' || g.at(x + 1, y) != 'd' {
                c.ellipse(ex as f32 + 2.5, fy + 9.5, 2.5, 3.8, lr[1]);
                c.ellipse(ex as f32 + 2.5, fy + 9.5, 1.8, 3.0, lr[4]);
                c.ellipse(ex as f32 + 2.5, fy + 9.5, 0.9, 1.6, lr[2]);
            }
            // stub branch
            c.rect(ox + 7, oy + 2, 2, 4, lr[1]);
            c.set(ox + 7, oy + 2, lr[3]);
            c.set(ox + 6, oy + 1, k);
            if !sandy && r.th != Theme::Present {
                for xx in 1..15 {
                    if vnoise((ox + xx) as f32 / 2.0, 1.0, seed) > 0.45 {
                        c.set(ox + xx, oy + 5, p.moss[2]);
                        c.set(ox + xx, oy + 6, p.moss[1]);
                    }
                }
            }
        }
        'i' => {
            let tr = &p.trunk;
            // roots
            for (dx, len) in [(-1, 4), (1, 4), (0, 2)] {
                for i in 0..len {
                    let rx = ox + 8 + dx * (5 + i);
                    c.rect(rx - 1, oy + 12 + i / 2, 3, 2, k);
                    c.set(rx, oy + 12 + i / 2, tr[2]);
                }
            }
            c.rect(ox + 3, oy + 5, 10, 9, k);
            for yy in 6..14 {
                for xx in 4..12 {
                    let v = 2.4 - (xx - 4) as f32 * 0.3 + if xx % 3 == 0 { -0.7 } else { 0.0 };
                    c.set(ox + xx, oy + yy, ramp(&tr[..], v, ox + xx, oy + yy));
                }
            }
            c.ellipse(fx + 8.0, fy + 5.5, 5.2, 2.7, k);
            c.ellipse(fx + 8.0, fy + 5.5, 4.2, 1.9, hex("#d8b07a"));
            c.ellipse(fx + 8.0, fy + 5.5, 2.6, 1.1, hex("#b88a58"));
            c.set(ox + 8, oy + 5, hex("#8a5a34"));
            if rnd(x, y, 262) < 0.5 {
                c.rect(ox + 11, oy + 11, 1, 2, hex("#efe4cc"));
                c.rect(ox + 10, oy + 10, 3, 1, hex("#e04a3a"));
            }
        }
        'G' => {
            let (cr, vi) = match r.th {
                Theme::Ember | Theme::EmberCave => (c5(["#5a1008", "#b8340e", "#f0701a", "#ffc04a", "#fff8d0"]), c5(["#3a0a06", "#8a2010", "#d84a1a", "#ff9a40", "#ffffff"])),
                Theme::Hollow => (c5(["#2a1258", "#5a32a0", "#9a6ae0", "#d8c0ff", "#ffffff"]), c5(["#123a4a", "#1e7a8a", "#40c8d0", "#a8fff8", "#ffffff"])),
                _ => (c5(["#1a3a6a", "#2a6aa8", "#3ab4e0", "#8ef0ff", "#ffffff"]), c5(["#3a1a6a", "#6a3aa8", "#9a6ae0", "#d0b0ff", "#ffffff"])),
            };
            c.ellipse(fx + 8.0, fy + 14.0, 7.0, 2.2, p.rock[1]);
            let shards = [(8.0, 14.0, 0.0, 12.0, 2.6), (4.0, 14.0, -0.45, 8.0, 2.0), (12.0, 14.0, 0.4, 9.0, 2.2), (6.0, 15.0, -0.2, 5.0, 1.6), (11.0, 15.0, 0.15, 5.0, 1.5)];
            for (i, (bx, by, ang, len, wdt)) in shards.iter().enumerate() {
                let rp = if i % 3 == 1 && rnd(x, y, 270) < 0.5 { &vi } else { &cr };
                let ang: f32 = *ang; let (dx, dy) = (ang.sin(), -ang.cos());
                let steps = (*len * 2.0) as i32;
                for s in 0..=steps {
                    let t = s as f32 / steps as f32;
                    let w = wdt * if t > 0.75 { (1.0 - t) / 0.25 } else { 1.0 };
                    let cx = fx + bx + dx * len * t;
                    let cy = fy + by + dy * len * t;
                    for o in -3..=3 {
                        let of = o as f32 * 0.5;
                        if of.abs() > w {
                            continue;
                        }
                        let px = (cx + of * dy.abs().max(0.3) * -dy.signum() * 0.0 + of).round() as i32;
                        let py = cy.round() as i32;
                        let v = if of.abs() > w - 0.6 { 0 } else if of < 0.0 { 3 } else { 2 };
                        c.set(px, py, rp[v]);
                    }
                    if t > 0.1 && t < 0.7 {
                        c.set((cx - w * 0.3).round() as i32, cy.round() as i32, rp[4]);
                    }
                }
            }
        }
        'Z' => {
            // planter box with flowers
            let fl = [hex(FLOWERS[rndi(x, y, 280, 5) as usize]), hex(FLOWERS[rndi(x, y, 281, 5) as usize])];
            c.rect(ox + 1, oy + 8, 14, 8, k);
            c.rect(ox + 2, oy + 9, 12, 6, wood[2]);
            c.rect(ox + 2, oy + 9, 12, 1, wood[4]);
            c.rect(ox + 2, oy + 12, 12, 1, wood[1]);
            c.rect(ox + 2, oy + 14, 12, 1, wood[0]);
            c.rect(ox + 2, oy + 7, 12, 2, hex("#4a2e1e"));
            let lf: Vec<Color> = p.leaf[1..].to_vec();
            for i in 0..4 {
                blob(c, fx + 3.5 + i as f32 * 3.0, fy + 6.0 - (i % 2) as f32, 2.5, 2.2, 0.2, seed + i as u32, &lf, shade(p.leaf[0], 0.8));
            }
            for i in 0..6 {
                let px = ox + 2 + rndi(x * 5 + i, y, 282, 12);
                let py = oy + 2 + rndi(x, y * 5 + i, 283, 5);
                flower(c, px, py, fl[(i % 2) as usize], hex("#ffe070"), p.leaf[1]);
            }
        }
        'A' => {
            // fishing net drying rack
            c.rect(ox + 1, oy - 4, 2, 19, wood[1]);
            c.rect(ox + 1, oy - 4, 1, 19, wood[3]);
            c.rect(ox + 13, oy - 4, 2, 19, wood[0]);
            c.rect(ox + 13, oy - 4, 1, 19, wood[2]);
            c.rect(ox, oy - 4, 16, 2, wood[2]);
            c.rect(ox, oy - 4, 16, 1, wood[4]);
            let net = hex("#c8b88a");
            let net_d = hex("#8a7a5a");
            for yy in -2..11 {
                for xx in 3..13 {
                    let sag = ((xx as f32 - 8.0) / 5.0).powi(2) * -2.0 + 2.0;
                    let ly = yy as f32 - sag * (yy as f32 / 10.0).max(0.0);
                    let a = ((xx as f32 + ly) as i32).rem_euclid(3) == 0;
                    let b = ((xx as f32 - ly) as i32).rem_euclid(3) == 0;
                    if (a || b) && ly < 10.0 {
                        c.set(ox + xx, oy + yy, if a && b { net_d } else { net });
                    }
                }
            }
            for xx in [4, 7, 10] {
                c.rect(ox + xx, oy + 9, 2, 2, hex("#e07a3a"));
                c.set(ox + xx, oy + 9, hex("#f8b070"));
            }
            // a hanging fish
            c.rect(ox + 8, oy + 1, 1, 3, net_d);
            c.rect(ox + 7, oy + 4, 3, 5, hex("#8ab0c8"));
            c.set(ox + 7, oy + 4, hex("#d0e8f8"));
            c.rect(ox + 7, oy + 9, 3, 1, hex("#4a6a88"));
        }
        '1' => {
            // rowboat on sand
            let hull = c5(["#2e1a10", "#5a3420", "#82502e", "#a86e40", "#c88c58"]);
            let paint = hex("#3a7ab8");
            for yy in 2..15 {
                for xx in -2..18 {
                    let dx = (xx as f32 + 0.5 - 8.0) / 10.0;
                    let dy = (yy as f32 + 0.5 - 8.5) / 6.0;
                    let pinch = 1.0 - (dx.abs().powf(2.2)) * 0.7;
                    let d = dx * dx + (dy / pinch).powi(2);
                    if d > 1.0 {
                        continue;
                    }
                    let inner = dx * dx * 1.3 + (dy / pinch * 1.35).powi(2);
                    let col = if d > 0.82 {
                        k
                    } else if inner > 0.78 {
                        if dy > 0.0 { paint } else { hull[4] }
                    } else {
                        let pl = (yy + 1) % 3 == 0;
                        ramp(&hull, if pl { 1.0 } else { 2.2 - dy * 0.8 }, ox + xx, oy + yy)
                    };
                    c.set(ox + xx, oy + yy, col);
                }
            }
            for sx in [4, 11] {
                c.rect(ox + sx, oy + 5, 2, 8, hull[3]);
                c.rect(ox + sx + 1, oy + 5, 1, 8, hull[1]);
            }
            c.line(ox + 2, oy + 12, ox + 14, oy + 5, hull[4]);
            c.line(ox + 2, oy + 13, ox + 14, oy + 6, hull[0]);
        }
        '9' => {
            let cr = c5(["#4a3018", "#7a5228", "#a87a40", "#c89a58", "#e0ba78"]);
            let sack = c4(["#6a5434", "#9a8256", "#c0a876", "#dcc898"]);
            // two crates at the back
            for (bx, by) in [(0, 5), (8, 3)] {
                c.rect(ox + bx, oy + by, 8, 9, k);
                c.rect(ox + bx + 1, oy + by + 1, 6, 3, cr[3]);
                c.rect(ox + bx + 1, oy + by + 1, 6, 1, cr[4]);
                c.rect(ox + bx + 1, oy + by + 4, 6, 4, cr[2]);
                c.rect(ox + bx + 1, oy + by + 4, 6, 1, cr[0]);
                c.rect(ox + bx + 3, oy + by + 5, 2, 3, cr[1]);
            }
            // sacks in front
            for (bx, by) in [(4.5, 12.0), (11.0, 12.5)] {
                blob(c, fx + bx, fy + by, 3.6, 3.0, 0.1, seed, &sack, k);
                c.set((fx + bx) as i32, (fy + by - 3.0) as i32, sack[0]);
                c.set((fx + bx) as i32 - 1, (fy + by - 3.5) as i32, sack[3]);
            }
            c.line(ox + 1, oy + 9, ox + 14, oy + 6, hex("#d8c090"));
        }
        _ => {}
    }
}

// ============================================================== animated water

fn water_col(r: &R, x: i32, y: i32, depth: f32, dl: f32, dlf: f32, shallow: bool, f: i32) -> Color {
    let p = &r.p;
    let ph = f as f32 * TAU / 4.0;
    let xf = x as f32;
    let yf = y as f32;
    let ow = r.world;
    let sc = if ow { 0.7 } else { 1.0 };
    let mut v = 0.35 + depth * 3.55 + (vnoise(xf / 22.0, yf / 16.0, 601) - 0.5) * 0.7;
    let swell = (yf * 0.16 / sc + xf * 0.05 + vnoise(xf / 34.0, yf / 34.0, 605) * 6.0 - ph).sin();
    v -= swell * 0.15;
    let mut col = if shallow {
        let s = r.p.sand[1];
        let base = ramp(&p.water[..3], 0.6 + (vnoise(xf / 9.0, yf / 9.0, 602) - 0.5) * 1.2, x, y);
        mix(s, base, 0.62)
    } else {
        ramp(&p.water, v, x, y)
    };
    // caustic net in shallows
    if depth < 0.42 {
        let a = (xf * 0.38 / sc + (yf * 0.29 + ph).sin() * 1.7).sin() + (yf * 0.44 / sc + (xf * 0.23 - ph).sin() * 1.7).sin();
        if a.abs() < 0.14 {
            col = mix(col, WHITE, 0.28 * (1.0 - depth / 0.42));
        }
    }
    // short wave crests that twinkle
    let rowoff = vnoise(xf / 23.0, 0.5, 607) * 9.0;
    let rowh = if ow { 6.0 } else { 7.0 };
    let yy = yf + rowoff;
    let row = (yy / rowh).floor() as i32;
    let ry = (yy - row as f32 * rowh) as i32;
    let sx = x + row * 13;
    let seg = if ow { 9 } else { 11 };
    let id = sx.div_euclid(seg);
    let lx = sx.rem_euclid(seg);
    let h = hash2(id, row, 611);
    if h > 0.56 + depth * 0.14 {
        let len = (2.6 + 2.6 * (ph + h * TAU * 3.0).sin()).round() as i32;
        let start = (hash2(id, row, 612) * 4.0) as i32;
        if ry == 0 && lx >= start && lx < start + len {
            col = mix(col, p.foam, if depth < 0.3 { 0.45 } else if ow { 0.4 } else { 0.6 });
        } else if ry == 1 && lx > start && lx < start + len + 1 {
            col = ramp(&p.water, v + 0.9, x, y);
        }
    }
    // surf on natural shores; dark lip + soft ripple against masonry
    let dim = matches!(r.th, Theme::Cave | Theme::Shrine);
    let foam = if dim { mix(p.water[0], p.foam, 0.55) } else { p.foam };
    let fl = if shallow { 1.6 } else { 3.4 + 1.7 * (ph + vnoise(xf / 9.0, yf / 9.0, 613) * TAU).sin() };
    if dlf < 1.5 && !shallow {
        if hash2(x / 2, y / 2, 614 + f as u32) > 0.12 {
            col = foam;
        }
    } else if (dlf - fl).abs() < 0.65 && !shallow {
        col = mix(col, foam, if dim { 0.6 } else { 0.85 });
    } else if dlf < fl {
        col = mix(col, p.water[0], if shallow { 0.3 } else { 0.45 });
    } else if (dlf - fl - 3.0).abs() < 0.5 && vnoise(xf / 5.0, yf / 5.0, 615) > 0.45 && !shallow {
        col = mix(col, foam, 0.35);
    }
    if dl < dlf - 0.5 {
        if dl < 1.5 {
            col = shade(col, 0.6);
        } else if dl < 2.5 {
            col = shade(col, 0.8);
        } else if (dl - 4.0 - (ph + xf * 0.3 + yf * 0.3).sin()).abs() < 0.5 {
            col = mix(col, p.water[0], 0.5);
        }
    }
    // sparkle
    if depth > 0.25 && hash2(x, y, 620 + f as u32) > 0.9975 {
        col = p.foam;
    }
    if is_hollow(r.th) {
        col = voidsea_overlay(col, x, y, depth, f);
    } else if is_frost(r.th) && dl > 3.0 && !r.world {
        if let Some(fc) = floe_col(r, x, y, depth) {
            col = fc;
        }
    }
    col
}

fn draw_waterfall(r: &R, c: &mut Canvas, x: i32, y: i32, f: i32) {
    let g = r.g;
    let p = &r.p;
    let ox = x * 16;
    let oy = y * 16;
    let top = g.at(x, y - 1) != 'W';
    let bottom = g.at(x, y + 1) != 'W';
    let lv = lava_ramp();
    let ir = ice_ramp(r.th);
    let wr = match r.th {
        Theme::EmberCave => [lv[1], lv[2], lv[3], lv[4], lv[5]],
        Theme::Frost | Theme::FrostCave => [ir[1], ir[2], ir[3], ir[4], WHITE],
        Theme::Hollow => [p.water[2], p.water[1], p.water[0], p.moss[1], p.moss[2]],
        _ => [p.water[3], p.water[2], p.water[1], p.water[0], p.foam],
    };
    // a frozen waterfall barely moves: only its glints shift
    let f = if is_frost(r.th) { 0 } else { f };
    for yy in 0..16 {
        for xx in 2..14 {
            let (gx, gy) = (ox + xx, oy + yy);
            let speed = 1 + (hash2(gx, 0, 701) * 2.0) as i32;
            let s = (gy - f * 4 * speed + (hash2(gx, 1, 702) * 16.0) as i32).rem_euclid(12);
            let edge = xx == 2 || xx == 13;
            let mut v = 2.0 + (hash2(gx, 3, 703) - 0.5) * 1.5;
            if s < 2 {
                v = 4.0;
            } else if s < 4 {
                v += 0.8;
            }
            if edge {
                v = 0.0;
            } else if xx == 3 || xx == 12 {
                v -= 0.8;
            }
            if top && yy < 3 {
                v = if yy == 0 { 3.0 } else { 4.0 };
            }
            if bottom && yy > 11 {
                v = if hash2(gx, gy + f * 5, 704) > 0.4 { 4.0 } else { 3.0 };
            }
            c.set(gx, gy, ramp(&wr, v, gx, gy));
        }
    }
    // splash & mist into the tile below
    if bottom && g.at(x, y + 1) != '\0' {
        for i in 0..14 {
            let a = hash2(i, f, 705);
            let bx = ox + 1 + (hash2(i, x, 706) * 14.0) as i32;
            let by = oy + 16 + (a * 6.0) as i32;
            let rr = 1.0 + hash2(i, f + 9, 707) * 1.4;
            c.circle(bx as f32, by as f32, rr, if i % 3 == 0 { p.water[0] } else { p.foam });
        }
    }
}

// ============================================================== tall object sprites

/// Painterly canopy made of overlapping leaf clumps lit from the upper-left.
fn canopy(c: &mut Canvas, clumps: &mut [(f32, f32, f32)], leaf: &[Color; 5], seed: u32) {
    clumps.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for (i, &(cx, cy, r)) in clumps.iter().enumerate() {
        let s = seed + i as u32 * 17;
        let lobes = ((r * 0.9).round() as i32).max(4) as f32;
        let rot = hash2(i as i32, seed as i32, 3) * TAU;
        for y in (cy - r - 2.0).floor() as i32..=(cy + r + 2.0).ceil() as i32 {
            for x in (cx - r - 2.0).floor() as i32..=(cx + r + 2.0).ceil() as i32 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx);
                let scal = (ang * lobes + rot).sin().abs();
                let edge = r * (0.88 + 0.1 * vnoise(ang.cos() * 2.0 + 4.0, ang.sin() * 2.0 + 4.0, s)) + scal * 1.3 - 0.4;
                if d > edge {
                    continue;
                }
                let nx = dx / r;
                let ny = dy / r;
                let rr = d / edge;
                let l = -(nx * 0.62 + ny * 0.78) * 0.95 + (1.0 - rr * rr) * 0.5;
                let mut v = (l + 0.75) / 1.75 * 4.0;
                // leaf scale texture
                let row = y.div_euclid(4);
                let xo = x + (row.rem_euclid(2)) * 3;
                let lx = xo.div_euclid(5);
                let ux = xo.rem_euclid(5);
                let uy = y.rem_euclid(4);
                if hash2(lx, row, s + 5) > 0.4 {
                    if uy == 3 && (1..=3).contains(&ux) {
                        v -= 0.9;
                    } else if uy == 2 && (ux == 0 || ux == 4) {
                        v -= 0.5;
                    } else if uy == 0 && (1..=2).contains(&ux) && v > 2.2 {
                        v += 0.8;
                    }
                }
                if rr > 0.86 && nx * 0.62 + ny * 0.78 > -0.15 {
                    v = v.min(0.55);
                }
                c.set(x, y, ramp(leaf, v, x, y));
            }
        }
    }
}

fn trunk(c: &mut Canvas, cx: i32, top: i32, bottom: i32, w: i32, tr: &[Color; 4], flare: bool) {
    for y in top..=bottom {
        let t = (y - top) as f32 / (bottom - top).max(1) as f32;
        let extra = if flare && t > 0.75 { ((t - 0.75) / 0.25 * 3.0) as i32 } else { 0 };
        let hw = w / 2 + extra;
        for x in cx - hw..cx + hw + (w % 2) {
            let u = (x - (cx - hw)) as f32 / (2 * hw + (w % 2)).max(1) as f32;
            let mut v = 2.6 - u * 2.2;
            if (x * 3 + y / 3) % 5 == 0 {
                v -= 0.9;
            }
            if y < top + 3 {
                v -= 1.0;
            }
            c.set(x, y, ramp(tr, v, x, y));
        }
    }
}

fn tint_leaf(l: [Color; 5], variant: u32) -> [Color; 5] {
    match variant % 3 {
        1 => l.map(|c| mix(c, hex("#0a3a4a"), 0.12)),
        2 => l.map(|c| mix(c, hex("#c8d040"), 0.07)),
        _ => l,
    }
}

fn object_pal_theme(theme: Theme) -> Theme {
    match theme {
        Theme::Interior => Theme::Present,
        t => t,
    }
}

/// Tall object sprites: trees, pines, kelp trees, ferns, pillars, lamps, braziers, banners...
pub fn object_sprite(ch: char, theme: Theme, variant: u32) -> Canvas {
    let theme = object_pal_theme(theme);
    if matches!(theme, Theme::EmberWorld | Theme::FrostWorld | Theme::HollowWorld) {
        if matches!(ch, 'T' | 'K' | 'P') {
            return world_clump(ch, era_of(theme), variant);
        }
        return object_sprite(ch, era_of(theme), variant);
    }
    if is_new(theme) {
        if matches!(ch, 'T' | 'K' | 'P') {
            return tree_new(ch, theme, variant);
        }
        let mut c = object_sprite_base(ch, theme, variant);
        match theme {
            Theme::Frost if ch != 'E' => snow_cap_sprite(&mut c, 2, false),
            Theme::FrostCave if matches!(ch, 'I' | 'J' | 'F') => snow_cap_sprite(&mut c, 1, true),
            Theme::Hollow if matches!(ch, 'U' | '8' | 'l') => {
                let (w, h) = (c.w as i32, c.h as i32);
                ghost_grade(&mut c, 0, 0, w, h);
            }
            _ => {}
        }
        return c;
    }
    object_sprite_base(ch, theme, variant)
}

fn object_sprite_base(ch: char, theme: Theme, variant: u32) -> Canvas {
    let p = pal(theme);
    let v = variant as i32;
    let j = |k: i32, amp: f32| (hash2(v, k, 310 + ch as u32) - 0.5) * 2.0 * amp;
    let ow = theme == Theme::Overworld;
    match ch {
        'T' | 'K' if ow => {
            let mut c = Canvas::new(26, 24);
            let kelp = ch == 'K';
            let leaf = tint_leaf(if kelp { pal(Theme::Kelp).leaf } else { p.leaf }, variant);
            let spots: Vec<(f32, f32)> = match variant {
                0 => vec![(7.0 + j(1, 1.0), 9.0), (18.0 + j(2, 1.0), 8.0), (12.5 + j(3, 1.0), 13.5)],
                1 => vec![(8.0, 10.0 + j(1, 1.0)), (17.5, 12.5 + j(2, 1.0))],
                _ => vec![(13.0, 11.0)],
            };
            for (i, (tx, ty)) in spots.iter().enumerate() {
                trunk(&mut c, *tx as i32, *ty as i32 + 3, *ty as i32 + 7, 2, &p.trunk, false);
                let big = if variant == 2 { 2.5 } else { 0.8 };
                let mut cl = vec![(*tx, *ty, 4.8 + big + j(4 + i as i32, 0.5)), (*tx - 1.5, *ty - 2.0 - big * 0.5, 3.0 + big * 0.5)];
                canopy(&mut c, &mut cl, &leaf, 40 + i as u32 + variant * 7);
            }
            let ol = shade(leaf[0], 0.6);
            c.outline(ol);
            c
        }
        'P' if ow => {
            let mut c = Canvas::new(20, 22);
            let leaf = [shade(p.leaf[0], 0.9), shade(p.leaf[1], 0.92), mix(p.leaf[2], hex("#2a6a6a"), 0.25), mix(p.leaf[3], hex("#4aa08a"), 0.2), p.leaf[4]];
            for (i, tx) in [6, 14].iter().enumerate() {
                let ty = 3 + i as i32 * 2;
                trunk(&mut c, *tx, ty + 12, ty + 15, 2, &p.trunk, false);
                for tier in 0..3 {
                    let tyy = ty + tier * 4;
                    let hw = 2 + tier * 2;
                    for yy in 0..5 {
                        let w = (hw as f32 * (yy as f32 + 1.0) / 5.0).round() as i32;
                        for xx in -w..=w {
                            let vv = if xx < 0 { 3.2 } else if xx == 0 { 2.2 } else { 1.0 };
                            c.set(tx + xx, tyy + yy, ramp(&leaf, vv, tx + xx, tyy + yy));
                        }
                    }
                }
            }
            c.outline(shade(p.leaf[0], 0.6));
            c
        }
        'T' | 'K' => {
            let mut c = Canvas::new(36, 46);
            let kelp_tree = ch == 'K';
            let kelp_theme = matches!(theme, Theme::Kelp | Theme::Cave);
            let past = matches!(theme, Theme::Past | Theme::Shrine);
            let leaf = if kelp_tree {
                pal(Theme::Kelp).leaf
            } else if kelp_theme {
                c5(["#0c3426", "#1a5a30", "#2e823c", "#58aa48", "#9cd468"])
            } else {
                p.leaf
            };
            let leaf = tint_leaf(leaf, variant);
            let tr = if kelp_tree { pal(Theme::Kelp).trunk } else { p.trunk };
            // trunk + roots
            trunk(&mut c, 18, 24, 45, 6, &tr, true);
            if kelp_tree {
                // a twisting second limb
                for yy in 18..34 {
                    let xx = 18 + ((yy as f32 * 0.4).sin() * 3.0) as i32;
                    c.set(xx + 3, yy, tr[1]);
                    c.set(xx + 4, yy, tr[0]);
                }
            } else {
                for i in 0..6 {
                    c.set(14 - i / 2, 27 - i, tr[2]);
                    c.set(13 - i / 2, 27 - i, tr[1]);
                    c.set(22 + i / 2, 26 - i, tr[1]);
                    c.set(23 + i / 2, 26 - i, tr[0]);
                }
            }
            let mut cl: Vec<(f32, f32, f32)> = if kelp_tree {
                vec![(18.0, 13.0, 10.5), (9.0 + j(1, 1.5), 16.0, 7.0), (27.0 + j(2, 1.5), 16.0, 7.0), (13.0, 7.0 + j(3, 1.0), 7.0), (23.0, 7.0 + j(4, 1.0), 7.0), (18.0, 21.0, 8.0)]
            } else if past {
                vec![
                    (18.0, 16.0, 12.0),
                    (8.0 + j(1, 1.5), 18.0 + j(2, 1.5), 8.0),
                    (28.0 + j(3, 1.5), 18.0 + j(4, 1.5), 8.0),
                    (11.0 + j(5, 1.5), 9.0, 8.0),
                    (25.0 + j(6, 1.5), 9.0, 8.0),
                    (18.0 + j(7, 2.0), 5.5, 7.0),
                    (10.0, 25.0 + j(8, 1.0), 6.5),
                    (26.0, 25.0 + j(9, 1.0), 6.5),
                    (18.0 + j(10, 2.0), 26.0, 7.0),
                ]
            } else {
                vec![
                    (18.0, 15.0, 12.0),
                    (9.0 + j(1, 1.5), 19.0 + j(2, 1.5), 7.5),
                    (27.0 + j(3, 1.5), 19.0 + j(4, 1.5), 7.5),
                    (12.0 + j(5, 1.5), 9.0 + j(6, 1.0), 7.5),
                    (24.0 + j(7, 1.5), 9.0 + j(8, 1.0), 7.5),
                    (18.0 + j(9, 2.0), 6.0, 7.0),
                    (13.0 + j(10, 1.0), 25.0, 6.0),
                    (23.0 + j(11, 1.0), 25.0, 6.0),
                ]
            };
            if variant == 2 && !kelp_tree {
                cl.push((30.0, 12.0, 5.5));
                cl.retain(|cc| cc.2 < 12.0 || cc.0 != 18.0 || true);
            }
            if variant == 1 && !kelp_tree {
                cl.iter_mut().for_each(|cc| cc.2 *= 0.93);
                for cc in cl.iter_mut() {
                    cc.1 += 1.5;
                }
            }
            canopy(&mut c, &mut cl, &leaf, 100 + variant * 31 + ch as u32);
            let ol = shade(leaf[0], 0.55);
            c.outline(ol);
            if kelp_tree || kelp_theme {
                // hanging fronds / moss
                let (fa, fb, tip) = if kelp_tree { (hex("#3ab07a"), hex("#1e7a5a"), hex("#d8d870")) } else { (hex("#8aa880"), hex("#5a7a5a"), hex("#a8c098")) };
                for f in 0..8 {
                    let fx = 6 + f * 3 + (hash2(f, v, 303) * 2.0) as i32;
                    let start = (14..32).find(|&yy| c.get(fx, yy)[3] > 0 && c.get(fx, yy + 1)[3] == 0 || yy == 31).unwrap_or(24);
                    let len = 5 + (hash2(f, v, 304) * 10.0) as i32;
                    for yy in 0..len {
                        let wob = ((yy as f32 * 0.6 + f as f32).sin() * 1.0).round() as i32;
                        let col = if yy == len - 1 { tip } else if yy % 2 == 0 { fa } else { fb };
                        c.set(fx + wob, start + yy, col);
                    }
                }
            } else if past && variant == 1 {
                for i in 0..7 {
                    let (fx, fy) = ((6.0 + hash2(i, v, 305) * 24.0) as i32, (6.0 + hash2(v, i, 306) * 20.0) as i32);
                    if c.get(fx, fy)[3] > 0 && c.get(fx + 1, fy + 1)[3] > 0 {
                        c.set(fx, fy, hex("#f8a030"));
                        c.set(fx + 1, fy, hex("#e86a20"));
                        c.set(fx, fy + 1, hex("#c04a18"));
                        c.set(fx + 1, fy + 1, hex("#a03a10"));
                    }
                }
            } else if variant == 2 && theme == Theme::Present {
                for i in 0..9 {
                    let (fx, fy) = ((6.0 + hash2(i, v, 307) * 24.0) as i32, (4.0 + hash2(v, i, 308) * 22.0) as i32);
                    if c.get(fx, fy)[3] > 0 && c.get(fx, fy + 1)[3] > 0 {
                        c.set(fx, fy, hex("#fff0f4"));
                        c.set(fx, fy + 1, hex("#f0a0b8"));
                    }
                }
            }
            c
        }
        'P' => {
            let mut c = Canvas::new(28, 46);
            let leaf = [hex("#0c2a26"), mix(p.leaf[1], hex("#14443e"), 0.4), mix(p.leaf[2], hex("#22605a"), 0.35), mix(p.leaf[3], hex("#3a8a6a"), 0.3), mix(p.leaf[4], hex("#8ad0a0"), 0.3)];
            trunk(&mut c, 14, 32, 45, 4, &p.trunk, true);
            let tiers = 5;
            for tier in (0..tiers).rev() {
                let ty = 1 + tier * 6 + j(tier, 0.6) as i32;
                let hw = 4.0 + tier as f32 * 2.3;
                let th = 10;
                for yy in 0..th {
                    let t = (yy as f32 + 1.0) / th as f32;
                    let w = hw * t;
                    for xx in (-w.ceil() as i32)..=(w.ceil() as i32) {
                        let fx = xx as f32;
                        if fx.abs() > w {
                            continue;
                        }
                        // drooping, jagged lower edge
                        let jag = ((xx + 40) % 3) as f32;
                        if yy as f32 > th as f32 - 2.0 - jag * 0.7 + (fx.abs() / hw) * 1.5 - 1.0 && yy >= th - 3 {
                            continue;
                        }
                        let rel = fx / hw;
                        let mut vv = 2.4 - rel * 1.6 - t * 0.4;
                        if ((xx - yy * 2).rem_euclid(5)) == 0 {
                            vv -= 0.8;
                        } else if ((xx + yy).rem_euclid(6)) == 0 && rel < 0.2 {
                            vv += 0.7;
                        }
                        c.set(14 + xx, ty + yy, ramp(&leaf, vv, 14 + xx, ty + yy));
                    }
                }
            }
            c.outline(shade(leaf[0], 0.7));
            c
        }
        'I' => {
            let mut c = Canvas::new(16, 38);
            let st = if is_new(theme) {
                shrine_cols(theme).0
            } else if theme == Theme::Cave {
                c5(["#1e1c34", "#3a3858", "#5a5a7e", "#8484a6", "#b4b4cc"])
            } else {
                c5(["#2a3048", "#4c5674", "#76809e", "#a4aec6", "#d4dae8"])
            };
            let k = p.ink;
            // plinth
            c.rect(0, 31, 16, 7, k);
            c.rect(1, 32, 14, 5, st[2]);
            c.rect(1, 32, 14, 1, st[4]);
            c.rect(1, 35, 14, 2, st[1]);
            c.rect(2, 29, 12, 3, k);
            c.rect(3, 29, 10, 2, st[3]);
            // shaft with fluting
            c.rect(2, 8, 12, 22, k);
            for yy in 8..30 {
                for xx in 3..13 {
                    let u = (xx - 3) as f32 / 9.0;
                    let mut vv = 3.4 - u * 3.0;
                    if (xx - 3) % 3 == 2 {
                        vv -= 0.9;
                    }
                    c.set(xx, yy, ramp(&st, vv, xx, yy));
                }
            }
            // capital
            c.rect(0, 2, 16, 7, k);
            c.rect(1, 3, 14, 4, st[3]);
            c.rect(1, 3, 14, 1, st[4]);
            c.rect(1, 6, 14, 1, st[1]);
            c.circle(2.5, 6.5, 2.0, st[2]);
            c.circle(13.5, 6.5, 2.0, st[1]);
            c.set(2, 6, st[4]);
            c.set(13, 6, st[3]);
            c.rect(0, 0, 16, 3, k);
            c.rect(1, 0, 14, 2, st[4]);
            // glowing rune
            let teal = if is_new(theme) { shrine_cols(theme).1 } else { hex("#5af0e0") };
            for (gx, gy) in [(7, 13), (8, 13), (6, 14), (9, 14), (7, 15), (8, 16), (7, 17), (6, 18), (9, 18), (7, 19), (8, 19), (7, 21), (8, 22)] {
                c.set(gx, gy, teal);
            }
            c.set(8, 15, hex("#c8fff8"));
            if theme == Theme::Cave || theme == Theme::Kelp {
                for yy in 24..31 {
                    if hash2(yy, v, 320) < 0.6 {
                        c.set(3 + (hash2(v, yy, 321) * 3.0) as i32, yy, p.moss[1]);
                    }
                }
                c.rect(1, 31, 5, 1, p.moss[2]);
            }
            c
        }
        'l' => {
            let mut c = Canvas::new(16, 34);
            let iron = c3(["#14141e", "#2a2a3a", "#4a4a5e"]);
            c.rect(4, 30, 8, 4, iron[0]);
            c.rect(5, 30, 6, 2, iron[1]);
            c.rect(5, 30, 2, 1, iron[2]);
            c.rect(6, 10, 4, 21, iron[0]);
            c.rect(7, 10, 1, 21, iron[2]);
            c.rect(8, 10, 1, 21, iron[1]);
            c.rect(5, 18, 6, 1, iron[1]);
            // lantern head
            c.rect(3, 2, 10, 9, iron[0]);
            let gl = c4(["#e08a30", "#ffc050", "#ffe890", "#fffce8"]);
            for yy in 3..10 {
                for xx in 4..12 {
                    let d = ((xx as f32 - 7.5).powi(2) + (yy as f32 - 6.0).powi(2)).sqrt();
                    c.set(xx, yy, ramp(&gl, 3.4 - d * 0.7, xx, yy));
                }
            }
            c.rect(7, 3, 2, 7, iron[1]);
            c.rect(2, 1, 12, 2, iron[1]);
            c.rect(4, 0, 8, 1, iron[2]);
            c.rect(7, -1, 2, 1, iron[2]);
            c.rect(4, 10, 8, 1, iron[1]);
            c
        }
        'E' => {
            let mut c = Canvas::new(16, 30);
            let iron = c4(["#14121a", "#2a2630", "#4a4452", "#6e6676"]);
            // tripod legs
            c.line(4, 29, 7, 18, iron[1]);
            c.line(11, 29, 8, 18, iron[0]);
            c.line(8, 29, 8, 18, iron[2]);
            c.rect(3, 29, 3, 1, iron[0]);
            c.rect(10, 29, 3, 1, iron[0]);
            // bowl
            c.rect(2, 14, 12, 1, iron[0]);
            for yy in 15..19 {
                let w = 6 - (yy - 15);
                for xx in 8 - w..8 + w {
                    let vv = if xx < 6 { 3 } else if xx > 10 { 0 } else { 2 };
                    c.set(xx, yy, iron[vv]);
                }
            }
            c.rect(2, 14, 12, 1, iron[3]);
            // embers
            c.rect(4, 13, 8, 1, hex("#c83a1a"));
            c.set(6, 13, hex("#ffb040"));
            c.set(9, 13, hex("#ff7020"));
            // layered flame
            let layers = [(hex("#c8301a"), 5.5, 12.0), (hex("#f06a20"), 4.4, 10.0), (hex("#ffb03a"), 3.0, 7.5), (hex("#fff0a0"), 1.6, 4.5)];
            for (li, (col, w, hgt)) in layers.iter().enumerate() {
                for yy in 0..(*hgt as i32) {
                    let t = yy as f32 / hgt;
                    let ww = w * (1.0 - t).powf(0.7) + if li == 0 { (yy as f32 * 1.3 + v as f32).sin() * 0.7 } else { 0.0 };
                    let cx = 8.0 + (t * 3.0 + v as f32).sin() * t * 1.5;
                    for xx in (cx - ww).round() as i32..(cx + ww).round() as i32 {
                        c.set(xx, 13 - yy, *col);
                    }
                }
            }
            c.set(5, 2, hex("#ffb03a"));
            c.set(11, 4, hex("#f06a20"));
            c
        }
        'J' => {
            let mut c = Canvas::new(16, 30);
            let rk = p.rock;
            let hgt = 24 + (hash2(v, 1, 330) * 5.0) as i32;
            for yy in 0..hgt {
                let t = yy as f32 / hgt as f32; // 0 tip .. 1 base
                let w = 1.0 + t.powf(1.3) * 6.5;
                let cx = 8.0 + (t * 4.0 + v as f32).sin() * 0.6;
                for xx in (cx - w).floor() as i32..=(cx + w).ceil() as i32 {
                    let u = (xx as f32 + 0.5 - (cx - w)) / (2.0 * w);
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let mut vv = 3.6 - u * 3.4;
                    let ry = 30 - hgt + yy;
                    if (ry + (u * 3.0) as i32) % 5 == 0 {
                        vv -= 0.7;
                    }
                    if u < 0.3 && hash2(xx, ry, 331) > 0.85 {
                        vv = 4.0;
                    }
                    c.set(xx, ry, ramp(&rk, vv, xx, ry));
                }
            }
            c.outline(p.ink);
            let tip = match theme {
                Theme::Ember | Theme::EmberCave => hex("#ff9a30"),
                Theme::Hollow => hex("#b8f8ff"),
                _ => hex("#bff8ff"),
            };
            c.set(7, 30 - hgt + 1, tip);
            if is_ember(theme) {
                c.set(7, 30 - hgt + 2, hex("#c8401a"));
            }
            c
        }
        'U' => {
            let mut c = Canvas::new(20, 46);
            let wood = c4(["#3a2216", "#5e3a24", "#845432", "#a87244"]);
            let k = p.ink;
            c.rect(6, 43, 8, 3, k);
            c.rect(7, 43, 6, 2, hex("#8a8284"));
            c.rect(8, 4, 3, 40, k);
            c.rect(9, 4, 1, 40, wood[3]);
            c.rect(10, 4, 1, 40, wood[1]);
            c.circle(9.5, 3.0, 2.2, hex("#a07818"));
            c.circle(9.0, 2.5, 1.4, hex("#f8d860"));
            // crossbar
            c.rect(2, 15, 16, 2, wood[2]);
            c.rect(2, 15, 16, 1, wood[3]);
            // pennant flag streaming right
            let flag = if v == 1 { hex("#3a6ad0") } else if v == 2 { hex("#2a9a6a") } else { hex("#d83a3a") };
            for yy in 0..11 {
                let len = ((11 - yy) as f32 * 0.85) as i32 + 1;
                for xx in 0..len {
                    let wav = ((xx as f32 * 0.7).sin() * 1.0).round() as i32;
                    let col = if yy == 0 { mix(flag, WHITE, 0.3) } else if yy > 8 || xx > len - 2 { shade(flag, 0.7) } else { flag };
                    c.set(11 + xx, 4 + yy + wav, col);
                }
            }
            c.rect(11, 7, 4, 1, hex("#f8d860"));
            c.rect(11, 8, 2, 1, hex("#f8d860"));
            // streamers from the crossbar
            let cols = [hex("#f8d860"), hex("#f07aa8"), hex("#6ac0f0"), hex("#80d060"), hex("#ffffff")];
            for (i, sx) in [2, 4, 6, 13, 16].iter().enumerate() {
                let len = 10 + (hash2(i as i32, v, 340) * 10.0) as i32;
                let col = cols[(i + v as usize) % 5];
                for yy in 0..len {
                    let wob = ((yy as f32 * 0.5 + i as f32 * 1.3).sin() * 1.2).round() as i32;
                    c.set(*sx + wob, 17 + yy, if yy % 4 == 3 { shade(col, 0.75) } else { col });
                }
            }
            c
        }
        'F' => {
            let mut c = Canvas::new(32, 38);
            let kelpish = matches!(theme, Theme::Kelp | Theme::Cave);
            let leaf = if kelpish { pal(Theme::Kelp).leaf } else { p.leaf };
            let ol = shade(leaf[0], 0.6);
            if variant == 1 {
                // palm: segmented curved trunk + crown of fronds
                for yy in 12..38 {
                    let t = (yy - 12) as f32 / 26.0;
                    let cx = 16.0 + (1.0 - t).powi(2) * 4.0;
                    for xx in -2..=2 {
                        let vv = if xx < 0 { 3.0 } else if xx == 2 { 0.5 } else { 1.8 } - if yy % 4 == 0 { 0.9 } else { 0.0 };
                        c.set(cx as i32 + xx, yy, ramp(&p.trunk, vv, cx as i32 + xx, yy));
                    }
                }
                let fronds = [(-2.6, 13.0), (-2.0, 14.0), (-1.2, 12.0), (-0.4, 9.0), (0.4, 11.0), (1.0, 13.0), (-PI / 2.0, 9.0), (2.2, 9.0)];
                for (i, (ang, len)) in fronds.iter().enumerate() {
                    let (mut px, mut py) = (20.0f32, 12.0f32);
                    let mut a = *ang;
                    let steps = (*len * 1.2) as i32;
                    for s in 0..steps {
                        px += a.cos();
                        py += a.sin();
                        a += if a.cos() > 0.0 { 0.06 } else { -0.06 };
                        let t = s as f32 / steps as f32;
                        let w = (2.5 * (1.0 - t)).max(0.6);
                        for o in -(w as i32)..=(w as i32) {
                            let qx = px.round() as i32;
                            let qy = (py + o as f32).round() as i32;
                            let vv = if o < 0 { 3.3 } else if o == 0 { 2.3 } else { 1.2 } - t * 0.5 + if (s + o) % 3 == 0 { -0.6 } else { 0.0 };
                            c.set(qx, qy, ramp(&leaf, vv, qx, qy));
                        }
                    }
                    let _ = i;
                }
                c.circle(20.0, 13.0, 2.0, hex("#7a5a2a"));
                c.set(19, 12, hex("#b08a40"));
            } else {
                // big fern: arching tapered fronds with serrated edges
                let n = 7 + variant as i32;
                let mut fr: Vec<(f32, f32, f32)> = (0..n)
                    .map(|i| {
                        let t = i as f32 / (n - 1) as f32;
                        let ang = -PI + 0.35 + t * (PI - 0.7) + (hash2(i, v, 350) - 0.5) * 0.2;
                        let len = 13.0 + (1.0 - (t - 0.5).abs() * 2.0) * 6.0 + hash2(v, i, 351) * 3.0;
                        (ang, len, if ang < -PI / 2.0 { -1.0 } else { 1.0 })
                    })
                    .collect();
                fr.sort_by(|a, b| (b.0 + PI / 2.0).abs().partial_cmp(&(a.0 + PI / 2.0).abs()).unwrap());
                for (ang, len, side) in fr {
                    let (mut px, mut py) = (16.0f32, 34.0f32);
                    let mut a = ang;
                    let steps = (len * 1.4) as i32;
                    for s_ in 0..steps {
                        px += a.cos() * 0.75;
                        py += a.sin() * 0.75;
                        a += 0.035 * side;
                        let t = s_ as f32 / steps as f32;
                        let w = (3.6 * (1.0 - t) * (0.6 + 0.4 * ((s_ as f32) * 1.1).sin().abs())).max(0.5);
                        let (nx, ny) = (-a.sin(), a.cos());
                        let wi = w.ceil() as i32;
                        for o in -wi..=wi {
                            let of = o as f32;
                            if of.abs() > w {
                                continue;
                            }
                            let qx = (px + nx * of).round() as i32;
                            let qy = (py + ny * of).round() as i32;
                            let up = ny * of < 0.0;
                            let mut vv = if o == 0 { 1.2 } else if up { 3.4 } else { 2.0 };
                            if of.abs() > w - 0.8 {
                                vv -= 0.9;
                            }
                            vv -= t * 0.4;
                            c.set(qx, qy, ramp(&leaf, vv, qx, qy));
                        }
                    }
                }
                c.ellipse(16.0, 34.0, 3.0, 1.5, leaf[0]);
            }
            c.outline(ol);
            c
        }
        '8' => {
            let mut c = Canvas::new(18, 34);
            let wood = c4(["#2e1a10", "#4e3020", "#6e4a2e", "#906640"]);
            let k = p.ink;
            c.rect(3, 31, 6, 3, k);
            c.rect(4, 31, 4, 2, wood[1]);
            c.rect(4, 2, 4, 30, k);
            c.rect(5, 2, 1, 30, wood[3]);
            c.rect(6, 2, 1, 30, wood[1]);
            // arm and brace
            c.rect(4, 3, 12, 3, k);
            c.rect(5, 4, 10, 1, wood[2]);
            c.line(6, 10, 11, 5, wood[1]);
            // hanging lantern
            c.rect(13, 5, 1, 4, hex("#3a3030"));
            c.rect(10, 8, 7, 1, k);
            let lan = c4(["#a02a1a", "#e05a2a", "#ffa040", "#fff0b0"]);
            for yy in 9..18 {
                for xx in 10..17 {
                    let dx = (xx as f32 + 0.5 - 13.5) / 3.6;
                    let dy = (yy as f32 + 0.5 - 13.5) / 4.6;
                    if dx * dx + dy * dy > 1.0 {
                        continue;
                    }
                    let d = (dx * dx + dy * dy).sqrt();
                    let mut vv = 3.3 - d * 2.6 - dx.max(0.0);
                    if yy % 3 == 0 {
                        vv -= 0.8;
                    }
                    c.set(xx, yy, ramp(&lan, vv, xx, yy));
                }
            }
            c.rect(11, 18, 5, 1, k);
            c.rect(13, 19, 1, 3, hex("#e0b040"));
            c
        }
        _ => Canvas::new(16, 16),
    }
}


// ============================================================== chapter 2-4 environments

/// Small scattered details on the new grounds (dead grass, pumice, crystal shards...).
fn paint_new_stamps(r: &R, c: &mut Canvas) {
    let p = &r.p;
    let vg = veg(r.th, p);
    let cave = r.is_cave_like();
    for by in 0..r.ph / 9 + 1 {
        for bx in 0..r.pw / 9 + 1 {
            let h = rnd(bx, by, 860);
            let x = bx * 9 + rndi(bx, by, 861, 8);
            let y = by * 9 + rndi(bx, by, 862, 8);
            let t = r.t(x, y);
            if t != TG && !(t == TC && cave) {
                continue;
            }
            if r.t(x - 2, y) != t || r.t(x + 2, y) != t || r.t(x, y - 3) != t || r.t(x, y + 2) != t || r.dwat(x, y) < 4.0 {
                continue;
            }
            let i = (y * r.pw + x) as usize;
            if dget(&r.lv_out, i) < 4.0 || dget(&r.vd_out, i) < 4.0 {
                continue;
            }
            match r.th {
                Theme::Ember | Theme::EmberCave => {
                    if h < 0.16 && !cave {
                        // dry grass tuft
                        for (k, dx) in [-2i32, -1, 0, 1, 2].iter().enumerate() {
                            let hh = 2 + rndi(bx + k as i32, by, 863, 3);
                            for j in 0..hh {
                                let col = if j == hh - 1 { vg[4] } else if j == 0 { vg[1] } else { vg[2 + (k % 2)] };
                                c.set(x + dx + if j == hh - 1 { dx.signum() } else { 0 }, y - j, col);
                            }
                        }
                    } else if h < 0.34 {
                        // pumice / basalt chunk
                        let s = &p.rock;
                        c.rect(x, y, 3, 2, s[2]);
                        c.set(x, y, s[4]);
                        c.set(x + 1, y, s[3]);
                        c.rect(x, y + 2, 3, 1, p.ink);
                        c.set(x + 3, y + 1, p.ink);
                    } else if h < 0.42 {
                        // smouldering ember cluster
                        c.set(x, y, hex("#ffcf5a"));
                        c.set(x + 1, y, hex("#ff7a26"));
                        c.set(x, y + 1, hex("#c8401a"));
                        c.set(x + 2, y + 1, hex("#8a2a14"));
                        c.set(x - 1, y + 1, hex("#5a1e12"));
                    }
                }
                Theme::Frost | Theme::FrostCave => {
                    if h < 0.12 && !cave {
                        // dead stalks poking out of the snow
                        for (k, dx) in [-1i32, 1, 2].iter().enumerate() {
                            let hh = 3 + rndi(bx + k as i32, by, 864, 3);
                            for j in 0..hh {
                                c.set(x + dx + if j > 2 { dx.signum() } else { 0 }, y - j, if j == 0 { vg[1] } else { vg[2] });
                            }
                        }
                        c.rect(x - 2, y + 1, 6, 1, p.grass[1]);
                    } else if h < 0.26 {
                        // stone peeking out of the snow, with a snow cap
                        let s = &p.stone;
                        c.rect(x, y + 1, 4, 2, s[1]);
                        c.set(x + 3, y + 2, s[0]);
                        c.rect(x, y, 4, 1, p.grass[4]);
                        c.set(x + 1, y - 1, p.grass[4]);
                        c.rect(x - 1, y + 3, 6, 1, p.grass[1]);
                    } else if h < 0.33 {
                        // little animal tracks
                        for k in 0..4 {
                            c.set(x + k * 3, y + (k % 2) * 2, p.grass[1]);
                        }
                    }
                }
                _ => {
                    if h < 0.2 {
                        // tiny time-crystal shard
                        let cols = [p.moss[2], hex("#c8b0ff"), hex("#f0f0ff")];
                        let col = cols[rndi(bx, by, 865, 3) as usize];
                        let hh = 2 + rndi(bx, by, 866, 3);
                        for j in 0..hh {
                            c.set(x, y - j, if j == hh - 1 { WHITE } else { col });
                            if j < hh - 1 {
                                c.set(x + 1, y - j, shade(col, 0.6));
                            }
                        }
                        c.set(x - 1, y, p.grass[0]);
                        c.set(x + 2, y, p.grass[0]);
                    } else if h < 0.3 {
                        c.set(x, y, hex("#b8a8ff"));
                    }
                }
            }
        }
    }
}

/// Ground around lava glows with heat (crusted rim), ground around the void gets a tide-light rim.
fn paint_hazard_edges(r: &R, c: &mut Canvas) {
    if r.lv_out.is_empty() && r.vd_out.is_empty() {
        return;
    }
    let p = &r.p;
    let heat = hex("#ff6a1a");
    for py in 0..r.ph {
        for px in 0..r.pw {
            let i = (py * r.pw + px) as usize;
            if c.px[i][3] <= 3 {
                continue;
            }
            let dl = dget(&r.lv_out, i);
            if dl < 14.0 {
                let col = getc(c, px, py);
                let n = vnoise(px as f32 / 4.0, py as f32 / 4.0, 870);
                let out = if dl < 1.6 + n * 1.2 {
                    if hash2(px, py, 871) > 0.85 { hex("#ff9a30") } else { hex("#1e0c0a") }
                } else if dl < 3.2 + n {
                    mix(hex("#3a140c"), heat, 0.25)
                } else {
                    let k = (1.0 - dl / 14.0).powf(1.6) * 0.62;
                    mix(col, heat, k)
                };
                c.px[i] = [(out.r * 255.0) as u8, (out.g * 255.0) as u8, (out.b * 255.0) as u8, 255];
                continue;
            }
            let dv = dget(&r.vd_out, i);
            if dv < 4.0 {
                let col = getc(c, px, py);
                let rim = if is_hollow(r.th) { p.moss[2] } else { p.rock[4] };
                let out = if dv < 1.2 {
                    rim
                } else if dv < 2.2 {
                    mix(col, p.moss[1], 0.5)
                } else {
                    mix(col, p.rock[0], 0.35)
                };
                c.px[i] = [(out.r * 255.0) as u8, (out.g * 255.0) as u8, (out.b * 255.0) as u8, 255];
            }
        }
    }
}

/// Animated molten rock. `din` = distance into the lava from its shore.
fn lava_col(x: i32, y: i32, din: f32, f: i32) -> Color {
    let lr = lava_ramp();
    let ph = f as f32 * TAU / 4.0;
    let (xf, yf) = (x as f32, y as f32);
    let (ox, oy) = (ph.cos() * 2.5, ph.sin() * 2.0);
    let n = fbm((xf + ox) / 18.0, (yf + oy) / 12.0, 851);
    let n2 = vnoise((xf - ox * 1.5) / 6.0, (yf + oy * 1.5) / 5.0, 852);
    let mut v = 2.55 + (n - 0.5) * 3.4 + (n2 - 0.5) * 1.1 + (ph + xf * 0.05 + yf * 0.07).sin() * 0.2;
    // drifting crust plates with glowing seams
    let (d1, d2, id, ..) = vor(xf + ox * 0.6, yf + oy * 0.6, 12.0, 853);
    let e = (d2 - d1) * 12.0;
    if idf(id) < 0.5 && n < 0.6 {
        if e < 1.0 {
            v = 3.6;
        } else if e < 1.8 {
            v = 2.4;
        } else {
            v = 0.55 + (n2 - 0.5) * 0.8 + if (x + y * 2) % 7 == 0 { 0.6 } else { 0.0 };
        }
    }
    // hot swirl highlights
    let sw = ((xf + oy * 2.0) * 0.21 + (yf * 0.13 + n * 6.0)).sin();
    if sw > 0.97 && v > 2.5 {
        v = 5.0;
    }
    // shore: cooled black crust, then a white-hot rim
    if din < 1.5 {
        v = 0.2;
    } else if din < 2.5 {
        v = v.min(1.2);
    } else if din < 4.5 {
        v = v.max(3.6 + (ph + xf * 0.3).sin() * 0.4);
    }
    // bubbles that swell and pop across the 4 frames
    let (bx, by) = (x.div_euclid(10), y.div_euclid(9));
    let hb = hash2(bx, by, 854);
    if hb > 0.78 && din > 5.0 {
        let cx = bx * 10 + 3 + (hash2(bx, by, 855) * 4.0) as i32;
        let cy = by * 9 + 3 + (hash2(bx, by, 856) * 3.0) as i32;
        let age = (f + (hb * 40.0) as i32).rem_euclid(4);
        let rad = [0.8f32, 1.6, 2.3, 0.0][age as usize];
        let d = (((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32).sqrt();
        if rad > 0.0 && d <= rad + 0.5 {
            v = if d > rad - 0.7 { 4.3 } else { 2.2 };
        }
    }
    ramp(&lr, v, x, y)
}

/// Animated void abyss: starfield and violet mist, with the rocky underside of any land above.
fn void_col(r: &R, x: i32, y: i32, din: f32, up: f32, f: i32) -> Color {
    let p = &r.p;
    let (xf, yf) = (x as f32, y as f32);
    let ph = f as f32 * TAU / 4.0;
    // underside of the floating land above (jagged, tapering stalactites)
    let len = 5.0 + vnoise(xf / 5.0, 3.0, 880) * 11.0 + (vnoise(xf / 2.0, 7.0, 881) - 0.5) * 5.0;
    if up <= len {
        let t = up / len.max(1.0);
        let mut v = 3.3 - t * 2.8 + (vnoise(xf / 3.0, yf / 2.0, 882) - 0.5) * 0.8;
        // light catches the left flank of each hanging spur
        if vnoise((xf + 1.0) / 5.0, 3.0, 880) > vnoise(xf / 5.0, 3.0, 880) {
            v += 0.5;
        }
        if (yf + vnoise(xf / 6.0, 0.0, 883) * 3.0).rem_euclid(5.0) < 1.0 {
            v -= 0.6;
        }
        if up >= len - 1.0 {
            return p.ink;
        }
        let mut col = ramp(&p.rock, v, x, y);
        if is_hollow(r.th) && (vnoise(xf / 4.0, yf / 7.0, 884) - 0.5).abs() < 0.012 && t < 0.6 {
            col = p.moss[1];
        }
        return col;
    }
    let deep = hex("#04030a");
    let mist = if is_hollow(r.th) { hex("#2a1a52") } else { hex("#1c1430") };
    let k = (1.0 - (din / 14.0)).max(0.0).powi(2);
    let neb = fbm((xf + ph.cos() * 3.0) / 30.0, (yf + ph.sin() * 3.0) / 22.0, 885);
    let mut col = mix(deep, mist, (k * 0.8 + (neb - 0.45).max(0.0) * 1.1).min(1.0));
    if neb > 0.68 {
        col = mix(col, hex("#1e4a6a"), ((neb - 0.68) * 2.5).min(0.5));
    }
    // stars, twinkling over the 4 frames
    let h = hash2(x, y, 886);
    if h > 0.994 {
        let tw = (ph + h * 1000.0).sin() * 0.5 + 0.5;
        let b = if h > 0.9985 { 1.0 } else { 0.45 + tw * 0.45 };
        col = mix(col, if h > 0.998 { hex("#c8f8ff") } else { hex("#e8e0ff") }, b);
    }
    // drifting tide-motes (bright cores with soft cross)
    let (bx, by) = (x.div_euclid(23), y.div_euclid(19));
    let hm = hash2(bx, by, 887);
    if hm > 0.6 {
        let mx = bx * 23 + 4 + (hash2(bx, by, 888) * 14.0) as i32;
        let my = by * 19 + 3 + (hash2(bx, by, 889) * 12.0) as i32 - f;
        let d = (x - mx).abs() + (y - my).abs();
        if d == 0 {
            col = hex("#c8fffa");
        } else if d == 1 {
            col = mix(col, p.moss[1], 0.6);
        }
    }
    col
}

/// Hollow sea: a starlit inverted ocean.
fn voidsea_overlay(col: Color, x: i32, y: i32, depth: f32, f: i32) -> Color {
    let h = hash2(x, y, 890);
    if depth > 0.3 && h > 0.993 {
        let tw = ((f as f32) * TAU / 4.0 + h * 900.0).sin() * 0.5 + 0.5;
        return mix(col, hex("#f0ecff"), 0.4 + tw * 0.6);
    }
    col
}

/// Static ice floes drifting on frozen-sea water.
fn floe_col(r: &R, x: i32, y: i32, depth: f32) -> Option<Color> {
    if depth < 0.3 {
        return None;
    }
    let (xf, yf) = (x as f32, y as f32);
    let (d1, _, id, _, oy) = vor(xf, yf * 1.4, 20.0, 895);
    let lim = 0.2 + idf(id) * 0.5 + (vnoise(xf / 3.0, yf / 3.0, 896) - 0.5) * 0.08;
    if idf(id) < 0.25 && d1 < lim {
        let ir = ice_ramp(r.th);
        let col = if d1 > lim - 0.05 {
            if oy > 0.0 { ir[0] } else { ir[3] }
        } else if oy < -0.08 {
            ir[4]
        } else {
            ir[3]
        };
        return Some(col);
    }
    if idf(id) < 0.25 && d1 < lim + 0.05 && oy > 0.0 {
        return Some(shade(r.p.water[4], 0.9));
    }
    None
}

/// Rising steam puffs above a vent ('7'), one cycle over the 4 frames.
fn draw_steam(c: &mut Canvas, x: i32, y: i32, f: i32, th: Theme) {
    let cx = x as f32 * 16.0 + 8.0;
    let base = y as f32 * 16.0 + 9.0;
    let col = if is_hollow(th) { hex("#b8f8f4") } else { hex("#f4f4f4") };
    for k in 0..3 {
        let t = ((f as f32 + k as f32 * 1.33) / 4.0).fract();
        let py = base - t * 20.0;
        let px = cx + (t * 5.0 + k as f32 * 2.1 + x as f32).sin() * (1.0 + t * 2.5);
        let rad = 2.0 + t * 3.2;
        let a = 0.42 * (1.0 - t).powf(0.8);
        for yy in (py - rad).floor() as i32..=(py + rad).ceil() as i32 {
            for xx in (px - rad).floor() as i32..=(px + rad).ceil() as i32 {
                let dx = xx as f32 + 0.5 - px;
                let dy = yy as f32 + 0.5 - py;
                let d = (dx * dx + dy * dy).sqrt() / rad;
                if d > 1.0 || (d > 0.7 && bayer(xx, yy) < (d - 0.7) / 0.3) {
                    continue;
                }
                let lit = if dx + dy < -rad * 0.3 { 1.0 } else { 0.8 };
                c.set(xx, yy, with_alpha(shade(col, lit), a));
            }
        }
    }
}

/// Vent opening on the ground ('7').
fn paint_vent(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let ox = x * 16;
    let oy = y * 16;
    let p = &r.p;
    let fx = ox as f32;
    let fy = oy as f32;
    if is_frost(r.th) {
        // iron grate set in a stone ring, warm light below
        c.ellipse(fx + 8.0, fy + 9.5, 6.5, 4.5, p.ink);
        c.ellipse(fx + 8.0, fy + 9.0, 5.5, 3.6, p.stone[3]);
        c.ellipse(fx + 8.0, fy + 9.5, 4.5, 2.8, hex("#3a1a10"));
        c.ellipse(fx + 8.0, fy + 10.0, 3.0, 1.6, hex("#c8641e"));
        for gx in [4, 6, 8, 10, 12] {
            c.rect(ox + gx, oy + 6, 1, 7, hex("#2a2a36"));
        }
        c.rect(ox + 3, oy + 9, 11, 1, hex("#2a2a36"));
        c.ellipse(fx + 8.0, fy + 5.6, 4.0, 1.0, p.grass[4]);
        return;
    }
    // natural fumarole: crusted cone around a hot vent
    let (rim, rim_l, inner, hot) = if is_hollow(r.th) {
        (p.rock[1], p.rock[3], hex("#0a1a2a"), p.moss[2])
    } else {
        (p.rock[1], p.rock[3], hex("#2a0a06"), hex("#ff8a2a"))
    };
    c.ellipse(fx + 8.0, fy + 10.0, 7.0, 4.5, p.ink);
    c.ellipse(fx + 8.0, fy + 9.5, 6.0, 3.8, rim);
    c.ellipse(fx + 7.0, fy + 8.8, 4.5, 2.4, rim_l);
    c.ellipse(fx + 8.0, fy + 9.2, 3.2, 1.9, inner);
    c.ellipse(fx + 8.0, fy + 9.6, 1.8, 0.9, hot);
    // sulphur crust
    if is_ember(r.th) {
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU + rnd(x, y, 897);
            c.set((fx + 8.0 + a.cos() * 5.0) as i32, (fy + 9.5 + a.sin() * 3.2) as i32, hex("#d8c84a"));
        }
    }
}

fn crystal_cols(th: Theme) -> [Color; 4] {
    match th {
        Theme::Ember | Theme::EmberCave => [hex("#7a1a0a"), hex("#e0501a"), hex("#ffb040"), hex("#fff4c0")],
        Theme::Hollow => [hex("#3a1a6a"), hex("#7a4ac0"), hex("#c8a0ff"), hex("#ffffff")],
        _ => [hex("#2a6aa0"), hex("#3ab0d8"), hex("#8ef0ff"), hex("#ffffff")],
    }
}

/// Cliff-face texture of the new themes (`fy` 0 top .. 1 bottom of the face; `base` = generic shading).
fn face_new(r: &R, gx: i32, gy: i32, fy: f32, base: Color) -> Color {
    let rk = &r.p.rock;
    let (xf, yf) = (gx as f32, gy as f32);
    match r.th {
        Theme::Ember | Theme::EmberCave => {
            // columnar basalt: tall hexagonal columns, lit on the left, with ember seams
            let w = 5;
            let ci = gx.div_euclid(w);
            let u = gx.rem_euclid(w);
            let joff = (hash2(ci, 0, 901) * 13.0) as i32;
            let jr = (gy + joff).rem_euclid(13);
            let mut v = 2.0 + hash2(ci, 1, 902) * 0.9 - fy * 1.3 + (vnoise(xf / 3.0, yf / 6.0, 903) - 0.5) * 0.5;
            if u == 0 {
                v = 0.3;
            } else if u == 1 {
                v += 1.1;
            } else if u == w - 1 {
                v -= 0.8;
            }
            if jr == 0 {
                v = 0.4;
            } else if jr == 1 {
                v += 0.6;
            }
            let mut col = ramp(rk, v, gx, gy);
            // hot seams in a few joints near the foot of the cliff
            let hot = hash2(ci, (gy + joff).div_euclid(13), 904);
            if jr == 0 && hot > 0.93 && u > 0 && fy > 0.45 {
                col = if u == 2 { hex("#ffb040") } else { hex("#d8501a") };
            } else if u == 0 && hot > 0.96 && fy > 0.6 {
                col = hex("#a8301a");
            }
            col
        }
        Theme::Frost | Theme::FrostCave => {
            // glacial ice: bright top, deep blue below, vertical sheen streaks and trapped bubbles
            let (d1, d2, id, vx, _) = vor(xf, yf * 0.25, 6.5, 905);
            let e = (d2 - d1) * 6.5;
            let mut v = 3.1 + idf(id) * 0.7 - fy * 2.2;
            if e < 0.7 {
                v -= 1.3;
            } else if vx < -0.16 {
                v += 0.9;
            } else if vx > 0.18 {
                v -= 0.6;
            }
            let streak = vnoise(xf / 1.7, yf / 14.0, 906);
            if streak > 0.8 {
                v += 0.6;
            }
            let mut col = ramp(rk, v, gx, gy);
            if hash2(gx, gy, 907) > 0.985 && fy > 0.3 {
                col = mix(col, WHITE, 0.6);
            }
            let _ = base;
            col
        }
        _ => {
            // floating rock: dark violet strata with cyan tide-light veins
            let vein = (vnoise(xf / 6.0, yf / 9.0, 908) - 0.5).abs();
            if vein < 0.012 {
                return r.p.moss[2];
            } else if vein < 0.024 {
                return mix(base, r.p.moss[0], 0.7);
            }
            base
        }
    }
}

/// What hangs from the lip of a cliff face in the new themes (icicles, lava drips, light trickles).
fn face_hangings(r: &R, c: &mut Canvas, gx: i32, oy: i32, hv: f32, _cave: bool) {
    let p = &r.p;
    match r.th {
        Theme::Frost | Theme::FrostCave => {
            if hv > 0.45 {
                let len = 2 + ((hv - 0.45) * 22.0) as i32 + rndi(gx, 1, 911, 3);
                let x0 = gx;
                if gx % 2 == 0 {
                    for k in 0..len {
                        let col = if k < 2 { WHITE } else if k == len - 1 { hex("#bfefff") } else { hex("#dff6ff") };
                        c.set(x0, oy + 1 + k, col);
                        if k < len / 2 {
                            c.set(x0 + 1, oy + 1 + k, hex("#8ec8ec"));
                        }
                    }
                }
            }
        }
        Theme::Ember | Theme::EmberCave => {
            if hv > 0.78 && gx % 2 == 0 {
                let len = 2 + ((hv - 0.72) * 30.0) as i32;
                for k in 0..len {
                    c.set(gx, oy + 1 + k, if k == len - 1 { hex("#ffd060") } else if k > len / 2 { hex("#ff7a20") } else { hex("#b8300c") });
                }
            }
        }
        _ => {
            if hv > 0.7 && gx % 2 == 0 {
                let len = 2 + ((hv - 0.7) * 26.0) as i32;
                for k in 0..len {
                    c.set(gx, oy + 1 + k, if k == len - 1 { p.moss[2] } else { p.moss[1] });
                }
            }
        }
    }
}

// ---------------------------------------------------------------- snow & ghost helpers

fn snap(c: &Canvas, x0: i32, y0: i32, w: i32, h: i32) -> Vec<[u8; 4]> {
    let mut v = Vec::with_capacity((w * h) as usize);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            v.push(c.get(x, y));
        }
    }
    v
}

/// Lay snow on the upward-facing pixels of whatever was painted since `before` was taken.
fn snow_on_changes(c: &mut Canvas, before: &[[u8; 4]], x0: i32, y0: i32, w: i32, h: i32, depth: i32, rime: bool) {
    let changed = |c: &Canvas, x: i32, y: i32| -> bool {
        if x < x0 || y < y0 || x >= x0 + w || y >= y0 + h {
            return false;
        }
        let a = c.get(x, y);
        a[3] > 3 && a != before[((y - y0) * w + (x - x0)) as usize]
    };
    let (snow, snow_d, snow_s) = if rime { (hex("#e4f4ff"), hex("#a8cce8"), hex("#c8e4f8")) } else { (hex("#ffffff"), hex("#b8c8e8"), hex("#e2eaf8")) };
    let mut marks = vec![];
    for x in x0..x0 + w {
        for y in y0..y0 + h {
            if changed(c, x, y) && !changed(c, x, y - 1) {
                // thickness varies a little along the top, thinner on steep sides
                let flat = changed(c, x - 1, y) || changed(c, x + 1, y);
                let d = if flat { depth - if hash2(x, y, 920) < 0.3 { 1 } else { 0 } } else { 1 };
                for k in 0..d {
                    if changed(c, x, y + k) {
                        let col = if k == 0 { snow } else if !changed(c, x + 1, y + k) { snow_d } else { snow_s };
                        marks.push((x, y + k, col));
                    }
                }
            }
        }
    }
    for (x, y, col) in marks {
        c.set(x, y, col);
    }
}

/// Same, for a free-standing sprite (topmost opaque pixels get snow).
fn snow_cap_sprite(c: &mut Canvas, depth: i32, rime: bool) {
    let before = vec![[0u8; 4]; c.w * c.h];
    let (w, h) = (c.w as i32, c.h as i32);
    snow_on_changes(c, &before, 0, 0, w, h, depth, rime);
}

/// Hollow: buildings are ghostly echoes of other ages: desaturated, lavender, faintly scanned.
fn ghost_grade(c: &mut Canvas, x0: i32, y0: i32, w: i32, h: i32) {
    let dark = hex("#1e1a40");
    let light = hex("#dcdcff");
    for y in y0.max(0)..(y0 + h).min(c.h as i32) {
        for x in x0.max(0)..(x0 + w).min(c.w as i32) {
            let i = y as usize * c.w + x as usize;
            let p = c.px[i];
            if p[3] <= 3 {
                continue;
            }
            let col = Color::from_rgba(p[0], p[1], p[2], 255);
            let lum = col.r * 0.3 + col.g * 0.59 + col.b * 0.11;
            let mut t = mix(dark, light, lum.powf(0.85));
            // warm lights become cyan tide-light
            if col.r > 0.85 && col.g > 0.6 && col.b < 0.6 {
                t = mix(hex("#7af4f0"), WHITE, (lum - 0.7).max(0.0));
            }
            let mut out = mix(col, t, 0.8);
            if y.rem_euclid(3) == 0 {
                out = mix(out, hex("#8af0ff"), 0.08);
            }
            c.px[i] = [(out.r * 255.0) as u8, (out.g * 255.0) as u8, (out.b * 255.0) as u8, 255];
        }
    }
}

// ---------------------------------------------------------------- houses of the new ages

fn draw_house_wall_new(r: &R, c: &mut Canvas, x: i32, y: i32, ch: char) {
    let g = r.g;
    let p = &r.p;
    let ox = x * 16;
    let oy = y * 16;
    let left_end = !is_hwall(g.at(x - 1, y));
    let right_end = !is_hwall(g.at(x + 1, y));
    let top = !is_hwall(g.at(x, y - 1));
    let bottom = !is_hwall(g.at(x, y + 1));
    let beam = c4(["#1a100c", "#2e1e16", "#4a3022", "#664632"]);
    if is_ember(r.th) {
        // rough basalt rubble masonry with pale quoins
        let s = p.stone;
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let (d1, d2, id, vx, vy) = vor(gx as f32, gy as f32 * 1.35, 4.6, 931);
                let e = (d2 - d1) * 4.6;
                let mut v = 1.9 + idf(id) * 1.2;
                if e < 0.55 {
                    v = 0.0;
                } else if e < 1.3 && vx + vy < -0.05 {
                    v += 0.9;
                } else if e < 1.3 && vx + vy > 0.1 {
                    v -= 0.7;
                }
                let _ = d1;
                let mut col = ramp(&s, v, gx, gy);
                if e < 0.55 {
                    col = hex("#120c0c");
                }
                c.set(gx, gy, col);
            }
        }
        for (end, ex) in [(left_end, ox), (right_end, ox + 11)] {
            if end {
                for k in 0..4 {
                    let by = oy + k * 4;
                    let bw = if (k + y) % 2 == 0 { 5 } else { 3 };
                    let bx = if ex == ox { ex } else { ox + 16 - bw };
                    c.rect(bx, by, bw, 4, s[3]);
                    c.rect(bx, by, bw, 1, s[4]);
                    c.rect(bx, by + 3, bw, 1, s[1]);
                }
            }
        }
        if top {
            c.rect(ox, oy, 16, 3, beam[1]);
            c.rect(ox, oy, 16, 1, beam[2]);
            c.rect(ox, oy + 2, 16, 1, beam[0]);
            for xx in 0..16 {
                for yy in 3..5 {
                    let cc = getc(c, ox + xx, oy + yy);
                    if yy < 4 || bayer(ox + xx, oy + yy) < 0.5 {
                        c.set(ox + xx, oy + yy, shade(cc, 0.7));
                    }
                }
            }
        }
        if bottom {
            for yy in 12..16 {
                for xx in 0..16 {
                    let (gx, gy) = (ox + xx, oy + yy);
                    let bx = (gx + if yy < 14 { 0 } else { 4 }).rem_euclid(8);
                    let v = if bx == 0 || yy == 15 { 0.2 } else if yy == 12 { 2.8 } else { 1.3 + rnd((gx + if yy < 14 { 0 } else { 4 }) / 8, yy / 2, 932) * 0.8 };
                    c.set(gx, gy, ramp(&p.rock, v + 0.6, gx, gy));
                }
            }
        }
        if ch == 'n' {
            // forge window: glowing opening behind iron bars under a stone lintel
            c.rect(ox + 3, oy + 3, 10, 10, hex("#0c0808"));
            for yy in 0..8 {
                for xx in 0..8 {
                    let t = yy as f32 / 7.0;
                    let col = ramp(&lava_ramp()[2..], 0.4 + t * 2.8 - ((xx as f32 - 3.5).abs() / 4.0), ox + 4 + xx, oy + 4 + yy);
                    c.set(ox + 4 + xx, oy + 4 + yy, col);
                }
            }
            for bx in [6, 9] {
                c.rect(ox + bx, oy + 4, 1, 8, hex("#1a1414"));
            }
            c.rect(ox + 2, oy + 2, 12, 2, s[3]);
            c.rect(ox + 2, oy + 2, 12, 1, s[4]);
            c.rect(ox + 2, oy + 12, 12, 2, s[2]);
            c.rect(ox + 2, oy + 12, 12, 1, s[4]);
        }
        if ch == 'D' {
            draw_door(r, c, x, y, true);
            // warm light under the door
            c.rect(ox + 3, oy + 15, 10, 1, hex("#ff9a3a"));
        }
        return;
    }
    // ---- Frost: ice-block walls framed by old ship timbers
    let ir = ice_ramp(r.th);
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let row = gy.div_euclid(5);
            let ry = gy.rem_euclid(5);
            let off = if row % 2 == 0 { 0 } else { 5 };
            let bxi = (gx + off).div_euclid(10);
            let bx = (gx + off).rem_euclid(10);
            let mut v = 2.5 + rnd(bxi, row, 933) * 0.7 + (vnoise(gx as f32 / 5.0, gy as f32 / 5.0, 934) - 0.5) * 0.6;
            if ry == 0 || bx == 0 {
                v = 4.0;
            } else if ry == 4 || bx == 9 {
                v = 1.0;
            } else if (gx + gy * 2).rem_euclid(9) == 0 && ry == 2 {
                v += 0.9;
            }
            c.set(gx, gy, ramp(&ir, v, gx, gy));
        }
    }
    let tb = p.trunk;
    for (end, ex) in [(left_end, ox), (right_end, ox + 12)] {
        if end {
            c.rect(ex, oy, 4, 16, tb[2]);
            c.rect(ex, oy, 1, 16, tb[3]);
            c.rect(ex + 3, oy, 1, 16, tb[0]);
            for k in [3, 10] {
                c.rect(ex, oy + k, 4, 1, tb[1]);
                c.set(ex + 1, oy + k, hex("#8a8aa0"));
            }
            // frost creeping up the post
            for yy in 10..16 {
                if hash2(ex, yy, 935) < 0.5 {
                    c.set(ex + 1 + (yy % 2), oy + yy, hex("#dcecf8"));
                }
            }
        }
    }
    if top {
        c.rect(ox, oy, 16, 3, tb[1]);
        c.rect(ox, oy, 16, 1, tb[2]);
        c.rect(ox, oy + 2, 16, 1, tb[0]);
        for xx in 0..16 {
            for yy in 3..5 {
                let cc = getc(c, ox + xx, oy + yy);
                if yy < 4 || bayer(ox + xx, oy + yy) < 0.5 {
                    c.set(ox + xx, oy + yy, shade(cc, 0.75));
                }
            }
        }
    }
    if ch == 'n' {
        // warm lit window, frosted corners, snow on the sill
        c.rect(ox + 2, oy + 3, 12, 10, tb[1]);
        c.rect(ox + 2, oy + 3, 12, 1, tb[3]);
        let warm = c4(["#a8501a", "#e8902a", "#ffc860", "#fff0b0"]);
        for yy in 0..8 {
            for xx in 0..10 {
                let d = ((xx as f32 - 4.5).powi(2) * 0.6 + (yy as f32 - 4.5).powi(2)).sqrt();
                let mut col = ramp(&warm, 3.3 - d * 0.55, ox + 3 + xx, oy + 4 + yy);
                let corner = (xx + yy) < 2 || (9 - xx + yy) < 2 || (xx + 7 - yy) < 2 || (9 - xx + 7 - yy) < 2;
                if corner {
                    col = hex("#e4f4ff");
                }
                c.set(ox + 3 + xx, oy + 4 + yy, col);
            }
        }
        c.rect(ox + 7, oy + 4, 2, 8, tb[1]);
        c.rect(ox + 3, oy + 7, 10, 1, tb[1]);
        c.rect(ox + 1, oy + 12, 14, 2, tb[2]);
        c.rect(ox + 1, oy + 11, 14, 1, WHITE);
        c.rect(ox + 2, oy + 12, 12, 1, hex("#dce8f8"));
    }
    if ch == 'D' {
        draw_door(r, c, x, y, false);
        for xx in 3..13 {
            let dx = xx as f32 - 7.5;
            let ay = (4.0 - (16.0 - dx * dx).max(0.0).sqrt() * 0.9).round() as i32;
            c.set(ox + xx, oy + ay.max(0), WHITE);
        }
    }
    if bottom {
        // snow banked against the foot of the wall
        for xx in 0..16 {
            let gx = ox + xx;
            let hgt = 2 + (vnoise(gx as f32 / 4.0, y as f32, 936) * 3.5) as i32 - if ch == 'D' && (3..13).contains(&xx) { 2 } else { 0 };
            for k in 0..hgt.max(0) {
                let col = if k == hgt - 1 { WHITE } else if k == 0 { hex("#b8c8e8") } else { hex("#e2eaf8") };
                c.set(gx, oy + 15 - k, col);
            }
        }
    }
}

/// Frost roof: a thick blanket of snow with the roof edge and icicles showing at the eaves.
fn draw_snow_roof(r: &R, c: &mut Canvas, x: i32, y: i32, ch: char, (l, rr, t, b): (i32, i32, i32, i32)) {
    let g = r.g;
    let ox = x * 16;
    let oy = y * 16;
    let (x0, y0, x1, y1) = (l * 16, t * 16, rr * 16 + 16, b * 16 + 16);
    let rh = (y1 - y0) as f32;
    let rw = (x1 - x0) as f32;
    let hip = (rh * 0.55).min(rw * 0.3);
    let snow = c5(["#5a6ca0", "#8ea2d0", "#c0d0ee", "#e6eefa", "#ffffff"]);
    let edge = if ch == 'R' { c5(["#2a1410", "#4a2218", "#6e3424", "#8e4a34", "#aa6448"]) } else { c5(["#141a2c", "#222c44", "#344260", "#4c5e7e", "#6a7c9a"]) };
    let frozen_in = g.at(x, b + 1) == '$' || g.at(x, b + 1) == '~' || g.at(x, b + 1) == '_' || g.at(x, b + 1) == '.';
    for yy in 0..16 {
        for xx in 0..16 {
            let (gx, gy) = (ox + xx, oy + yy);
            let lx = (gx - x0) as f32;
            let ly = (gy - y0) as f32;
            let tv = ly / rh;
            let in_left = lx < hip * (1.0 - tv) + 0.5;
            let in_right = (rw - lx) < hip * (1.0 - tv) + 0.5;
            let mut v = 3.2 - tv * 0.7 + (vnoise(gx as f32 / 6.0, gy as f32 / 4.0, 941) - 0.5) * 0.7;
            // soft sagging bands where the snow sits on the slates
            if ((gy - y0) as f32 + vnoise(gx as f32 / 5.0, 1.0, 942) * 2.0).rem_euclid(7.0) < 1.0 {
                v -= 0.5;
            }
            if in_left {
                v += 0.6;
            } else if in_right {
                v -= 1.3;
                if (rw - lx) >= hip * (1.0 - tv) - 0.5 {
                    v = 0.4;
                }
            }
            c.set(gx, gy, ramp(&snow, v, gx, gy));
        }
    }
    if y == t {
        c.rect(ox, oy, 16, 1, snow[1]);
        c.rect(ox, oy + 1, 16, 1, snow[4]);
    }
    if y == b {
        // rounded overhang, roof edge, icicles (into the wall below)
        for xx in 0..16 {
            let gx = ox + xx;
            let bump = (vnoise(gx as f32 / 3.0, y as f32, 943) * 2.5) as i32;
            for k in 0..3 {
                c.set(gx, oy + 10 + bump + k, if k == 2 { snow[2] } else { snow[3] });
            }
            c.set(gx, oy + 13 + bump, snow[1]);
            for k in (14 + bump)..16 {
                c.set(gx, oy + k, if k == 15 { edge[0] } else { edge[2] });
            }
            if !frozen_in && gx % 2 == 1 {
                let len = rndi(gx, y, 944, 6) - 1;
                for k in 0..len {
                    c.set(gx, oy + 16 + k, if k == len - 1 { hex("#a8d8f0") } else { hex("#e4f6ff") });
                }
            }
        }
        if frozen_in {
            // roof frozen into the sea ice: drifted snow and a dark rime line
            for xx in 0..16 {
                c.set(ox + xx, oy + 15, hex("#8ec0e0"));
            }
        }
    }
    if x == l {
        for yy in 0..16 {
            c.set(ox, oy + yy, snow[0]);
        }
    }
    if x == rr {
        for yy in 0..16 {
            c.set(ox + 15, oy + yy, edge[0]);
        }
    }
    let same = |n: char| n == ch;
    if same(g.at(x, y - 1)) && !same(g.at(x, y - 2)) && same(g.at(x - 1, y)) && !same(g.at(x - 2, y)) {
        let cx = ox + 8;
        let s = &r.p.stone;
        c.rect(cx - 1, oy - 7, 8, 12, r.p.ink);
        for yy in 0..10 {
            for xx in 0..6 {
                let v = if xx == 0 { 3.5 } else if xx >= 4 { 1.0 } else { 2.3 } - if (yy % 3) == 2 { 0.8 } else { 0.0 };
                c.set(cx + xx, oy - 6 + yy, ramp(s, v, cx + xx, oy - 6 + yy));
            }
        }
        c.rect(cx - 1, oy - 8, 8, 2, WHITE);
        c.rect(cx - 1, oy - 6, 8, 1, snow[2]);
        c.rect(cx, oy + 4, 6, 1, snow[4]);
    }
}

/// Interior walls (B) in the forge / frozen-city ages.
fn draw_inner_b_new(r: &R, c: &mut Canvas, x: i32, y: i32, kind: i32, floorish: &dyn Fn(char) -> bool) {
    let g = r.g;
    let p = &r.p;
    let ox = x * 16;
    let oy = y * 16;
    let ember = is_ember(r.th);
    if kind == 0 {
        let tr = if ember { c4(["#0e0a0c", "#1a1416", "#2a2022", "#3a2e2c"]) } else { c4(["#1a1420", "#2a2230", "#3a3242", "#4c4456"]) };
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let v = 1.0 + (vnoise(gx as f32 / 8.0, gy as f32 * 0.8, 951) - 0.5) * 0.8;
                c.set(gx, gy, ramp(&tr, v, gx, gy));
            }
        }
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            if !floorish(g.at(x + dx, y + dy)) {
                continue;
            }
            for i in 0..16 {
                let (a, b) = match (dx, dy) {
                    (0, 1) => ((ox + i, oy + 15), (ox + i, oy + 14)),
                    (1, 0) => ((ox + 15, oy + i), (ox + 14, oy + i)),
                    (-1, 0) => ((ox, oy + i), (ox + 1, oy + i)),
                    _ => ((ox + i, oy), (ox + i, oy + 1)),
                };
                c.set(a.0, a.1, tr[0]);
                c.set(b.0, b.1, tr[3]);
            }
        }
        return;
    }
    if ember {
        // soot-dark ashlar with the warm flicker of the forge
        let s = p.stone;
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let row = gy.div_euclid(6);
                let ry = gy.rem_euclid(6);
                let off = if row % 2 == 0 { 0 } else { 6 };
                let bx = (gx + off).rem_euclid(12);
                let mut v = 1.8 + rnd((gx + off).div_euclid(12), row, 952) * 0.9 + (vnoise(gx as f32 / 4.0, gy as f32 / 4.0, 953) - 0.5) * 0.5;
                if ry == 0 || bx == 0 {
                    v += 1.0;
                }
                if ry == 5 || bx == 11 {
                    v = 0.2;
                }
                let col = mix(ramp(&s, v, gx, gy), hex("#ff7a2a"), ((yy as f32) / 16.0) * 0.12);
                c.set(gx, gy, col);
            }
        }
        if kind == 2 && rnd(x, y, 954) < 0.3 {
            // wall sconce
            c.rect(ox + 7, oy + 6, 2, 5, hex("#2a2026"));
            c.rect(ox + 6, oy + 10, 4, 1, hex("#3a3036"));
            c.rect(ox + 7, oy + 4, 2, 2, hex("#ffb040"));
            c.set(ox + 7, oy + 3, hex("#fff0a0"));
        }
    } else {
        // vertical ship-timber planks, frost in the seams
        let w = wood_ramp();
        for yy in 0..16 {
            for xx in 0..16 {
                let (gx, gy) = (ox + xx, oy + yy);
                let pl = gx.div_euclid(5);
                let px = gx.rem_euclid(5);
                let mut v = 1.6 + rnd(pl, 0, 955) * 1.2 + (vnoise(gx as f32 * 2.0, gy as f32 / 9.0, 956) - 0.5) * 0.6;
                if px == 0 {
                    v = 0.2;
                } else if px == 1 {
                    v += 0.8;
                }
                let mut col = ramp(&w, v, gx, gy);
                col = mix(col, hex("#5a6a8a"), 0.25);
                if px == 0 && hash2(gx, gy, 957) < 0.35 {
                    col = hex("#c8dcf0");
                }
                c.set(gx, gy, col);
            }
        }
    }
    if kind == 2 {
        c.rect(ox, oy, 16, 2, if ember { hex("#1a1416") } else { hex("#3a2a20") });
        c.rect(ox, oy + 2, 16, 1, p.ink);
    } else {
        let s = if ember { p.rock } else { p.stone };
        c.rect(ox, oy + 12, 16, 4, s[2]);
        c.rect(ox, oy + 12, 16, 1, s[4]);
        c.rect(ox, oy + 15, 16, 1, s[0]);
    }
}

// ---------------------------------------------------------------- machines & forges ('6')

fn draw_machine(r: &R, c: &mut Canvas, x: i32, y: i32) {
    let g = r.g;
    let ox = x * 16;
    let oy = y * 16;
    let k = r.p.ink;
    let up = g.at(x, y - 1) == '6';
    let down = g.at(x, y + 1) == '6';
    let left = g.at(x - 1, y) == '6';
    let right = g.at(x + 1, y) == '6';
    let h = rnd(x, y, 961);
    if is_ember(r.th) {
        // forge block of dressed basalt: either a coal hearth or an anvil on a stone
        let s = c5(["#120c0e", "#261a1c", "#3e2c2a", "#5e4440", "#86665a"]);
        let top = if up { oy } else { oy + 3 };
        c.rect(ox, top - 1, 16, oy + 16 - top + 1, k);
        for yy in top..oy + 16 {
            for xx in 0..16 {
                let gx = ox + xx;
                let row = (yy - top).div_euclid(5);
                let bx = (gx + row * 4).rem_euclid(8);
                let mut v = 1.9 + rnd((gx + row * 4) / 8, row, 962) * 0.8 - (xx as f32 / 16.0) * 0.6;
                if bx == 0 || (yy - top).rem_euclid(5) == 4 {
                    v = 0.3;
                }
                c.set(gx, yy, ramp(&s, v, gx, yy));
            }
        }
        if !left {
            c.rect(ox, top, 1, oy + 16 - top, k);
        }
        if !right {
            c.rect(ox + 15, top, 1, oy + 16 - top, k);
        }
        if !up {
            let hearth = h < 0.55;
            // top surface
            c.rect(ox, oy - 3, 16, 6, k);
            c.rect(ox + if left { 0 } else { 1 }, oy - 2, 16 - if left { 0 } else { 1 } - if right { 0 } else { 1 }, 5, s[3]);
            c.rect(ox, oy - 2, 16, 1, s[4]);
            if hearth {
                // glowing coal bed
                for yy in -1..3 {
                    for xx in 2..14 {
                        let hh = hash2(ox + xx, oy + yy, 963);
                        let col = if hh > 0.75 { hex("#fff0a0") } else if hh > 0.45 { hex("#ffa030") } else if hh > 0.2 { hex("#d8501a") } else { hex("#3a1410") };
                        c.set(ox + xx, oy + yy, col);
                    }
                }
                // fire mouth on the front
                c.ellipse(ox as f32 + 8.0, oy as f32 + 11.0, 4.5, 4.0, k);
                for yy in 8..15 {
                    for xx in 4..12 {
                        let dx = (xx as f32 + 0.5 - 8.0) / 3.6;
                        let dy = (yy as f32 + 0.5 - 11.5) / 3.4;
                        if dx * dx + dy * dy <= 1.0 {
                            c.set(ox + xx, oy + yy, ramp(&lava_ramp(), 5.0 - (dx * dx + dy * dy) * 3.5 - (14 - yy) as f32 * 0.15, ox + xx, oy + yy));
                        }
                    }
                }
                c.rect(ox + 3, oy + 14, 10, 1, s[0]);
            } else {
                // anvil
                let iron = c5(["#0e0e14", "#22222c", "#3a3a48", "#5c5c6e", "#9a9aac"]);
                c.rect(ox + 2, oy - 7, 13, 4, k);
                c.rect(ox + 3, oy - 6, 11, 2, iron[2]);
                c.rect(ox + 3, oy - 6, 11, 1, iron[4]);
                c.rect(ox, oy - 6, 3, 2, k);
                c.rect(ox + 1, oy - 6, 2, 1, iron[3]);
                c.rect(ox + 6, oy - 4, 5, 3, k);
                c.rect(ox + 7, oy - 4, 3, 2, iron[1]);
                c.rect(ox + 4, oy - 2, 9, 2, k);
                c.rect(ox + 5, oy - 2, 7, 1, iron[2]);
                // hot billet on the face
                c.rect(ox + 8, oy - 7, 4, 1, hex("#ffb040"));
                c.set(ox + 9, oy - 7, hex("#fff0a0"));
                // hammer leaning on the stone
                c.rect(ox + 12, oy + 5, 1, 8, hex("#6a4a2a"));
                c.rect(ox + 11, oy + 4, 3, 2, iron[2]);
            }
        }
        if !down {
            c.rect(ox, oy + 15, 16, 1, k);
        }
        return;
    }
    // ---- clockwork / steam machinery
    let (iron, brass, light) = match r.th {
        Theme::Hollow => (c5(["#120e24", "#241e42", "#3a3266", "#5a5292", "#8a84c4"]), c5(["#1a3440", "#2a5e6e", "#3e9aa6", "#7ae8ec", "#e0ffff"]), hex("#7af4f0")),
        Theme::Frost | Theme::FrostCave => (c5(["#161a28", "#283044", "#404a62", "#66728c", "#a0aec4"]), c5(["#3e3428", "#6e5c40", "#9e8660", "#c8b48c", "#eaeef4"]), hex("#ffb84a")),
        _ => (c5(["#1a1c26", "#2e3240", "#4a5062", "#6e7688", "#9aa2b4"]), c5(["#4a3010", "#8a5a1a", "#c08a2a", "#e8c050", "#fff0a0"]), hex("#ffb84a")),
    };
    let top = if up { oy } else { oy + 2 };
    c.rect(ox, top - 1, 16, oy + 16 - top + 1, k);
    for yy in top..oy + 16 {
        for xx in 0..16 {
            let gx = ox + xx;
            let mut v = 2.4 - xx as f32 / 16.0 * 1.0 + (vnoise(gx as f32 / 3.0, yy as f32 / 6.0, 964) - 0.5) * 0.4;
            if (yy - top) % 8 == 0 {
                v += 0.8;
            } else if (yy - top) % 8 == 7 {
                v -= 0.9;
            }
            c.set(gx, yy, ramp(&iron, v, gx, yy));
        }
    }
    // rivets
    for yy in [top + 2, oy + 13] {
        for xx in [2, 13] {
            c.set(ox + xx, yy, iron[4]);
            c.set(ox + xx + 1, yy + 1, iron[0]);
        }
    }
    if !left {
        c.rect(ox, top, 1, oy + 16 - top, k);
        c.rect(ox + 1, top, 1, oy + 16 - top, iron[3]);
    }
    if !right {
        c.rect(ox + 15, top, 1, oy + 16 - top, k);
    }
    let fx = ox as f32;
    let fy = oy as f32;
    match (h * 4.0) as i32 {
        0 => {
            // big gear
            let (cx, cy) = (fx + 8.0, fy + 9.0);
            for yy in oy + 2..oy + 16 {
                for xx in ox..ox + 16 {
                    let dx = xx as f32 + 0.5 - cx;
                    let dy = yy as f32 + 0.5 - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = dy.atan2(dx);
                    let tooth = (a * 8.0).sin() > 0.3;
                    let rad = if tooth { 6.4 } else { 5.2 };
                    if d <= rad {
                        let v = if d < 1.6 { 0.5 } else if d < 2.6 { 3.6 } else if (a * 4.0).sin().abs() < 0.25 && d < 4.6 { 1.0 } else { 2.6 - (dx + dy) * 0.12 };
                        c.set(xx, yy, ramp(&brass, v, xx, yy));
                    } else if d <= rad + 1.0 {
                        c.set(xx, yy, k);
                    }
                }
            }
        }
        1 => {
            // pressure gauge with a glowing indicator
            c.circle(fx + 8.0, fy + 8.0, 5.2, k);
            c.circle(fx + 8.0, fy + 8.0, 4.4, brass[2]);
            c.circle(fx + 8.0, fy + 8.0, 3.4, hex("#f0ece0"));
            c.line(ox + 8, oy + 8, ox + 10, oy + 5, hex("#c8301a"));
            c.set(ox + 8, oy + 8, k);
            c.set(ox + 6, oy + 6, WHITE);
            c.rect(ox + 3, oy + 13, 3, 2, light);
            c.rect(ox + 10, oy + 13, 3, 2, shade(light, 0.5));
        }
        2 => {
            // boiler drum with brass bands
            for yy in oy + 2..oy + 16 {
                for xx in ox + 2..ox + 14 {
                    let u = (xx - ox - 2) as f32 / 11.0;
                    let v = 0.8 + (PI * u).sin() * 2.6 - u * 0.8;
                    c.set(xx, yy, ramp(&iron, v, xx, yy));
                }
            }
            for by in [oy + 4, oy + 11] {
                for xx in ox + 2..ox + 14 {
                    let u = (xx - ox - 2) as f32 / 11.0;
                    c.set(xx, by, ramp(&brass, 1.0 + (PI * u).sin() * 2.6, xx, by));
                    c.set(xx, by + 1, brass[0]);
                }
            }
            c.rect(ox + 6, oy + 7, 4, 3, k);
            c.rect(ox + 7, oy + 8, 2, 1, light);
        }
        _ => {
            // pipe bundle with a valve wheel
            for (i, px) in [2, 6, 10].iter().enumerate() {
                c.rect(ox + px, top, 3, oy + 16 - top, k);
                c.rect(ox + px, top, 1, oy + 16 - top, brass[3 - i % 2]);
                c.rect(ox + px + 1, top, 1, oy + 16 - top, brass[2]);
                c.rect(ox + px, oy + 6 + i as i32 * 2, 3, 1, iron[4]);
            }
            c.circle(fx + 12.0, fy + 9.0, 3.2, k);
            c.circle(fx + 12.0, fy + 9.0, 2.3, hex("#a8302a"));
            c.circle(fx + 12.0, fy + 9.0, 1.2, k);
            c.set(ox + 11, oy + 7, hex("#e86a5a"));
        }
    }
    if !up {
        // top plate in 3/4 view with a stack of pipes
        c.rect(ox, oy - 4, 16, 6, k);
        for yy in oy - 3..oy + 2 {
            for xx in ox + 1..ox + 15 {
                let v = 3.0 + if yy == oy - 3 { 1.0 } else { 0.0 } - (xx - ox) as f32 * 0.06;
                c.set(xx, yy, ramp(&iron, v, xx, yy));
            }
        }
        if left {
            c.rect(ox, oy - 3, 1, 5, iron[3]);
        }
        if right {
            c.rect(ox + 15, oy - 3, 1, 5, iron[3]);
        }
        if rnd(x, y, 965) < 0.5 {
            // short chimney stack
            c.rect(ox + 9, oy - 9, 5, 7, k);
            c.rect(ox + 10, oy - 9, 3, 6, brass[2]);
            c.rect(ox + 10, oy - 9, 1, 6, brass[3]);
            c.rect(ox + 9, oy - 10, 5, 2, brass[1]);
        } else {
            c.rect(ox + 3, oy - 6, 3, 3, k);
            c.rect(ox + 4, oy - 6, 1, 3, brass[3]);
            c.rect(ox + 2, oy - 7, 5, 1, brass[2]);
        }
    }
    if is_frost(r.th) {
        // rime and icicles
        for xx in ox + 1..ox + 15 {
            if hash2(xx, y, 966) < 0.45 {
                let len = 1 + rndi(xx, y, 967, 3);
                for kk in 0..len {
                    c.set(xx, oy + 2 + kk, if kk == len - 1 { hex("#a8d8f0") } else { hex("#e4f6ff") });
                }
            }
        }
        for yy in top..oy + 16 {
            for xx in ox..ox + 16 {
                if vnoise(xx as f32 / 2.5, yy as f32 / 2.5, 968) > 0.74 && c.get(xx, yy)[3] > 3 {
                    let cc = getc(c, xx, yy);
                    c.set(xx, yy, mix(cc, hex("#dcecfa"), 0.65));
                }
            }
        }
    }
    if !down {
        c.rect(ox, oy + 15, 16, 1, k);
    }
}

// ---------------------------------------------------------------- trees of the new ages

/// Thick tapered limb, lit from the left; returns nothing, paints into `c`.
fn limb(c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, w0: f32, w1: f32, tr: &[Color; 4]) {
    let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt().max(1.0);
    let steps = (len * 2.0) as i32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let cx = x0 + (x1 - x0) * t;
        let cy = y0 + (y1 - y0) * t;
        let w = w0 + (w1 - w0) * t;
        let hw = (w / 2.0).max(0.5);
        for xx in (cx - hw).round() as i32..=(cx + hw - 0.01).round() as i32 {
            let u = (xx as f32 + 0.5 - (cx - hw)) / (hw * 2.0);
            let mut v = 2.8 - u * 2.6;
            if (xx * 5 + cy as i32 / 2) % 7 == 0 {
                v -= 0.8;
            }
            c.set(xx, cy.round() as i32, ramp(tr, v, xx, cy.round() as i32));
        }
    }
}

fn dead_branches(c: &mut Canvas, x: f32, y: f32, ang: f32, len: f32, w: f32, depth: i32, seed: u32, tr: &[Color; 4]) {
    let x1 = x + ang.cos() * len;
    let y1 = y + ang.sin() * len;
    limb(c, x, y, x1, y1, w, (w * 0.6).max(1.0), tr);
    if depth > 0 {
        let n = 2;
        for i in 0..n {
            let h = hash2(seed as i32, i, 971);
            let da = (if i == 0 { -1.0 } else { 1.0 }) * (0.35 + h * 0.45);
            dead_branches(c, x1, y1, ang + da, len * (0.55 + h * 0.2), (w * 0.6).max(1.0), depth - 1, seed * 3 + i as u32 + 1, tr);
        }
    }
}

fn tree_new(ch: char, theme: Theme, variant: u32) -> Canvas {
    let p = pal(theme);
    let v = variant as i32;
    let j = |k: i32, amp: f32| (hash2(v, k, 975 + ch as u32) - 0.5) * 2.0 * amp;
    match theme {
        Theme::Ember | Theme::EmberCave => {
            let tr = c4(["#060404", "#16100e", "#2a1e1a", "#44322a"]);
            if ch == 'P' {
                // burnt pine snag: straight trunk, drooping charred stubs
                let mut c = Canvas::new(24, 44);
                limb(&mut c, 12.0, 43.0, 12.0 + j(1, 1.0), 4.0, 4.0, 1.5, &tr);
                for i in 0..6 {
                    let yy = 10.0 + i as f32 * 5.0;
                    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                    let l = 3.0 + i as f32 * 0.9;
                    limb(&mut c, 12.0, yy, 12.0 + side * l, yy + 2.5, 1.6, 1.0, &tr);
                }
                c.outline(p.ink);
                for i in 0..3 {
                    c.set(12, 18 + i * 8, hex("#ff7a26"));
                }
                return c;
            }
            let mut c = Canvas::new(36, 46);
            let hardy = ch == 'T' && variant == 2;
            let trunk_h = if ch == 'K' { 22.0 } else { 26.0 };
            // roots
            for (dx, l) in [(-1.0, 6.0), (1.0, 5.0)] {
                limb(&mut c, 18.0, 43.0, 18.0 + dx * l, 45.0, 3.0, 1.5, &tr);
            }
            let top_y = 45.0 - trunk_h;
            limb(&mut c, 18.0, 45.0, 18.0 + j(1, 2.0), top_y, 7.0, 3.5, &tr);
            if ch == 'K' {
                // broken snag with two crooked arms and a smouldering hollow
                dead_branches(&mut c, 18.0, top_y + 4.0, -PI / 2.0 - 0.7, 8.0, 2.5, 1, 40 + variant, &tr);
                dead_branches(&mut c, 18.0, top_y + 8.0, -PI / 2.0 + 0.8, 7.0, 2.2, 1, 50 + variant, &tr);
                c.rect(16, (top_y as i32) - 1, 5, 2, tr[0]);
                c.outline(p.ink);
                c.ellipse(18.0, 36.0, 1.6, 2.6, hex("#3a0e08"));
                c.rect(17, 37, 2, 2, hex("#ff8a2a"));
                c.set(17, 37, hex("#ffe070"));
            } else {
                dead_branches(&mut c, 18.0 + j(1, 2.0), top_y + 1.0, -PI / 2.0 + j(2, 0.2), 8.0, 3.5, 2, 10 + variant * 7, &tr);
                dead_branches(&mut c, 18.0, top_y + 7.0, -PI / 2.0 - 0.85 + j(3, 0.2), 11.0, 3.2, 2, 20 + variant * 7, &tr);
                dead_branches(&mut c, 18.0, top_y + 10.0, -PI / 2.0 + 0.9 + j(4, 0.2), 11.0, 3.2, 2, 30 + variant * 7, &tr);
                dead_branches(&mut c, 18.0, top_y + 15.0, -PI / 2.0 - 1.3, 7.0, 2.2, 1, 60 + variant * 7, &tr);
                if hardy {
                    let mut cl = vec![(10.0, 13.0, 5.5), (25.0, 11.0, 6.0), (17.0, 6.0, 6.0), (20.0, 15.0, 5.0)];
                    canopy(&mut c, &mut cl, &tint_leaf(p.leaf, 0), 300 + variant);
                }
                c.outline(p.ink);
                // ember cracks glowing in the bark
                for i in 0..4 {
                    let yy = 30 + i * 3 + (hash2(v, i, 976) * 2.0) as i32;
                    let xx = 17 + (hash2(i, v, 977) * 3.0) as i32;
                    c.set(xx, yy, hex("#e0501a"));
                    if i % 2 == 0 {
                        c.set(xx, yy + 1, hex("#ffb040"));
                    }
                }
            }
            c
        }
        Theme::Frost | Theme::FrostCave => {
            // snow-laden conifer
            let (w, hgt, tiers, spread): (i32, i32, i32, f32) = match ch {
                'K' => (28, 48, 6, 1.6),
                'P' => (26, 44, 5, 2.0),
                _ => (36, 48, 5, 2.9),
            };
            let mut c = Canvas::new(w as usize, hgt as usize);
            let cx = w / 2;
            let tr = p.trunk;
            trunk(&mut c, cx, hgt - 12, hgt - 1, 4, &tr, true);
            let leaf = tint_leaf(p.leaf, variant);
            let snow = c4(["#8ea2d0", "#c0d0ee", "#e6eefa", "#ffffff"]);
            let step = (hgt - 14) / tiers;
            for tier in 0..tiers {
                let ty = 1 + tier * step + j(tier, 0.6) as i32;
                let hw = 3.5 + tier as f32 * spread + if ch == 'T' { j(10 + tier, 0.8) } else { 0.0 };
                let th = step + 5;
                for yy in 0..th {
                    let t = (yy as f32 + 1.0) / th as f32;
                    let wdt = hw * t;
                    for xx in (-wdt.ceil() as i32)..=(wdt.ceil() as i32) {
                        let fx = xx as f32;
                        if fx.abs() > wdt {
                            continue;
                        }
                        let jag = ((xx + 40) % 3) as f32;
                        if yy >= th - 3 && yy as f32 > th as f32 - 2.0 - jag * 0.7 + (fx.abs() / hw) * 1.5 - 1.0 {
                            continue;
                        }
                        let rel = fx / hw;
                        let mut vv = 2.2 - rel * 1.6 - t * 0.5;
                        if ((xx - yy * 2).rem_euclid(5)) == 0 {
                            vv -= 0.8;
                        }
                        let (px, py) = (cx + xx, ty + yy);
                        let mut col = ramp(&leaf, vv, px, py);
                        // snow on the upper side of every bough
                        let edge = wdt - fx.abs();
                        let band = 1.3 + vnoise(px as f32 / 2.0, py as f32 / 2.0, 978 + variant) * 2.2 + if rel < 0.0 { 0.8 } else { 0.0 };
                        let lump = (yy as f32) < th as f32 * 0.55 && vnoise(px as f32 / 3.0, py as f32 / 2.0, 979 + variant) > 0.6;
                        if edge < band || yy < 2 || lump {
                            let sv = 2.6 - rel * 1.2 - if edge > band - 0.8 && !lump { 0.8 } else { 0.0 };
                            col = ramp(&snow, sv, px, py);
                        }
                        c.set(px, py, col);
                    }
                }
            }
            c.outline(shade(leaf[0], 0.7));
            // snow mound at the foot
            c.ellipse(cx as f32, hgt as f32 - 1.5, 6.0, 2.0, snow[2]);
            c.ellipse(cx as f32 - 1.0, hgt as f32 - 2.0, 4.0, 1.2, snow[3]);
            c
        }
        _ => {
            // Hollow: pale crystal tree
            let (w, hgt): (i32, i32) = if ch == 'P' { (26, 42) } else { (36, 46) };
            let mut c = Canvas::new(w as usize, hgt as usize);
            let cx = (w / 2) as f32;
            let tr = p.trunk;
            let shard = |c: &mut Canvas, x: f32, y: f32, ang: f32, len: f32, wd: f32, rp: &[Color; 5]| {
                let (dx, dy) = (ang.cos(), ang.sin());
                let (nx, ny) = (-dy, dx);
                let steps = (len * 2.0) as i32;
                for s in 0..=steps {
                    let t = s as f32 / steps as f32;
                    let ww = wd * if t > 0.7 { (1.0 - t) / 0.3 } else { 1.0 };
                    let k = (ww * 2.0).ceil() as i32;
                    for o in -k..=k {
                        let of = o as f32 * 0.5;
                        if of.abs() > ww {
                            continue;
                        }
                        let px = (x + dx * len * t + nx * of).round() as i32;
                        let py = (y + dy * len * t + ny * of).round() as i32;
                        let vv = if of.abs() > ww - 0.5 { 0 } else if of * (nx - ny).signum() < 0.0 { 3 } else { 2 };
                        c.set(px, py, rp[vv]);
                    }
                    if t > 0.15 && t < 0.7 {
                        c.set((x + dx * len * t).round() as i32, (y + dy * len * t).round() as i32, rp[4]);
                    }
                }
            };
            let pale = tint_leaf(p.leaf, 0);
            let vio = c5(["#3a2470", "#6a4aa8", "#a488dc", "#dcc8ff", "#ffffff"]);
            let cyan = c5(["#1a4a5a", "#2a8a9a", "#5ad0d8", "#b0fff8", "#ffffff"]);
            if ch == 'K' || ch == 'P' {
                // tall crystal spire with satellites
                let base = hgt as f32 - 2.0;
                shard(&mut c, cx, base, -PI / 2.0 + j(1, 0.08), base - 2.0, 4.0, &pale);
                shard(&mut c, cx - 3.0, base, -PI / 2.0 - 0.45, base * 0.5, 2.6, &vio);
                shard(&mut c, cx + 3.0, base, -PI / 2.0 + 0.4, base * 0.55, 2.6, &cyan);
                shard(&mut c, cx + 1.0, base, -PI / 2.0 + 0.9, base * 0.25, 1.8, &pale);
                c.outline(p.ink);
                return c;
            }
            // glassy trunk with branches ending in crystal clusters
            limb(&mut c, cx, 45.0, cx + j(1, 1.5), 22.0, 5.0, 3.0, &tr);
            let tips = [(-0.95, 12.0), (-0.35, 15.0), (0.3, 14.0), (0.9, 12.0)];
            let mut ends = vec![];
            for (i, (a, l)) in tips.iter().enumerate() {
                let ang = -PI / 2.0 + a + j(2 + i as i32, 0.1);
                let (sx, sy) = (cx, 26.0 - i as f32 % 2.0 * 3.0);
                let ex = sx + ang.cos() * l;
                let ey = sy + ang.sin() * l;
                limb(&mut c, sx, sy, ex, ey, 2.4, 1.2, &tr);
                ends.push((ex, ey, ang));
            }
            for (i, (ex, ey, ang)) in ends.iter().enumerate() {
                let rp = match (i + variant as usize) % 3 {
                    0 => &pale,
                    1 => &vio,
                    _ => &cyan,
                };
                shard(&mut c, *ex, *ey + 3.0, *ang, 9.0 + j(10 + i as i32, 2.0), 2.6, rp);
                shard(&mut c, *ex, *ey + 3.0, ang - 0.5, 6.0, 1.8, &pale);
                shard(&mut c, *ex, *ey + 3.0, ang + 0.5, 6.0, 1.8, rp);
            }
            shard(&mut c, cx, 22.0, -PI / 2.0, 16.0, 3.0, &pale);
            c.outline(p.ink);
            // floating motes
            for i in 0..4 {
                let (mx, my) = ((4.0 + hash2(i, v, 980) * (w as f32 - 8.0)) as i32, (3.0 + hash2(v, i, 981) * 20.0) as i32);
                if c.get(mx, my)[3] == 0 {
                    c.set(mx, my, hex("#a8fff8"));
                }
            }
            c
        }
    }
}

// ---------------------------------------------------------------- world-map tree clumps

fn world_clump(ch: char, era: Theme, variant: u32) -> Canvas {
    let p = pal(era);
    let v = variant as i32;
    let j = |k: i32, amp: f32| (hash2(v, k, 990 + ch as u32) - 0.5) * 2.0 * amp;
    let mut c = Canvas::new(26, 24);
    let spots: Vec<(f32, f32)> = match variant {
        0 => vec![(7.0 + j(1, 1.0), 11.0), (18.0 + j(2, 1.0), 10.0), (12.5 + j(3, 1.0), 15.0)],
        1 => vec![(8.0, 12.0 + j(1, 1.0)), (17.5, 14.0 + j(2, 1.0))],
        _ => vec![(13.0, 13.0)],
    };
    let big = if variant == 2 { 1.35 } else { 1.0 };
    let mut spots = spots;
    spots.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    match era {
        Theme::Ember => {
            let tr = c4(["#060404", "#1a1210", "#30221c", "#4c3628"]);
            for (i, (x, y)) in spots.iter().enumerate() {
                let h = 9.0 * big;
                limb(&mut c, *x, y + 6.0, *x + j(10 + i as i32, 0.8), y + 6.0 - h, 2.6 * big, 1.0, &tr);
                limb(&mut c, *x, y + 1.0, *x - 3.0 * big, y - 2.5 * big, 1.4, 1.0, &tr);
                limb(&mut c, *x, y - 0.5, *x + 3.0 * big, y - 4.0 * big, 1.4, 1.0, &tr);
                if ch == 'K' && i == 0 {
                    let mut cl = vec![(*x, y - 4.0, 3.6), (*x + 2.0, y - 2.0, 2.8)];
                    canopy(&mut c, &mut cl, &p.leaf, 700 + variant);
                }
            }
            c.outline(p.ink);
            for (x, y) in &spots {
                c.set(*x as i32, *y as i32 + 3, hex("#ff7a26"));
            }
        }
        Theme::Frost => {
            let leaf = tint_leaf(p.leaf, variant);
            let snow = c4(["#8ea2d0", "#c0d0ee", "#e6eefa", "#ffffff"]);
            for (x, y) in &spots {
                let cx = *x as i32;
                let base = *y as i32 + 7;
                c.rect(cx - 1, base - 2, 2, 3, p.trunk[1]);
                let tiers = 3;
                for tier in 0..tiers {
                    let ty = base - 3 - (tiers - tier) * (3.0 * big) as i32;
                    let hw = (2.0 + tier as f32 * 1.4) * big;
                    let th = (4.0 * big) as i32;
                    for yy in 0..th {
                        let t = (yy as f32 + 1.0) / th as f32;
                        let wd = hw * t;
                        for xx in (-wd.ceil() as i32)..=(wd.ceil() as i32) {
                            if (xx as f32).abs() > wd {
                                continue;
                            }
                            let rel = xx as f32 / hw;
                            let edge = wd - (xx as f32).abs();
                            let col = if yy == 0 || edge < 1.0 && rel < 0.3 || (yy < 2 && rel < 0.0) {
                                ramp(&snow, 2.6 - rel * 1.4, cx + xx, ty + yy)
                            } else {
                                ramp(&leaf, 2.2 - rel * 1.6, cx + xx, ty + yy)
                            };
                            c.set(cx + xx, ty + yy, col);
                        }
                    }
                }
            }
            c.outline(shade(leaf[0], 0.7));
        }
        _ => {
            let pale = tint_leaf(p.leaf, 0);
            let vio = c5(["#3a2470", "#6a4aa8", "#a488dc", "#dcc8ff", "#ffffff"]);
            for (i, (x, y)) in spots.iter().enumerate() {
                let rp = if (i + variant as usize) % 2 == 0 { &pale } else { &vio };
                let base = y + 7.0;
                for (k, (a, l, w)) in [(-0.0f32, 10.0f32, 1.8f32), (-0.5, 6.0, 1.3), (0.45, 7.0, 1.3)].iter().enumerate() {
                    let ang = -PI / 2.0 + a + j(20 + k as i32 + i as i32 * 3, 0.1);
                    let (dx, dy) = (ang.cos(), ang.sin());
                    let steps = (l * big * 2.0) as i32;
                    for s in 0..=steps {
                        let t = s as f32 / steps as f32;
                        let ww = w * big * if t > 0.65 { (1.0 - t) / 0.35 } else { 1.0 };
                        let px = x + dx * l * big * t;
                        let py = base + dy * l * big * t;
                        for o in -2..=2 {
                            let of = o as f32 * 0.5;
                            if of.abs() > ww {
                                continue;
                            }
                            c.set((px + of).round() as i32, py.round() as i32, rp[if of < 0.0 { 3 } else { 2 }]);
                        }
                        if t > 0.2 && t < 0.6 {
                            c.set(px.round() as i32 - 1, py.round() as i32, rp[4]);
                        }
                    }
                }
            }
            c.outline(p.ink);
        }
    }
    c
}

// ---------------------------------------------------------------- world-map location icons

/// Shaded cone (peak / volcano / spire): apex (cx, top), base at `base` with half-width `hw`.
fn icon_cone(c: &mut Canvas, cx: f32, top: f32, base: f32, hw: f32, rp: &[Color], seed: u32) {
    let h = base - top;
    for y in top.floor() as i32..=base as i32 {
        let t = ((y as f32 - top) / h).clamp(0.0, 1.0);
        let w = hw * t.powf(0.85);
        let ridge = (vnoise(y as f32 / 3.0, 0.0, seed) - 0.5) * 2.0 * t;
        for x in (cx - w - 1.0).floor() as i32..=(cx + w + 1.0).ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            if dx.abs() > w {
                continue;
            }
            let lit = dx < ridge;
            let mut v = if lit { 3.0 - (dx - ridge).abs() / w.max(1.0) * 0.6 } else { 1.3 - (dx - ridge) / w.max(1.0) * 0.6 };
            if ((dx * 0.9 + y as f32 * 0.5) * 0.6).sin() > 0.92 && t > 0.3 {
                v -= 0.8;
            }
            v -= t * 0.4;
            let n = rp.len() as f32 - 1.0;
            c.set(x, y, ramp(rp, v.clamp(0.0, n), x, y));
        }
    }
}

fn icon_puff(c: &mut Canvas, x: f32, y: f32, r: f32, col: Color) {
    c.circle(x, y, r, shade(col, 0.75));
    c.circle(x - r * 0.25, y - r * 0.25, r * 0.75, col);
    c.set((x - r * 0.4) as i32, (y - r * 0.5) as i32, mix(col, WHITE, 0.5));
}

/// Floating rock underside (Hollow islands), spanning x0..x1 starting at row y.
fn icon_underside(c: &mut Canvas, x0: i32, x1: i32, y: i32, depth: f32, rk: &[Color; 5], seed: u32) {
    let cx = (x0 + x1) as f32 / 2.0;
    let hw = (x1 - x0) as f32 / 2.0;
    for x in x0..=x1 {
        let u = (x as f32 + 0.5 - cx) / hw;
        let d = (depth * (1.0 - u * u).max(0.0).sqrt() * (0.6 + vnoise(x as f32 / 2.0, 0.0, seed) * 0.6)) as i32;
        for k in 0..d.max(1) {
            let v = 2.6 - k as f32 / depth * 2.4 - u * 0.6;
            c.set(x, y + k, ramp(rk, v, x, y + k));
        }
    }
}

fn icon_hut(c: &mut Canvas, x: i32, y: i32, w: i32, wall: &[Color; 4], roof: &[Color; 4], win: Color) {
    // walls (y = top of wall), roof triangle above
    c.rect(x, y, w, 6, wall[1]);
    c.rect(x, y, 2, 6, wall[2]);
    c.rect(x + w - 2, y, 2, 6, wall[0]);
    c.rect(x, y, w, 1, wall[3]);
    c.rect(x + w / 2 - 1, y + 2, 2, 3, win);
    let rh = w / 2 + 1;
    for r in 0..rh {
        let half = r;
        for xx in -half..=half {
            let col = if xx < 0 { roof[2] } else if xx == 0 { roof[3] } else { roof[1] };
            c.set(x + w / 2 + xx, y - rh + r, if r == rh - 1 { roof[0] } else { col });
        }
    }
}

/// Small pixel-art location icons for the chapter 2-4 world maps
/// (bottom-centre anchored, transparent background, dark outline).
pub fn world_icon(kind: &str) -> Option<Canvas> {
    let ink = hex("#0c0810");
    let lr = lava_ramp();
    let basalt = c5(["#120e14", "#262028", "#3e3438", "#5c4e4e", "#867468"]);
    let ice = c5(["#1e3a6e", "#3a6aa8", "#6aa2d4", "#a8d4f0", "#f0fcff"]);
    let snow = c4(["#8ea2d0", "#c0d0ee", "#e6eefa", "#ffffff"]);
    let vio = c5(["#120c24", "#241a42", "#3a2e64", "#5c4c8c", "#8a7cb8"]);
    let cyan = hex("#7af4f0");
    let c = match kind {
        "ow_beach" => {
            let mut c = Canvas::new(32, 18);
            let sand = c4(["#1e1e28", "#30303c", "#46465a", "#62627a"]);
            for y in 4..18 {
                for x in 0..32 {
                    let dx = (x as f32 + 0.5 - 16.0) / 15.5;
                    let dy = (y as f32 + 0.5 - 13.0) / 8.5;
                    if dx * dx + dy * dy <= 1.0 {
                        c.set(x, y, ramp(&sand, 2.4 - dy * 1.2 - dx * 0.4 + (hash2(x, y, 1) - 0.5) * 0.6, x, y));
                    }
                }
            }
            // surf line along the bottom
            for x in 2..30 {
                let dx = (x as f32 + 0.5 - 16.0) / 15.5;
                let y = (13.0 + 8.5 * (1.0 - dx * dx).max(0.0).sqrt()).round() as i32 - 1;
                c.set(x, y, hex("#d8f0f0"));
                c.set(x, y - 1, hex("#7ab0b8"));
            }
            // wrecked hull + crate + oar
            let hull = c4(["#2e1a10", "#5a3420", "#82502e", "#a86e40"]);
            for x in 6..18 {
                let t = (x - 6) as f32 / 11.0;
                let h = (3.0 + (PI * t).sin() * 2.0) as i32;
                for k in 0..h {
                    c.set(x, 11 - k, if k == h - 1 { hull[3] } else if k == 0 { hull[0] } else { hull[1 + (x % 2) as usize] });
                }
            }
            c.line(9, 9, 9, 4, hull[1]);
            c.line(14, 9, 15, 5, hull[2]);
            c.rect(20, 7, 5, 4, hull[2]);
            c.rect(20, 7, 5, 1, hull[3]);
            c.line(20, 7, 24, 10, hull[0]);
            c.line(26, 11, 28, 4, hull[3]);
            c.rect(27, 3, 2, 2, hull[2]);
            c.outline(ink);
            c
        }
        "ow_forge_village" => {
            let mut c = Canvas::new(32, 28);
            let wall = c4(["#26202a", "#3e3640", "#5c5258", "#80747a"]);
            let roof = c4(["#120e14", "#2a1612", "#4a2418", "#6e3624"]);
            let win = hex("#ffa040");
            // smoke
            for (i, (x, y, r)) in [(9.0, 6.0, 2.2), (11.0, 3.0, 2.6), (24.0, 8.0, 2.0), (25.5, 4.5, 2.4)].iter().enumerate() {
                icon_puff(&mut c, *x, *y, *r, if i % 2 == 0 { hex("#7a7078") } else { hex("#9a9098") });
            }
            for (x, y, w) in [(1, 17, 11), (18, 18, 12), (9, 22, 12)] {
                // chimney with glowing throat
                c.rect(x + w - 4, y - 9, 3, 6, wall[1]);
                c.rect(x + w - 4, y - 9, 3, 1, hex("#ffd060"));
                icon_hut(&mut c, x, y, w, &wall, &roof, win);
            }
            c.outline(ink);
            for (x, y, w) in [(1, 17, 11), (18, 18, 12), (9, 22, 12)] {
                c.set(x + w / 2 - 1, y + 4, hex("#fff0a0"));
            }
            c
        }
        "ow_volcano" => {
            let mut c = Canvas::new(36, 34);
            icon_cone(&mut c, 18.0, 9.0, 33.0, 17.0, &basalt, 11);
            // crater
            c.ellipse(18.0, 10.5, 5.0, 1.8, lr[1]);
            c.ellipse(18.0, 10.5, 3.6, 1.1, lr[4]);
            c.rect(16, 10, 4, 1, lr[5]);
            // lava streams
            for (sx, drift, len) in [(15.0f32, -0.35f32, 16), (20.0, 0.3, 12), (18.0, 0.05, 20)] {
                let mut x = sx;
                for k in 0..len {
                    let y = 11 + k;
                    x += drift + (vnoise(k as f32 / 3.0, sx, 12) - 0.5) * 0.8;
                    let col = if k < len / 3 { lr[4] } else if k < len * 2 / 3 { lr[3] } else { lr[2] };
                    c.set(x.round() as i32, y, col);
                    if k % 3 == 0 {
                        c.set(x.round() as i32 + 1, y, lr[2]);
                    }
                }
            }
            // smoke plume
            for (i, (x, y, r)) in [(18.0, 6.5, 3.0), (16.0, 3.5, 3.2), (13.0, 2.5, 2.4), (21.0, 3.0, 2.2)].iter().enumerate() {
                icon_puff(&mut c, *x, *y, *r, if i % 2 == 0 { hex("#5e545c") } else { hex("#7a7078") });
            }
            c.outline(ink);
            c
        }
        "ow_wastes" => {
            let mut c = Canvas::new(32, 28);
            let obs = c5(["#08060c", "#16121e", "#2a2236", "#4a4060", "#9a90c0"]);
            c.ellipse(16.0, 25.0, 15.0, 3.0, hex("#2a2024"));
            c.ellipse(16.0, 24.5, 13.0, 2.2, hex("#3c3032"));
            for (x, top, hw) in [(4.0f32, 6.0f32, 3.2f32), (27.0, 4.0, 3.5), (9.0, 13.0, 2.4), (23.0, 12.0, 2.4)] {
                icon_cone(&mut c, x, top, 25.0, hw, &obs, (x * 3.0) as u32);
                c.set(x as i32 - 1, top as i32 + 3, obs[4]);
                c.set(x as i32 - 1, top as i32 + 4, obs[3]);
            }
            // stone gate: two posts + lintel, a red glow through it
            let st = basalt;
            c.rect(11, 10, 4, 15, st[2]);
            c.rect(11, 10, 1, 15, st[3]);
            c.rect(18, 10, 4, 15, st[1]);
            c.rect(18, 10, 1, 15, st[2]);
            c.rect(9, 7, 15, 4, st[3]);
            c.rect(9, 7, 15, 1, st[4]);
            c.rect(15, 11, 3, 14, lr[1]);
            c.rect(15, 18, 3, 7, lr[2]);
            c.set(16, 22, lr[4]);
            c.outline(ink);
            c
        }
        "ow_grotto" => {
            let mut c = Canvas::new(30, 22);
            blob(&mut c, 15.0, 13.0, 13.5, 8.5, 0.15, 21, &basalt[1..], ink);
            c.ellipse(15.0, 16.0, 6.0, 6.0, hex("#1a0806"));
            c.ellipse(15.0, 18.0, 4.0, 3.5, lr[1]);
            c.rect(9, 20, 13, 2, basalt[1]);
            let cr = crystal_cols(Theme::Ember);
            for (x, y, h) in [(8, 17, 5), (21, 17, 6), (12, 11, 4), (19, 12, 3), (24, 15, 4)] {
                for k in 0..h {
                    c.set(x, y - k, if k == h - 1 { cr[3] } else { cr[1] });
                    c.set(x + 1, y - k, if k < h - 1 { cr[2] } else { cr[3] });
                    c.set(x - 1, y - k + 1, cr[0]);
                }
            }
            c.outline(ink);
            c
        }
        "ow_ice_city" => {
            let mut c = Canvas::new(38, 34);
            let wall = c4(["#3a6aa8", "#6aa2d4", "#a8d4f0", "#e8f8ff"]);
            let roof = c4(["#8ea2d0", "#c0d0ee", "#e6eefa", "#ffffff"]);
            let warm = hex("#ffb84a");
            // houses behind the wall
            icon_hut(&mut c, 3, 19, 9, &wall, &roof, warm);
            icon_hut(&mut c, 26, 19, 9, &wall, &roof, warm);
            // bell tower
            c.rect(15, 6, 8, 20, ice[2]);
            c.rect(15, 6, 2, 20, ice[3]);
            c.rect(21, 6, 2, 20, ice[1]);
            for y in (8..26).step_by(4) {
                c.rect(15, y, 8, 1, ice[1]);
            }
            c.rect(16, 9, 6, 6, hex("#1a2440"));
            c.ellipse(19.0, 12.5, 2.5, 2.6, hex("#c8902a"));
            c.ellipse(18.5, 12.0, 1.5, 1.6, hex("#f8d860"));
            c.rect(18, 15, 2, 1, hex("#c8902a"));
            for r in 0..6 {
                c.rect(19 - r, r, r * 2 + 1, 1, if r < 2 { snow[3] } else { snow[2 - (r % 2) as usize] });
            }
            c.rect(13, 5, 12, 2, snow[3]);
            // front wall with crenellations and gate
            c.rect(0, 25, 38, 9, wall[1]);
            for x in 0..38 {
                let by = if (x / 4) % 2 == 0 { 23 } else { 25 };
                c.set(x, by, snow[3]);
                c.set(x, by + 1, wall[2]);
                if by == 23 {
                    c.set(x, 24, wall[2]);
                }
                if x % 6 == 0 {
                    c.rect(x, 26, 1, 8, wall[0]);
                }
            }
            for y in [29, 32] {
                c.rect(0, y, 38, 1, wall[0]);
            }
            c.ellipse(19.0, 31.0, 3.5, 4.0, hex("#2a2030"));
            c.rect(16, 31, 7, 3, hex("#2a2030"));
            c.rect(18, 31, 3, 3, hex("#a8602a"));
            c.outline(ink);
            c
        }
        "ow_glacier" => {
            let mut c = Canvas::new(36, 28);
            icon_cone(&mut c, 9.0, 3.0, 27.0, 9.5, &ice, 31);
            icon_cone(&mut c, 27.0, 1.0, 27.0, 10.0, &ice, 32);
            for (cx, top) in [(9.0f32, 3.0f32), (27.0, 1.0)] {
                for y in top as i32..top as i32 + 8 {
                    let t = (y as f32 - top) / 24.0;
                    let w = 9.5 * t.powf(0.85);
                    for x in (cx - w) as i32..=(cx + w) as i32 {
                        if c.get(x, y)[3] > 0 && (y as f32) < top + 5.0 + vnoise(x as f32 / 2.0, 0.0, 33) * 3.0 {
                            c.set(x, y, if (x as f32) < cx { snow[3] } else { snow[1] });
                        }
                    }
                }
            }
            // the pass: a glacier tongue between them with a trail
            for y in 14..28 {
                let w = 2.0 + (y - 14) as f32 * 0.45;
                for x in (18.0 - w) as i32..=(18.0 + w) as i32 {
                    c.set(x, y, if (x as f32) < 18.0 - w + 1.5 { snow[3] } else { snow[1 + ((x + y) % 2) as usize] });
                }
            }
            for y in 15..28 {
                c.set(18 + ((y as f32 * 0.6).sin() * 1.5) as i32, y, hex("#8a7a8a"));
            }
            c.outline(ink);
            c
        }
        "ow_frozen_bay" => {
            let mut c = Canvas::new(36, 30);
            for y in 14..30 {
                for x in 0..36 {
                    let dx = (x as f32 + 0.5 - 18.0) / 17.5;
                    let dy = (y as f32 + 0.5 - 22.0) / 8.0;
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        let crack = ((x as f32 * 0.7 + y as f32 * 1.3).sin() * (x as f32 * 0.2).cos()).abs() < 0.05;
                        let col = if crack { ice[1] } else if d > 0.8 { ice[4] } else { ramp(&ice, 2.8 - dy * 0.8 - dx * 0.3, x, y) };
                        c.set(x, y, col);
                    }
                }
            }
            c.ellipse(24.0, 25.0, 3.0, 1.4, hex("#0c2040"));
            // buried rooftops
            let red = c4(["#4a2218", "#6e3424", "#8e4a34", "#aa6448"]);
            for (x, y, w) in [(4, 21, 7), (12, 25, 6)] {
                for r in 0..3 {
                    c.rect(x + r, y + r, w - r * 2, 1, if r == 0 { snow[3] } else { red[1 + r as usize % 2] });
                }
                c.rect(x + 1, y - 1, w - 2, 1, snow[3]);
            }
            // dark lighthouse
            let lh = c4(["#2a2a38", "#5a5668", "#8a8698", "#c8c4d0"]);
            for y in 6..24 {
                let w = 3 + (y - 6) / 7;
                for x in 26 - w..26 + w {
                    let band = ((y - 6) / 4) % 2 == 1;
                    let v = if x < 26 - w + 2 { 3 } else if x >= 26 + w - 1 { 0 } else { 2 };
                    c.set(x, y, if band { shade(hex("#8a3a3a"), 0.5 + v as f32 * 0.17) } else { lh[v] });
                }
            }
            c.rect(23, 2, 6, 4, hex("#1a2238"));
            c.rect(24, 3, 1, 2, hex("#3a4a6a"));
            c.rect(22, 5, 8, 1, lh[0]);
            c.rect(23, 1, 6, 1, snow[3]);
            c.rect(24, 0, 4, 1, snow[3]);
            for x in [23, 25, 27, 29] {
                c.rect(x, 6, 1, 2, hex("#e4f6ff"));
            }
            c.outline(ink);
            c
        }
        "ow_echo_halls" => {
            let mut c = Canvas::new(34, 28);
            // pediment
            for r in 0..6 {
                c.rect(17 - r * 3, 2 + r, r * 6 + 1, 1, vio[3 + (r == 0) as usize]);
            }
            c.rect(2, 8, 30, 3, vio[3]);
            c.rect(2, 8, 30, 1, vio[4]);
            // inner glow and pillars
            for y in 11..23 {
                for x in 4..30 {
                    c.set(x, y, mix(vio[1], cyan, ((y - 11) as f32 / 12.0) * 0.45));
                }
            }
            for px in [3, 10, 17, 24] {
                for y in 11..23 {
                    for k in 0..5 {
                        let v = if k == 0 { 4 } else if k == 4 { 1 } else { 3 };
                        let col = if y % 3 == 0 { mix(vio[v], cyan, 0.15) } else { vio[v] };
                        c.set(px + k, y, col);
                    }
                }
            }
            c.rect(0, 23, 34, 2, vio[3]);
            c.rect(0, 23, 34, 1, vio[4]);
            c.rect(1, 25, 32, 3, vio[2]);
            icon_underside(&mut c, 2, 31, 28, 0.0, &vio, 41);
            c.outline(ink);
            // broken corner: the hall fades out on the right
            for y in 0..28 {
                for x in 28..34 {
                    if hash2(x, y, 42) < (x - 27) as f32 / 7.0 && bayer(x, y) < 0.6 {
                        c.px[(y * 34 + x) as usize] = [0, 0, 0, 0];
                    }
                }
            }
            c.set(17, 5, cyan);
            c
        }
        "ow_spire" => {
            let mut c = Canvas::new(20, 40);
            // floating base
            blob_fill(&mut c, 10.0, 33.0, 8.5, 3.0, 0.15, 51, &vio[1..]);
            icon_underside(&mut c, 3, 17, 35, 5.0, &vio, 52);
            // tower
            for y in 5..34 {
                let t = (y - 5) as f32 / 29.0;
                let w = 1.5 + t * 3.5;
                for x in (10.0 - w).round() as i32..(10.0 + w).round() as i32 {
                    let u = (x as f32 + 0.5 - (10.0 - w)) / (2.0 * w);
                    let mut v = 3.2 - u * 3.0;
                    if y % 6 == 0 {
                        v -= 0.8;
                    }
                    c.set(x, y, ramp(&vio, v, x, y));
                }
            }
            for y in [14, 22, 29] {
                c.set(10, y, cyan);
            }
            c.outline(ink);
            // light at the top
            c.circle(10.0, 3.5, 3.2, with_alpha(cyan, 0.45));
            c.circle(10.0, 3.5, 1.8, cyan);
            c.set(10, 3, WHITE);
            c.set(9, 3, WHITE);
            c
        }
        "ow_garden" => {
            let mut c = Canvas::new(34, 30);
            let glass = c5(["#1a1230", "#2c2250", "#463c78", "#6a62a0", "#9a94cc"]);
            for y in 16..21 {
                for x in 1..33 {
                    let dx = (x as f32 + 0.5 - 17.0) / 16.0;
                    let dy = (y as f32 + 0.5 - 18.0) / 3.0;
                    if dx * dx + dy * dy <= 1.0 {
                        c.set(x, y, ramp(&glass, 3.0 - dy * 1.0 - dx * 0.6, x, y));
                    }
                }
            }
            icon_underside(&mut c, 3, 31, 20, 9.0, &vio, 61);
            let leaf = pal(Theme::Hollow).leaf;
            for (x, y, s) in [(9.0, 11.0, 4.5), (22.0, 9.0, 5.5), (15.0, 13.0, 3.5)] {
                c.rect(x as i32, (y + s) as i32 - 1, 1, 5, hex("#a6aed0"));
                let mut cl = vec![(x, y, s)];
                canopy(&mut c, &mut cl, &leaf, 62 + x as u32);
            }
            c.outline(ink);
            for (x, y) in [(5, 16), (27, 16), (13, 17), (20, 16)] {
                c.set(x, y, hex("#f0e0ff"));
                c.set(x + 1, y, cyan);
            }
            c.set(30, 4, cyan);
            c.set(3, 7, hex("#e8e0ff"));
            c
        }
        "ow_hollow_shore" => {
            let mut c = Canvas::new(36, 24);
            let glass = c5(["#100a20", "#1e1636", "#30264e", "#4a3e70", "#706498"]);
            for y in 12..24 {
                for x in 0..36 {
                    let dx = (x as f32 + 0.5 - 18.0) / 17.5;
                    let dy = (y as f32 + 0.5 - 18.0) / 5.5;
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        let col = if d > 0.82 && dy > 0.0 { cyan } else { ramp(&glass, 2.8 - dy * 0.8 + (vnoise(x as f32 / 3.0, y as f32 / 2.0, 71) - 0.5), x, y) };
                        c.set(x, y, col);
                    }
                }
            }
            // drifting fragments: a hut roof, a stair, a rock
            let roof = c4(["#3a3050", "#5a5078", "#8a80a8", "#bcb4d8"]);
            for r in 0..4 {
                c.rect(6 - r, 4 + r, r * 2 + 3, 1, roof[3 - r as usize % 4]);
            }
            c.rect(4, 8, 7, 3, roof[1]);
            icon_underside(&mut c, 4, 10, 11, 3.0, &vio, 72);
            for k in 0..4 {
                c.rect(20 + k * 2, 8 - k * 2, 3, 2, roof[2 + (k % 2) as usize]);
            }
            icon_underside(&mut c, 20, 27, 10, 2.0, &vio, 73);
            blob_fill(&mut c, 31.0, 5.0, 2.5, 1.8, 0.2, 74, &vio[1..]);
            c.outline(ink);
            for (x, y) in [(14, 15), (24, 16), (9, 18)] {
                c.set(x, y, hex("#e8e0ff"));
            }
            c
        }
        _ => return None,
    };
    Some(c)
}
