//! On-screen touch controls for phones and tablets: a D-pad on the left, A/B on the right
//! and a menu button in the top-right corner. Drawn as pixel art in window space.
//!
//! - D-pad: hold and slide; pushing well past the pad (or holding B) runs.
//! - A: confirm / talk.   B: cancel (and run while held).   Menu button: field menu.
//!
//! The pad fades out as soon as a hardware key is used and comes back on the next touch.
use crate::engine::gfx::*;
use macroquad::prelude::*;

/// What the touch controls report this frame (merged into `Input`).
#[derive(Default, Clone, Copy)]
pub struct TouchState {
    pub dir: [bool; 4], // up, down, left, right
    pub run: bool,
    pub a: bool, // pressed this frame
    pub b: bool,
    pub menu: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Stick,
    A,
    B,
    Menu,
    Ignored,
}

struct Finger {
    id: u64,
    role: Role,
    pos: Vec2,
}

struct Layout {
    pad: Vec2,
    pad_r: f32,
    /// window pixels per art pixel for the D-pad
    pad_px: f32,
    /// x where the black side bar ends: the D-pad part right of it (over the game) is drawn fainter
    bar_edge: Option<f32>,
    a: Vec2,
    b: Vec2,
    btn_r: f32,
    bpx: f32, // window pixels per art pixel for the A/B buttons
    menu: Rect,
    px: f32, // window pixels per art pixel
    /// side-bar layout: every touch right of this x (below the menu button) goes to the nearer of A/B
    zone_x: Option<f32>,
}

pub struct TouchPad {
    pub enabled: bool,
    /// Desktop testing: the mouse acts as a single finger.
    pub mouse_sim: bool,
    pub state: TouchState,
    fingers: Vec<Finger>,
    hidden: bool,
    alpha: f32,
    dpad: Texture2D,
    btn_a: Texture2D,
    btn_b: Texture2D,
    btn_menu: Texture2D,
}

impl TouchPad {
    pub fn new(enabled: bool) -> Self {
        TouchPad {
            enabled,
            mouse_sim: false,
            state: TouchState::default(),
            fingers: vec![],
            hidden: false,
            alpha: 1.0,
            dpad: dpad_art().to_texture(),
            btn_a: button_art(hex("#e0b040"), &GLYPH_A).to_texture(),
            btn_b: button_art(hex("#3a9aa8"), &GLYPH_B).to_texture(),
            btn_menu: menu_art().to_texture(),
        }
    }

    fn layout() -> Layout {
        let (sw, sh) = (screen_width(), screen_height());
        let u = sw.min(sh) / 6.0;
        // the game frame is centred and scaled exactly like app::blit_with; controls live in the
        // black side bars when they are wide enough, so they never cover the game
        let fit = (sw / vw()).min(sh / vh());
        let scale = if fit >= 1.0 { fit.floor().max(1.0) } else { fit };
        let scale = if fit - scale > 0.5 { fit } else { scale };
        let margin = ((sw - vw() * scale) / 2.0).max(0.0);
        let max_px = (u / 15.0).round().max(2.0);
        if margin >= 140.0 {
            let px = ((margin - 24.0) / 30.0).floor().clamp(3.0, max_px);
            // D-pad: larger than the bar; it may overlap the game a little (drawn fainter there)
            let pad_px = ((margin * 1.4).min(sh * 0.36) / 30.0).floor().max(px);
            let pad_r = 15.0 * pad_px;
            let pad_x = (12.0 + pad_r).max(margin / 2.0);
            // A/B: as large as the bar allows, stacked vertically (A above B)
            let bpx = ((margin * 0.8) / 18.0).floor().clamp(3.0, (sh / 4.2 / 18.0).floor().max(3.0));
            let btn_r = 9.0 * bpx;
            let rc = sw - margin / 2.0;
            let b_y = sh - btn_r - u * 0.35;
            let a_y = b_y - btn_r * 2.35;
            return Layout {
                pad: vec2(pad_x, sh - pad_r - u * 0.45),
                pad_r,
                pad_px,
                bar_edge: Some(margin),
                a: vec2(rc, a_y),
                b: vec2(rc, b_y),
                btn_r,
                bpx,
                menu: {
                    let mpx = ((margin - 30.0) / 26.0).floor().clamp(px, bpx);
                    Rect::new(rc - 13.0 * mpx, u * 0.3, 26.0 * mpx, 13.0 * mpx)
                },
                px,
                zone_x: Some(sw - margin - 8.0),
            };
        }
        let px = max_px;
        let safe = u * 0.35; // keep clear of rounded corners / camera cut-outs
        let pad_px = (px * 1.3).round();
        let pad_r = 15.0 * pad_px;
        let bpx = (px * 1.25).round();
        let btn_r = 9.0 * bpx;
        let bx = sw - safe - btn_r - u * 0.1;
        let b_y = sh - btn_r - u * 0.4;
        Layout {
            pad: vec2(safe + pad_r + u * 0.1, sh - pad_r - u * 0.35),
            pad_r,
            pad_px,
            bar_edge: None,
            a: vec2(bx, b_y - btn_r * 2.35),
            b: vec2(bx, b_y),
            btn_r,
            bpx,
            menu: Rect::new(sw - safe - 26.0 * px, u * 0.3, 26.0 * px, 13.0 * px),
            px,
            zone_x: None,
        }
    }

