//! Atmosphere: lighting, colour grading, vignette, weather/ambient particles, light shafts, smoke.
use crate::art::tiles::{Grid, Theme};
use crate::engine::gfx::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Amb {
    Coast,
    Town,
    Past,
    Overworld,
    Forest,
    Cave,
    Chapel,
    ShrineOut,
    Sanctum,
    Interior,
    Ruin,
    // chapters 2-4
    Volcano,
    Forge,
    Snow,
    IceCave,
    Void,
}

#[derive(Clone, Copy, PartialEq)]
enum PK {
    Petal,
    Leaf,
    Firefly,
    Mote,
    Sparkle,
    Ember,
    Smoke,
    Butterfly,
    Ash,
    Drip,
}

struct P {
    k: PK,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max: f32,
    seed: f32,
    col: Color,
}

pub struct Light {
    pub x: f32,
    pub y: f32,
    pub col: Color,
    pub r: f32,
    pub flicker: bool,
}

struct Bird {
    x: f32,
    y: f32,
    vx: f32,
    phase: f32,
}

pub struct Ambient {
    pub kind: Amb,
    parts: Vec<P>,
    pub lights: Vec<Light>,
    chimneys: Vec<(f32, f32)>,
    braziers: Vec<(f32, f32)>,
    shafts: Vec<(f32, f32)>,
    clouds: Vec<(f32, f32, f32)>,
    birds: Vec<Bird>,
    t: f32,
    rng: u32,
    map_w: f32,
    map_h: f32,
    spawn_acc: f32,
}

pub struct FxAssets {
    /// opaque copy material for presenting the frame (ignores render-target alpha)
    pub opaque: Option<Material>,
    pub glow: Texture2D,
    pub hole: Texture2D,
    pub vignette: Texture2D,
    pub additive: Option<Material>,
}

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;
const FRAG: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}
"#;

const OPAQUE_FRAG: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0);
}
"#;

impl FxAssets {
    pub fn new() -> Self {
        // soft radial glow (white, alpha falloff)
        let mut g = Canvas::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                let d = (((x as f32 - 31.5).powi(2) + (y as f32 - 31.5).powi(2)).sqrt() / 32.0).min(1.0);
                let a = (1.0 - d).powf(1.8);
                g.px[y * 64 + x] = [255, 255, 255, (a * 255.0) as u8];
            }
        }
        // darkness hole: transparent centre -> opaque edge (posterised for a pixel-art feel)
        let mut h = Canvas::new(128, 128);
        for y in 0..128 {
            for x in 0..128 {
                let d = (((x as f32 - 63.5).powi(2) + (y as f32 - 63.5).powi(2)).sqrt() / 64.0).min(1.0);
                let a = ((d - 0.35) / 0.65).clamp(0.0, 1.0);
                let a = (a * 6.0).round() / 6.0;
                h.px[y * 128 + x] = [0, 0, 0, (a * 255.0) as u8];
            }
        }
        // vignette
        let mut v = Canvas::new(128, 112);
        for y in 0..112 {
            for x in 0..128 {
                let dx = (x as f32 - 63.5) / 64.0;
                let dy = (y as f32 - 55.5) / 56.0;
                let d = (dx * dx + dy * dy).sqrt();
                let a = ((d - 0.55) / 0.6).clamp(0.0, 1.0).powf(1.6);
                v.px[y * 128 + x] = [0, 0, 10, (a * 255.0) as u8];
            }
        }
        let tex = |c: &Canvas, nearest: bool| {
            let t = Texture2D::from_image(&c.to_image());
            t.set_filter(if nearest { FilterMode::Nearest } else { FilterMode::Linear });
            t
        };
        let additive = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: FRAG },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One)),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .ok()
        .filter(|_| std::env::var("TOE_NOADD").is_err());
        let opaque = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: OPAQUE_FRAG },
            MaterialParams { pipeline_params: PipelineParams { color_blend: None, ..Default::default() }, ..Default::default() },
        )
        .ok();
        FxAssets { opaque, glow: tex(&g, false), hole: tex(&h, false), vignette: tex(&v, false), additive }
    }
}

