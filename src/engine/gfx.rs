//! Low-level pixel-art helpers: palettes, image building from text maps, drawing utilities.
use macroquad::prelude::*;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// Screen format: false = 4:3 SNES frame (256x224), true = 16:9 widescreen (320x180).
static WIDE: AtomicBool = AtomicBool::new(false);

pub fn set_wide(w: bool) {
    WIDE.store(w, Ordering::Relaxed);
}
pub fn is_wide() -> bool {
    WIDE.load(Ordering::Relaxed)
}
/// Dev tooling (store art): render at an arbitrary virtual size. 0 = no override.
static OVERRIDE_W: AtomicU32 = AtomicU32::new(0);
static OVERRIDE_H: AtomicU32 = AtomicU32::new(0);
pub fn set_virtual_override(size: Option<(u32, u32)>) {
    let (w, h) = size.unwrap_or((0, 0));
    OVERRIDE_W.store(w, Ordering::Relaxed);
    OVERRIDE_H.store(h, Ordering::Relaxed);
}
/// Virtual screen width in pixels.
pub fn vw() -> f32 {
    match OVERRIDE_W.load(Ordering::Relaxed) {
        0 => if is_wide() { 320.0 } else { 256.0 },
        w => w as f32,
    }
}
/// Virtual screen height in pixels.
pub fn vh() -> f32 {
    match OVERRIDE_H.load(Ordering::Relaxed) {
        0 => if is_wide() { 180.0 } else { 224.0 },
        h => h as f32,
    }
}
pub const TILE: f32 = 16.0;

pub fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0xff00ff);
    Color::from_rgba(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8, 255)
}

pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

pub fn shade(c: Color, f: f32) -> Color {
    Color::new((c.r * f).min(1.0), (c.g * f).min(1.0), (c.b * f).min(1.0), c.a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Deterministic hash noise in [0,1).
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xffffff) as f32 / 16777216.0
}

/// A simple canvas we paint into, then convert to a texture.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![[0, 0, 0, 0]; w * h] }
    }
    pub fn set(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || c.a <= 0.0 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if c.a >= 1.0 {
            self.px[i] = [(c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8, 255];
        } else {
            let d = self.px[i];
            let a = c.a;
            let da = d[3] as f32 / 255.0;
            let oa = a + da * (1.0 - a);
            let blend = |s: f32, d: u8| -> u8 {
                if oa <= 0.0 {
                    0
                } else {
                    (((s * a) + (d as f32 / 255.0) * da * (1.0 - a)) / oa * 255.0) as u8
                }
            };
            self.px[i] = [blend(c.r, d[0]), blend(c.g, d[1]), blend(c.b, d[2]), (oa * 255.0) as u8];
        }
    }
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return [0, 0, 0, 0];
        }
        self.px[y as usize * self.w + x as usize]
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        let r2 = r * r;
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color) {
        let (mut x0, mut y0) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set(x0, y0, c);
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
    /// Paint a text map: each char is looked up in `pal`; ' ' and '.' are transparent.
    pub fn paint(&mut self, ox: i32, oy: i32, rows: &[&str], pal: &dyn Fn(char) -> Option<Color>) {
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '.' || ch == ' ' {
                    continue;
                }
                if let Some(c) = pal(ch) {
                    self.set(ox + x as i32, oy + y as i32, c);
                }
            }
        }
    }
    pub fn paint_flipped(&mut self, ox: i32, oy: i32, rows: &[&str], pal: &dyn Fn(char) -> Option<Color>) {
        for (y, row) in rows.iter().enumerate() {
            let n = row.chars().count() as i32;
            for (x, ch) in row.chars().enumerate() {
                if ch == '.' || ch == ' ' {
                    continue;
                }
                if let Some(c) = pal(ch) {
                    self.set(ox + n - 1 - x as i32, oy + y as i32, c);
                }
            }
        }
    }
    /// Add a 1px dark outline around opaque pixels (into transparent neighbours).
    pub fn outline(&mut self, c: Color) {
        let src = self.px.clone();
        let w = self.w as i32;
        let h = self.h as i32;
        let get = |x: i32, y: i32| -> u8 {
            if x < 0 || y < 0 || x >= w || y >= h {
                0
            } else {
                src[(y * w + x) as usize][3]
            }
        };
        for y in 0..h {
            for x in 0..w {
                if get(x, y) == 0 && (get(x - 1, y) > 0 || get(x + 1, y) > 0 || get(x, y - 1) > 0 || get(x, y + 1) > 0) {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// A 1px white halo just outside the opaque pixels, on a canvas padded by 1px on every side.
    pub fn halo(&self) -> Canvas {
        let mut out = Canvas::new(self.w + 2, self.h + 2);
        let (w, h) = (self.w as i32, self.h as i32);
        let get = |x: i32, y: i32| -> bool { x >= 0 && y >= 0 && x < w && y < h && self.px[(y * w + x) as usize][3] > 0 };
        for y in -1..=h {
            for x in -1..=w {
                if !get(x, y) && (get(x - 1, y) || get(x + 1, y) || get(x, y - 1) || get(x, y + 1)) {
                    out.set(x + 1, y + 1, WHITE);
                }
            }
        }
        out
    }
    pub fn blit(&mut self, other: &Canvas, ox: i32, oy: i32) {
        for y in 0..other.h as i32 {
            for x in 0..other.w as i32 {
                let p = other.get(x, y);
                if p[3] > 0 {
                    self.set(ox + x, oy + y, Color::from_rgba(p[0], p[1], p[2], p[3]));
                }
            }
        }
    }
    pub fn to_image(&self) -> Image {
        let mut bytes = Vec::with_capacity(self.w * self.h * 4);
        for p in &self.px {
            bytes.extend_from_slice(p);
        }
        Image { bytes, width: self.w as u16, height: self.h as u16 }
    }
    pub fn to_texture(&self) -> Texture2D {
        let t = Texture2D::from_image(&self.to_image());
        t.set_filter(FilterMode::Nearest);
        t
    }
}

pub fn draw_tex(t: &Texture2D, x: f32, y: f32, flip: bool) {
    draw_texture_ex(t, x.round(), y.round(), WHITE, DrawTextureParams { flip_x: flip, ..Default::default() });
}

pub fn draw_tex_tint(t: &Texture2D, x: f32, y: f32, flip: bool, tint: Color) {
    draw_texture_ex(t, x.round(), y.round(), tint, DrawTextureParams { flip_x: flip, ..Default::default() });
}

pub fn draw_sub(t: &Texture2D, x: f32, y: f32, src: Rect, flip: bool, tint: Color) {
    draw_texture_ex(
        t,
        x.round(),
        y.round(),
        tint,
        DrawTextureParams { source: Some(src), flip_x: flip, ..Default::default() },
    );
}

pub fn fill(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x.round(), y.round(), w.round(), h.round(), c);
}

pub fn frame_rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    let (x, y, w, h) = (x.round(), y.round(), w.round(), h.round());
    draw_rectangle(x, y, w, 1.0, c);
    draw_rectangle(x, y + h - 1.0, w, 1.0, c);
    draw_rectangle(x, y, 1.0, h, c);
    draw_rectangle(x + w - 1.0, y, 1.0, h, c);
}