    /// a keyboard or gamepad took over: fade the on-screen controls out until the next touch
    pub fn hide(&mut self) {
        self.hidden = true;
    }

    pub fn update(&mut self, dt: f32) {
        self.state = TouchState::default();
        if !self.enabled {
            return;
        }
        let l = Self::layout();
        let mut events: Vec<(u64, TouchPhase, Vec2)> = touches().iter().map(|t| (t.id, t.phase, t.position)).collect();
        if self.mouse_sim {
            let m: Vec2 = mouse_position().into();
            let id = u64::MAX;
            if is_mouse_button_pressed(MouseButton::Left) {
                events.push((id, TouchPhase::Started, m));
            } else if is_mouse_button_down(MouseButton::Left) {
                events.push((id, TouchPhase::Moved, m));
            } else if is_mouse_button_released(MouseButton::Left) {
                events.push((id, TouchPhase::Ended, m));
            }
        }
        if !events.is_empty() {
            self.hidden = false;
        } else if get_last_key_pressed().is_some_and(|k| k != KeyCode::Back) {
            self.hidden = true;
        }
        for (id, phase, pos) in events {
            match phase {
                TouchPhase::Started => {
                    let role = classify(&l, pos);
                    match role {
                        Role::A => self.state.a = true,
                        Role::B => self.state.b = true,
                        Role::Menu => self.state.menu = true,
                        _ => {}
                    }
                    self.fingers.retain(|f| f.id != id);
                    self.fingers.push(Finger { id, role, pos });
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) {
                        f.pos = pos;
                    } else {
                        // Missed the start: a quick tap's "Started" can be overwritten by a "Moved"
                        // in the same frame (finger jitter). Treat it as a fresh press.
                        let role = classify(&l, pos);
                        match role {
                            Role::A => self.state.a = true,
                            Role::B => self.state.b = true,
                            Role::Menu => self.state.menu = true,
                            _ => {}
                        }
                        self.fingers.push(Finger { id, role, pos });
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    // A tap shorter than one frame only shows up as "Ended" (the press was
                    // overwritten), so a release from an unseen finger counts as a full tap.
                    if phase == TouchPhase::Ended && !self.fingers.iter().any(|f| f.id == id) {
                        match classify(&l, pos) {
                            Role::A => self.state.a = true,
                            Role::B => self.state.b = true,
                            Role::Menu => self.state.menu = true,
                            _ => {}
                        }
                    }
                    self.fingers.retain(|f| f.id != id);
                }
            }
        }
        let b_held = self.fingers.iter().any(|f| f.role == Role::B);
        if let Some(f) = self.fingers.iter().find(|f| f.role == Role::Stick) {
            let v = f.pos - l.pad;
            let len = v.length();
            if len > l.pad_r * 0.2 {
                let k = 0.38 * len; // sin(22.5°): 8-way sectors
                self.state.dir = [v.y < -k, v.y > k, v.x < -k, v.x > k];
            }
            self.state.run = len > l.pad_r * 1.6;
        }
        self.state.run |= b_held && self.state.dir.iter().any(|d| *d);
        let target = if self.hidden { 0.0 } else { 1.0 };
        self.alpha += (target - self.alpha) * (dt * 8.0).min(1.0);
    }

    /// Draw in window space (call after the game frame has been blitted).
    pub fn draw(&self) {
        if !self.enabled || self.alpha < 0.02 {
            return;
        }
        set_default_camera();
        let l = Self::layout();
        let a = self.alpha;
        let idle = Color::new(1.0, 1.0, 1.0, 0.5 * a);
        let lit = Color::new(1.0, 1.0, 1.0, 0.9 * a);
        // D-pad, with the pressed arm(s) highlighted
        let size = 30.0 * l.pad_px;
        let d0 = l.pad - vec2(size, size) / 2.0;
        match l.bar_edge {
            Some(edge) if edge < d0.x + size => {
                // in the bar: normal; over the game picture: fainter so the action shows through
                let split = (edge - d0.x).clamp(0.0, size);
                let k = split / size * 30.0; // in art pixels
                let faint = Color::new(1.0, 1.0, 1.0, 0.3 * a);
                draw_texture_ex(&self.dpad, d0.x, d0.y, idle, DrawTextureParams { dest_size: Some(vec2(split, size)), source: Some(Rect::new(0.0, 0.0, k, 30.0)), ..Default::default() });
                draw_texture_ex(&self.dpad, d0.x + split, d0.y, faint, DrawTextureParams { dest_size: Some(vec2(size - split, size)), source: Some(Rect::new(k, 0.0, 30.0 - k, 30.0)), ..Default::default() });
            }
            _ => draw_texture_ex(&self.dpad, d0.x, d0.y, idle, DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() }),
        }
        let arm = 10.0 * l.pad_px;
        let arms = [(10.0, 0.0), (10.0, 20.0), (0.0, 10.0), (20.0, 10.0)];
        for (i, (ax, ay)) in arms.iter().enumerate() {
            if self.state.dir[i] {
                draw_rectangle(d0.x + ax * l.pad_px + l.pad_px, d0.y + ay * l.pad_px + l.pad_px, arm - 2.0 * l.pad_px, arm - 2.0 * l.pad_px, Color::new(1.0, 0.95, 0.75, 0.35 * a));
            }
        }
        let held = |r: Role| self.fingers.iter().any(|f| f.role == r);
        for (tex, c, r) in [(&self.btn_a, l.a, Role::A), (&self.btn_b, l.b, Role::B)] {
            let s = 18.0 * l.bpx;
            let down = held(r);
            let off = if down { l.px } else { 0.0 };
            draw_texture_ex(tex, c.x - s / 2.0, c.y - s / 2.0 + off, if down { lit } else { idle }, DrawTextureParams { dest_size: Some(vec2(s, s)), ..Default::default() });
        }
        let m = l.menu;
        draw_texture_ex(&self.btn_menu, m.x, m.y, if held(Role::Menu) { lit } else { idle }, DrawTextureParams { dest_size: Some(vec2(m.w, m.h)), ..Default::default() });
    }
}