pub fn amb_for(map: &str, theme: Theme) -> Amb {
    match map {
        "saltmere" => Amb::Town,
        "lighthouse_out" | "cliff_path" => Amb::Coast,
        "tide_shrine" => Amb::ShrineOut,
        "bell_sanctum" => Amb::Sanctum,
        "reef_caves_2" => Amb::Chapel,
        "ruin_docks" => Amb::Ruin,
        "overworld_past" => Amb::Overworld,
        _ => match theme {
            Theme::Kelp => Amb::Forest,
            Theme::Cave => Amb::Cave,
            Theme::Interior => Amb::Interior,
            Theme::Past => Amb::Past,
            Theme::Shrine => Amb::Sanctum,
            Theme::Overworld => Amb::Overworld,
            Theme::Present => Amb::Coast,
            // temporary until the chapter 2-4 atmosphere pass
            Theme::Ember => Amb::Volcano,
            Theme::EmberCave => Amb::Forge,
            Theme::Frost => Amb::Snow,
            Theme::FrostCave => Amb::IceCave,
            Theme::Hollow => Amb::Void,
            Theme::EmberWorld => Amb::Volcano,
            Theme::FrostWorld => Amb::Snow,
            Theme::HollowWorld => Amb::Void,
        },
    }
}

impl Ambient {
    pub fn new(map: &str, theme: Theme, grid: &Grid, saves: &[(i32, i32)]) -> Self {
        let kind = amb_for(map, theme);
        let mut lights = vec![];
        let mut chimneys = vec![];
        let mut braziers = vec![];
        let dark = matches!(kind, Amb::Cave | Amb::Chapel | Amb::Sanctum | Amb::Interior | Amb::Forge | Amb::IceCave | Amb::Void);
        for y in 0..grid.h {
            for x in 0..grid.w {
                let c = grid.at(x, y);
                let (cx, _cy) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
                // lava rivers would otherwise stack dozens of big lights into glaring blobs
                let lava = c == '&';
                if lava && (x * 7 + y * 3) % 4 != 0 {
                    continue;
                }
                if let Some((col, r)) = crate::art::tiles::glow_themed(c, theme) {
                    let (col, r) = if lava { (Color::new(col.r, col.g * 0.9, col.b, col.a * 0.4), r * 0.75) } else { (col, r) };
                    if c != '*' || dark {
                        let strength_boost = if c == '&' { 1.0 } else { 0.0 };
                        let ly = y as f32 * 16.0 + 16.0 - crate::art::tiles::glow_offset(c);
                        let strength = if dark || matches!(c, 'E' | 'G') { 1.0 } else { 0.45 + strength_boost * 0.2 };
                        lights.push(Light { x: cx, y: ly, col: Color::new(col.r, col.g, col.b, col.a * strength), r, flicker: matches!(c, 'E' | '8' | 'l' | '&') });
                    }
                }
                if c == 'E' || (c == '&' && (x + y) % 5 == 0) {
                    braziers.push((cx, y as f32 * 16.0 + 16.0 - crate::art::tiles::glow_offset(c) - 2.0));
                }
                match c {
                    'R' | 'r' => {
                        let same = |dx: i32, dy: i32| grid.at(x + dx, y + dy) == c;
                        if same(0, -1) && !same(0, -2) && same(-1, 0) && !same(-2, 0) && theme != Theme::Past {
                            chimneys.push((x as f32 * 16.0 + 11.0, y as f32 * 16.0 - 6.0));
                        }
                    }
                    _ => {}
                }
            }
        }
        for &(sx, sy) in saves {
            lights.push(Light { x: sx as f32 * 16.0 + 8.0, y: sy as f32 * 16.0 + 4.0, col: Color::new(0.35, 0.65, 1.0, 0.7), r: 34.0, flicker: true });
        }
        let mut a = Ambient {
            kind,
            parts: vec![],
            lights,
            chimneys,
            braziers,
            shafts: vec![],
            clouds: vec![],
            birds: vec![],
            t: 0.0,
            rng: 0x2545F491 ^ (grid.w as u32 * 7919 + grid.h as u32),
            map_w: grid.w as f32 * 16.0,
            map_h: grid.h as f32 * 16.0,
            spawn_acc: 0.0,
        };
        if kind == Amb::Forest {
            for i in 0..8 {
                let (r1, r2) = (a.rnd(), a.rnd());
                a.shafts.push((a.map_w * (i as f32 + 0.5) / 8.0 + r1 * 60.0 - 30.0, r2 * a.map_h));
            }
        }
        if matches!(kind, Amb::Coast | Amb::Town | Amb::Past | Amb::Overworld | Amb::ShrineOut | Amb::Volcano | Amb::Snow) {
            for _ in 0..((a.map_w * a.map_h / 40000.0) as usize).max(3) {
                let (r1, r2, r3) = (a.rnd(), a.rnd(), a.rnd());
                let (x, y, s) = (r1 * a.map_w, r2 * a.map_h, 50.0 + r3 * 60.0);
                a.clouds.push((x, y, s));
            }
        }
        a
    }

