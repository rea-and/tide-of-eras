//! Shared UI drawing: windows, cursors, bars.
use crate::engine::font::Font;
use crate::engine::gfx::*;
use macroquad::prelude::*;

pub fn window(x: f32, y: f32, w: f32, h: f32) {
    let (x, y, w, h) = (x.round(), y.round(), w.round(), h.round());
    let top = hex("#2f4aa8");
    let bot = hex("#141c56");
    let steps = (h as i32).max(1);
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        draw_rectangle(x + 1.0, y + 1.0 + i as f32, w - 2.0, 1.0, with_alpha(mix(top, bot, t), 0.94));
    }
    frame_rect(x, y, w, h, hex("#0a0c20"));
    frame_rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, hex("#e8ecff"));
    frame_rect(x + 2.0, y + 2.0, w - 4.0, h - 4.0, hex("#7a8ad0"));
    // corner rivets
    for (cx, cy) in [(x + 1.0, y + 1.0), (x + w - 2.0, y + 1.0), (x + 1.0, y + h - 2.0), (x + w - 2.0, y + h - 2.0)] {
        draw_rectangle(cx, cy, 1.0, 1.0, hex("#0a0c20"));
    }
}

pub fn cursor(font: &Font, x: f32, y: f32, t: f32) {
    let bob = ((t * 8.0).sin() * 1.5).round();
    font.draw_sh("\u{25B6}", x + bob, y, hex("#ffe070"));
}

pub fn down_cursor(font: &Font, x: f32, y: f32, t: f32) {
    let bob = ((t * 8.0).sin() * 1.5).round();
    font.draw_sh("\u{25BC}", x, y + bob, hex("#ffe070"));
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, col: Color) {
    fill(x, y, w, h, hex("#0a0c20"));
    fill(x + 1.0, y + 1.0, ((w - 2.0) * frac.clamp(0.0, 1.0)).round(), h - 2.0, col);
    if h > 3.0 {
        fill(x + 1.0, y + 1.0, ((w - 2.0) * frac.clamp(0.0, 1.0)).round(), 1.0, mix(col, WHITE, 0.4));
    }
}

pub const TXT: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub fn grey() -> Color {
    hex("#8890b0")
}
pub fn gold() -> Color {
    hex("#ffd860")
}
pub fn green() -> Color {
    hex("#80f090")
}
pub fn red() -> Color {
    hex("#ff7070")
}
pub fn cyan() -> Color {
    hex("#80e0ff")
}

/// A row of button prompts, e.g. `[Z] Talk   [X] Back`: each key in a small gold-framed cap,
/// on a dark translucent strip centred on `cx`. Returns the strip's width.
pub fn prompt(font: &Font, parts: &[(&str, &str)], cx: f32, y: f32, alpha: f32) -> f32 {
    if alpha <= 0.0 || parts.is_empty() {
        return 0.0;
    }
    let item_w = |k: &str, l: &str| font.width(k) + 6.0 + if l.is_empty() { 0.0 } else { 4.0 + font.width(l) };
    let total: f32 = parts.iter().map(|(k, l)| item_w(k, l)).sum::<f32>() + 10.0 * (parts.len() as f32 - 1.0);
    let w = total + 12.0;
    let x0 = (cx - w / 2.0).round();
    let y = y.round();
    fill(x0, y, w, 15.0, Color::new(0.03, 0.05, 0.15, 0.82 * alpha));
    fill(x0, y, w, 1.0, Color::new(0.48, 0.54, 0.82, alpha));
    fill(x0, y + 14.0, w, 1.0, Color::new(0.48, 0.54, 0.82, alpha));
    let mut x = x0 + 6.0;
    for (k, l) in parts {
        let kw = font.width(k) + 6.0;
        fill(x, y + 2.0, kw, 11.0, Color::new(0.1, 0.12, 0.3, alpha));
        frame_rect(x, y + 2.0, kw, 11.0, with_alpha(gold(), alpha));
        font.draw(k, x + 3.0, y + 4.0, with_alpha(gold(), alpha));
        x += kw;
        if !l.is_empty() {
            font.draw_sh(l, x + 4.0, y + 4.0, with_alpha(WHITE, alpha));
            x += 4.0 + font.width(l);
        }
        x += 10.0;
    }
    w
}