fn classify(l: &Layout, p: Vec2) -> Role {
    let grow = |r: Rect, k: f32| Rect::new(r.x - k, r.y - k, r.w + 2.0 * k, r.h + 2.0 * k);
    if grow(l.menu, l.px * 4.0).contains(p) {
        return Role::Menu;
    }
    // side-bar layout: the whole top of the right bar (down to well above A) is the menu button
    if l.zone_x.is_some_and(|zx| p.x >= zx) && p.y < (l.menu.y + l.menu.h + l.btn_r * 1.2).min(l.a.y - l.btn_r * 1.6) {
        return Role::Menu;
    }
    let (da, db) = (p.distance(l.a), p.distance(l.b));
    if l.zone_x.is_some_and(|zx| p.x >= zx) {
        // anywhere in the right bar: whichever button is nearer
        return if da <= db { Role::A } else { Role::B };
    }
    let reach = l.btn_r * 1.8;
    if da.min(db) < reach {
        return if da <= db { Role::A } else { Role::B };
    }
    if p.x < screen_width() * 0.45 {
        return Role::Stick;
    }
    Role::Ignored
}

// ------------------------------------------------------------------ pixel art

const GLYPH_A: [&str; 7] = [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"];
const GLYPH_B: [&str; 7] = ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."];

fn dpad_art() -> Canvas {
    let mut c = Canvas::new(30, 30);
    let body = hex("#3a3c52");
    let hi = hex("#6a6e8c");
    let lo = hex("#1e1f2e");
    // cross
    c.rect(10, 0, 10, 30, body);
    c.rect(0, 10, 30, 10, body);
    c.rect(10, 0, 10, 1, hi);
    c.rect(0, 10, 10, 1, hi);
    c.rect(20, 10, 10, 1, hi);
    c.rect(10, 29, 10, 1, lo);
    c.rect(0, 19, 10, 1, lo);
    c.rect(20, 19, 10, 1, lo);
    // centre dimple
    c.circle(14.5, 14.5, 3.0, shade(body, 0.8));
    c.circle(14.0, 14.0, 1.5, shade(body, 0.7));
    // arrows
    let ar = hex("#c8cce0");
    for i in 0..3 {
        c.rect(15 - i - 1, 3 + i, 2 + 2 * i, 1, ar); // up
        c.rect(15 - i - 1, 26 - i, 2 + 2 * i, 1, ar); // down
        c.rect(3 + i, 15 - i - 1, 1, 2 + 2 * i, ar); // left
        c.rect(26 - i, 15 - i - 1, 1, 2 + 2 * i, ar); // right
    }
    c.outline(hex("#0c0c16"));
    c
}

fn button_art(col: Color, glyph: &[&str; 7]) -> Canvas {
    let mut c = Canvas::new(18, 18);
    c.circle(8.5, 9.5, 8.0, shade(col, 0.45));
    c.circle(8.5, 8.5, 8.0, col);
    c.circle(7.0, 6.5, 4.0, mix(col, WHITE, 0.25));
    for (y, row) in glyph.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                c.set(7 + x as i32 - 1, 6 + y as i32 - 1, shade(col, 0.35));
            }
        }
    }
    c.outline(hex("#0c0c16"));
    c
}

fn menu_art() -> Canvas {
    let mut c = Canvas::new(26, 13);
    let body = hex("#3a3c52");
    c.rect(1, 0, 24, 13, body);
    c.rect(0, 1, 26, 11, body);
    c.rect(1, 0, 24, 1, hex("#6a6e8c"));
    c.rect(1, 12, 24, 1, hex("#1e1f2e"));
    for i in 0..3 {
        c.rect(8, 3 + i * 3, 10, 1, hex("#c8cce0"));
    }
    c.outline(hex("#0c0c16"));
    c
}