    fn rnd(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 1_000_000) as f32 / 1_000_000.0
    }

    pub fn darkness(&self) -> f32 {
        match self.kind {
            Amb::Cave => 0.5,
            Amb::Chapel => 0.6,
            Amb::Sanctum => 0.38,
            Amb::Forest => 0.12,
            Amb::Volcano => 0.1,
            Amb::Forge => 0.3,
            Amb::IceCave => 0.34,
            Amb::Void => 0.32,
            _ => 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, cam: Vec2) {
        self.t += dt;
        let (vw_, vh_) = (vw(), vh());
        // spawn ambient particles in/above the view
        let rate = match self.kind {
            Amb::Town => 3.0,
            Amb::Forest => 6.0,
            Amb::Cave | Amb::Chapel => 5.0,
            Amb::Sanctum | Amb::ShrineOut => 6.0,
            Amb::Interior => 2.0,
            Amb::Past | Amb::Overworld | Amb::Coast => 1.2,
            Amb::Ruin => 8.0,
            Amb::Volcano => 7.0,
            Amb::Forge => 6.0,
            Amb::Snow => 11.0,
            Amb::IceCave => 4.0,
            Amb::Void => 5.0,
        };
        self.spawn_acc += dt * rate;
        while self.spawn_acc >= 1.0 && self.parts.len() < 160 {
            self.spawn_acc -= 1.0;
            let (rx, ry) = (self.rnd(), self.rnd());
            let x = cam.x + rx * vw_;
            let y = cam.y + ry * vh_;
            let seed = self.rnd() * 100.0;
            let p = match self.kind {
                Amb::Town => {
                    let pink = self.rnd() < 0.6;
                    P { k: PK::Petal, x: cam.x + rx * vw_ * 1.2 - 20.0, y: cam.y - 6.0, vx: 14.0, vy: 18.0, life: 9.0, max: 9.0, seed, col: if pink { hex("#ffb0c8") } else { hex("#fff4e0") } }
                }
                Amb::Forest => {
                    if self.rnd() < 0.55 {
                        P { k: PK::Firefly, x, y, vx: 0.0, vy: 0.0, life: 5.0, max: 5.0, seed, col: Color::new(0.8, 1.0, 0.45, 1.0) }
                    } else {
                        let c = if self.rnd() < 0.5 { hex("#8acb5a") } else { hex("#d0a040") };
                        P { k: PK::Leaf, x, y: cam.y - 6.0, vx: 6.0, vy: 14.0, life: 12.0, max: 12.0, seed, col: c }
                    }
                }
                Amb::Cave | Amb::Chapel => {
                    if self.rnd() < 0.25 {
                        P { k: PK::Drip, x, y: cam.y + ry * vh_ * 0.6, vx: 0.0, vy: 0.0, life: 1.2, max: 1.2, seed, col: hex("#80d0ff") }
                    } else {
                        P { k: PK::Mote, x, y, vx: 2.0, vy: -3.0, life: 6.0, max: 6.0, seed, col: Color::new(0.7, 0.9, 1.0, 1.0) }
                    }
                }
                Amb::Sanctum | Amb::ShrineOut => P { k: PK::Sparkle, x, y, vx: 0.0, vy: -8.0, life: 2.5, max: 2.5, seed, col: Color::new(0.5, 1.0, 1.0, 1.0) },
                Amb::Interior => P { k: PK::Mote, x, y, vx: 1.5, vy: 1.0, life: 7.0, max: 7.0, seed, col: Color::new(1.0, 0.95, 0.8, 1.0) },
                Amb::Past | Amb::Overworld => {
                    if self.rnd() < 0.5 {
                        let c = [hex("#ffe070"), hex("#ffffff"), hex("#a0d0ff"), hex("#ffa0d0")][(self.rnd() * 4.0) as usize % 4];
                        P { k: PK::Butterfly, x, y, vx: 0.0, vy: 0.0, life: 8.0, max: 8.0, seed, col: c }
                    } else {
                        P { k: PK::Mote, x, y, vx: 4.0, vy: -2.0, life: 6.0, max: 6.0, seed, col: Color::new(1.0, 1.0, 0.85, 1.0) }
                    }
                }
                Amb::Coast => P { k: PK::Mote, x, y, vx: 10.0, vy: -1.0, life: 5.0, max: 5.0, seed, col: Color::new(1.0, 1.0, 1.0, 1.0) },
                Amb::Volcano => {
                    if self.rnd() < 0.65 {
                        P { k: PK::Ash, x: cam.x + rx * vw_, y: cam.y - 6.0, vx: -4.0, vy: 12.0, life: 12.0, max: 12.0, seed, col: hex("#8a8080") }
                    } else {
                        P { k: PK::Ember, x, y: cam.y + vh_ + 4.0, vx: 4.0, vy: -20.0, life: 6.0, max: 6.0, seed, col: hex("#ff8a40") }
                    }
                }
                Amb::Forge => P { k: PK::Ember, x, y: cam.y + vh_ + 4.0, vx: 2.0, vy: -26.0, life: 6.0, max: 6.0, seed, col: if self.rnd() < 0.5 { hex("#ffb040") } else { hex("#ff6030") } },
                Amb::Snow => P { k: PK::Ash, x: cam.x + rx * vw_ * 1.2 - 20.0, y: cam.y - 6.0, vx: 7.0, vy: 15.0, life: 14.0, max: 14.0, seed, col: hex("#f4f8ff") },
                Amb::IceCave => {
                    if self.rnd() < 0.3 {
                        P { k: PK::Drip, x, y: cam.y + ry * vh_ * 0.6, vx: 0.0, vy: 0.0, life: 1.2, max: 1.2, seed, col: hex("#c8f0ff") }
                    } else {
                        P { k: PK::Sparkle, x, y, vx: 0.0, vy: -3.0, life: 3.0, max: 3.0, seed, col: Color::new(0.75, 0.95, 1.0, 1.0) }
                    }
                }
                Amb::Void => {
                    if self.rnd() < 0.6 {
                        P { k: PK::Mote, x, y: cam.y + vh_ + 4.0, vx: 1.0, vy: -9.0, life: 9.0, max: 9.0, seed, col: Color::new(0.7, 0.55, 1.0, 1.0) }
                    } else {
                        P { k: PK::Sparkle, x, y, vx: 0.0, vy: -2.0, life: 2.5, max: 2.5, seed, col: Color::new(0.5, 1.0, 1.0, 1.0) }
                    }
                }
                Amb::Ruin => {
                    if self.rnd() < 0.7 {
                        P { k: PK::Ash, x: cam.x + rx * vw_, y: cam.y - 6.0, vx: -6.0, vy: 16.0, life: 12.0, max: 12.0, seed, col: hex("#9a9090") }
                    } else {
                        P { k: PK::Ember, x, y: cam.y + vh_ + 4.0, vx: 3.0, vy: -22.0, life: 6.0, max: 6.0, seed, col: hex("#ff7a40") }
                    }
                }
            };
            self.parts.push(p);
        }
        // chimney smoke & brazier embers (only near the view)
        let near = |x: f32, y: f32| x > cam.x - 40.0 && x < cam.x + vw_ + 40.0 && y > cam.y - 40.0 && y < cam.y + vh_ + 60.0;
        let chim: Vec<(f32, f32)> = self.chimneys.iter().copied().filter(|&(x, y)| near(x, y)).collect();
        for (x, y) in chim {
            if self.rnd() < dt * 2.5 {
                let seed = self.rnd() * 100.0;
                self.parts.push(P { k: PK::Smoke, x, y, vx: 5.0, vy: -9.0, life: 3.5, max: 3.5, seed, col: Color::new(0.85, 0.85, 0.9, 1.0) });
            }
        }
        let br: Vec<(f32, f32)> = self.braziers.iter().copied().filter(|&(x, y)| near(x, y)).collect();
        for (x, y) in br {
            if self.rnd() < dt * 6.0 {
                let seed = self.rnd() * 100.0;
                let dx = self.rnd() * 6.0 - 3.0;
                self.parts.push(P { k: PK::Ember, x: x + dx, y, vx: dx * 2.0, vy: -26.0, life: 1.2, max: 1.2, seed, col: hex("#ffb040") });
            }
        }
        for p in &mut self.parts {
            p.life -= dt;
            match p.k {
                PK::Petal | PK::Leaf | PK::Ash => {
                    p.x += (p.vx + (self.t * 1.7 + p.seed).sin() * 10.0) * dt;
                    p.y += p.vy * dt;
                }
                PK::Firefly | PK::Butterfly => {
                    p.x += ((self.t * 0.9 + p.seed).sin() * 12.0 + (self.t * 2.3 + p.seed * 2.0).cos() * 6.0) * dt;
                    p.y += ((self.t * 1.1 + p.seed * 1.3).cos() * 9.0) * dt;
                }
                PK::Drip => {
                    if p.life < 0.6 {
                        p.vy += 260.0 * dt;
                        p.y += p.vy * dt;
                    }
                }
                _ => {
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                }
            }
        }
        self.parts.retain(|p| p.life > 0.0);
        // drifting cloud shadows
        for c in &mut self.clouds {
            c.0 += 7.0 * dt;
            c.1 += 2.0 * dt;
            if c.0 - c.2 > self.map_w {
                c.0 = -c.2;
            }
            if c.1 - c.2 > self.map_h {
                c.1 = -c.2;
            }
        }
        // seabirds over the coast
        if matches!(self.kind, Amb::Coast | Amb::Town | Amb::Overworld | Amb::ShrineOut) {
            if self.birds.len() < 3 && self.rnd() < dt * 0.15 {
                let left = self.rnd() < 0.5;
                let y = cam.y + self.rnd() * vh_ * 0.6;
                let ph = self.rnd() * 6.0;
                self.birds.push(Bird { x: if left { cam.x - 20.0 } else { cam.x + vw_ + 20.0 }, y, vx: if left { 38.0 } else { -38.0 }, phase: ph });
            }
            for b in &mut self.birds {
                b.x += b.vx * dt;
                b.y += (self.t * 1.5 + b.phase).sin() * 6.0 * dt;
            }
            let (lx, rx) = (cam.x - 60.0, cam.x + vw_ + 60.0);
            self.birds.retain(|b| b.x > lx && b.x < rx);
        }
    }

    /// Additive-ish glow sprite.
    fn glow(fa: &FxAssets, x: f32, y: f32, r: f32, col: Color) {
        draw_texture_ex(&fa.glow, x - r, y - r, col, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
    }

    /// World-space overlay drawn after actors (camera = world).
    pub fn draw_world(&self, fa: &FxAssets, cam: Vec2) {
        // cloud shadows
        for &(x, y, s) in &self.clouds {
            if x + s < cam.x || x - s > cam.x + vw() || y + s < cam.y || y - s > cam.y + vh() {
                continue;
            }
            draw_texture_ex(&fa.glow, x - s * 1.4, y - s * 0.7, Color::new(0.05, 0.08, 0.2, 0.16), DrawTextureParams { dest_size: Some(vec2(s * 2.8, s * 1.4)), ..Default::default() });
            draw_texture_ex(&fa.glow, x - s * 0.6, y - s * 0.9, Color::new(0.05, 0.08, 0.2, 0.12), DrawTextureParams { dest_size: Some(vec2(s * 1.6, s * 1.2)), ..Default::default() });
        }
        // forest light shafts
        for (i, &(sx, sy)) in self.shafts.iter().enumerate() {
            let sway = (self.t * 0.3 + i as f32).sin() * 6.0;
            let a = 0.06 + (self.t * 0.5 + i as f32 * 1.7).sin().abs() * 0.05;
            let top = cam.y - 20.0;
            let bot = cam.y + vh() + 20.0;
            let x0 = sx + sway + (top - sy) * 0.35;
            let x1 = sx + sway + (bot - sy) * 0.35;
            let w = 14.0 + (i % 3) as f32 * 8.0;
            let col = Color::new(1.0, 0.98, 0.75, a);
            draw_triangle(vec2(x0, top), vec2(x0 + w, top), vec2(x1 + w * 1.6, bot), col);
            draw_triangle(vec2(x0, top), vec2(x1, bot), vec2(x1 + w * 1.6, bot), col);
        }
        // smoke (normal blend)
        for p in self.parts.iter().filter(|p| p.k == PK::Smoke) {
            let k = 1.0 - p.life / p.max;
            let r = 3.0 + k * 7.0;
            draw_texture_ex(&fa.glow, p.x - r, p.y - r, Color::new(0.85, 0.85, 0.9, 0.55 * (1.0 - k)), DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
        }
        // falling petals/leaves/ash, butterflies, drips (normal)
        for p in &self.parts {
            let fade = (p.life / p.max * 4.0).min(1.0).min((p.max - p.life) * 3.0);
            match p.k {
                PK::Petal | PK::Ash => {
                    let flip = ((self.t * 5.0 + p.seed).sin() > 0.0) as i32 as f32;
                    fill(p.x, p.y, 2.0 - flip, 1.0 + flip, with_alpha(p.col, fade));
                }
                PK::Leaf => {
                    let flip = ((self.t * 3.0 + p.seed).sin() > 0.0) as i32 as f32;
                    fill(p.x, p.y, 3.0 - flip, 1.0 + flip, with_alpha(p.col, fade));
                    fill(p.x + 1.0, p.y + 1.0, 1.0, 1.0, with_alpha(shade(p.col, 0.6), fade));
                }
                PK::Butterfly => {
                    let flap = ((self.t * 14.0 + p.seed).sin() > 0.0) as i32 as f32;
                    fill(p.x - 2.0, p.y, 2.0, 2.0 - flap, with_alpha(p.col, fade));
                    fill(p.x + 1.0, p.y, 2.0, 2.0 - flap, with_alpha(p.col, fade));
                    fill(p.x, p.y, 1.0, 2.0, with_alpha(hex("#302020"), fade));
                }
                PK::Drip => {
                    if p.life < 0.6 {
                        fill(p.x, p.y, 1.0, 3.0, with_alpha(p.col, 0.8));
                    } else {
                        fill(p.x, p.y, 1.0, 1.0, with_alpha(p.col, 0.6));
                    }
                }
                _ => {}
            }
        }
        // birds
        for b in &self.birds {
            let up = ((self.t * 8.0 + b.phase).sin() > 0.0) as i32 as f32;
            let c = Color::new(0.15, 0.15, 0.22, 0.9);
            fill(b.x - 3.0, b.y - up, 3.0, 1.0, c);
            fill(b.x + 1.0, b.y - up, 3.0, 1.0, c);
            fill(b.x, b.y, 1.0, 1.0, c);
            // shadow on the ground
            fill(b.x - 2.0, b.y + 40.0, 5.0, 1.0, Color::new(0.0, 0.0, 0.1, 0.15));
        }
    }

    /// Screen-space lighting pass. `world_to_screen` = -cam. `player` = screen position of the party leader.
    pub fn draw_lighting(&self, fa: &FxAssets, cam: Vec2, player: Vec2, extra: &[(f32, f32, Color, f32)]) {
        let (w, h) = (vw(), vh());
        // colour grading
        let grade = match self.kind {
            Amb::Coast => Color::new(1.0, 0.95, 0.75, 0.05),
            Amb::Town => Color::new(1.0, 0.9, 0.7, 0.06),
            Amb::Past | Amb::Overworld => Color::new(1.0, 0.82, 0.45, 0.08),
            Amb::Forest => Color::new(0.1, 0.55, 0.5, 0.12),
            Amb::Cave | Amb::Chapel => Color::new(0.05, 0.12, 0.35, 0.18),
            Amb::ShrineOut => Color::new(0.6, 0.85, 1.0, 0.06),
            Amb::Sanctum => Color::new(0.15, 0.3, 0.7, 0.12),
            Amb::Interior => Color::new(1.0, 0.75, 0.4, 0.08),
            Amb::Ruin => Color::new(0.4, 0.05, 0.1, 0.12),
            Amb::Volcano => Color::new(1.0, 0.45, 0.2, 0.10),
            Amb::Forge => Color::new(1.0, 0.35, 0.1, 0.12),
            Amb::Snow => Color::new(0.6, 0.8, 1.0, 0.10),
            Amb::IceCave => Color::new(0.2, 0.45, 0.9, 0.16),
            Amb::Void => Color::new(0.35, 0.15, 0.6, 0.14),
        };
        fill(0.0, 0.0, w, h, grade);
        // darkness with a light pool around the party
        let dark = self.darkness();
        if dark > 0.0 {
            let r = match self.kind {
                Amb::Forest => 150.0,
                _ => 92.0,
            };
            let c = Color::new(0.0, 0.0, 0.03, dark);
            let (hx, hy) = ((player.x - r).round(), (player.y - r).round());
            draw_texture_ex(&fa.hole, hx, hy, c, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
            fill(0.0, 0.0, w, hy.max(0.0), c);
            fill(0.0, hy + r * 2.0, w, (h - hy - r * 2.0).max(0.0), c);
            fill(0.0, hy, hx.max(0.0), r * 2.0, c);
            fill(hx + r * 2.0, hy, (w - hx - r * 2.0).max(0.0), r * 2.0, c);
        }
        // additive lights & glowing particles
        if let Some(m) = &fa.additive {
            gl_use_material(m);
        }
        for l in &self.lights {
            let (sx, sy) = (l.x - cam.x, l.y - cam.y);
            if sx < -l.r || sx > w + l.r || sy < -l.r || sy > h + l.r {
                continue;
            }
            let fl = if l.flicker { 0.85 + (self.t * 11.0 + l.x).sin() * 0.08 + (self.t * 17.3 + l.y).sin() * 0.07 } else { 0.9 + (self.t * 2.0 + l.x * 0.1).sin() * 0.1 };
            let boost = if dark > 0.0 { 1.0 } else { 0.55 };
            Self::glow(fa, sx, sy, l.r * fl, Color::new(l.col.r, l.col.g, l.col.b, l.col.a * boost * fl));
            Self::glow(fa, sx, sy, l.r * 0.35 * fl, Color::new(1.0, 1.0, 0.95, l.col.a * 0.35 * boost));
        }
        for &(x, y, col, r) in extra {
            Self::glow(fa, x - cam.x, y - cam.y, r, col);
        }
        for p in &self.parts {
            let fade = (p.life / p.max * 3.0).min(1.0).min((p.max - p.life) * 2.0);
            let (sx, sy) = (p.x - cam.x, p.y - cam.y);
            match p.k {
                PK::Firefly => {
                    let pulse = ((self.t * 3.0 + p.seed).sin() * 0.5 + 0.5) * fade;
                    Self::glow(fa, sx, sy, 7.0, with_alpha(p.col, 0.55 * pulse));
                    fill(sx, sy, 1.0, 1.0, with_alpha(WHITE, pulse));
                }
                PK::Mote => fill(sx, sy, 1.0, 1.0, with_alpha(p.col, 0.45 * fade)),
                PK::Sparkle => {
                    let tw = ((self.t * 9.0 + p.seed).sin() * 0.5 + 0.5) * fade;
                    fill(sx, sy, 1.0, 1.0, with_alpha(p.col, tw));
                    if tw > 0.7 {
                        fill(sx - 1.0, sy, 3.0, 1.0, with_alpha(p.col, tw * 0.5));
                        fill(sx, sy - 1.0, 1.0, 3.0, with_alpha(p.col, tw * 0.5));
                    }
                }
                PK::Ember => {
                    Self::glow(fa, sx, sy, 4.0, with_alpha(p.col, 0.6 * fade));
                    fill(sx, sy, 1.0, 1.0, with_alpha(hex("#fff0a0"), fade));
                }
                _ => {}
            }
        }
        if fa.additive.is_some() {
            gl_use_default_material();
        }
        // vignette
        let vig = match self.kind {
            Amb::Forest => 0.55,
            Amb::Cave | Amb::Chapel => 0.55,
            Amb::Sanctum => 0.6,
            Amb::Ruin => 0.6,
            Amb::Interior => 0.35,
            _ => 0.28,
        };
        draw_texture_ex(&fa.vignette, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, vig), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
}
