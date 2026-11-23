//! Keyboard + gamepad + touch input with menu key-repeat, and the button names shown in prompts.
use crate::engine::pad::{PadKind, PadState};
use crate::engine::touch::TouchState;
use macroquad::prelude::*;

/// The control scheme the player used most recently; prompts name its buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Keyboard,
    Touch,
    Pad(PadKind),
}

#[derive(Default, Clone)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub up_p: bool,
    pub down_p: bool,
    pub left_p: bool,
    pub right_p: bool,
    pub confirm: bool,
    pub cancel: bool,
    pub menu: bool,
    pub run: bool,
    pub device: Device,
    hold: [f32; 4],
}

impl Input {
    pub fn new() -> Self {
        Input { device: if crate::platform::MOBILE { Device::Touch } else { Device::Keyboard }, ..Default::default() }
    }

    pub fn poll(&mut self, dt: f32, t: &TouchState, p: &PadState) {
        if p.active {
            self.device = Device::Pad(p.kind);
        } else if !touches().is_empty() {
            self.device = Device::Touch;
        } else if get_last_key_pressed().is_some_and(|k| k != KeyCode::Back) {
            self.device = Device::Keyboard;
        }
        let held = [
            is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || t.dir[0] || p.dir[0],
            is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || t.dir[1] || p.dir[1],
            is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || t.dir[2] || p.dir[2],
            is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || t.dir[3] || p.dir[3],
        ];
        let mut pressed = [false; 4];
        for i in 0..4 {
            if held[i] {
                if self.hold[i] == 0.0 {
                    pressed[i] = true;
                }
                let before = self.hold[i];
                self.hold[i] += dt;
                // repeat after 0.35s, every 0.09s
                if before > 0.35 {
                    let a = ((before - 0.35) / 0.09) as i32;
                    let b = ((self.hold[i] - 0.35) / 0.09) as i32;
                    if b > a {
                        pressed[i] = true;
                    }
                }
            } else {
                self.hold[i] = 0.0;
            }
        }
        self.up = held[0];
        self.down = held[1];
        self.left = held[2];
        self.right = held[3];
        self.up_p = pressed[0];
        self.down_p = pressed[1];
        self.left_p = pressed[2];
        self.right_p = pressed[3];
        self.confirm = is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::KpEnter) || t.a || p.confirm;
        self.cancel = is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Back) || t.b || p.cancel;
        self.menu = is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::Tab) || t.menu || p.menu;
        self.run = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) || t.run || p.run;
    }

    pub fn clear(&mut self) {
        self.confirm = false;
        self.cancel = false;
        self.menu = false;
        self.up_p = false;
        self.down_p = false;
        self.left_p = false;
        self.right_p = false;
    }

    /// Name of a button on the current device: `"A"` confirm, `"B"` cancel, `"M"` menu.
    pub fn button(&self, which: &str) -> &'static str {
        match (self.device, which) {
            (Device::Keyboard, "A") => "Z",
            (Device::Keyboard, "B") => "X",
            (Device::Keyboard, _) => "C",
            (Device::Touch, "A") => "A",
            (Device::Touch, "B") => "B",
            (Device::Touch, _) => "Menu",
            (Device::Pad(PadKind::PlayStation), "A") => "Cross",
            (Device::Pad(PadKind::PlayStation), "B") => "Circle",
            (Device::Pad(PadKind::PlayStation), _) => "Triangle",
            (Device::Pad(PadKind::Nintendo), "A") => "A",
            (Device::Pad(PadKind::Nintendo), "B") => "B",
            (Device::Pad(PadKind::Nintendo), _) => "X",
            (Device::Pad(PadKind::Xbox), "A") => "A",
            (Device::Pad(PadKind::Xbox), "B") => "B",
            (Device::Pad(PadKind::Xbox), _) => "Y",
        }
    }

    /// Replace control placeholders in player-facing text with the current device's names:
    /// `{A}` confirm, `{B}` cancel, `{M}` menu, `{MOVE}` "the arrow keys"..., `{RUN}` a whole
    /// sentence on how to run.
    pub fn sub(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        let mv = match self.device {
            Device::Keyboard => crate::i18n::tr("the arrow keys (or WASD)"),
            Device::Touch => crate::i18n::tr("the pad on the left"),
            Device::Pad(_) => crate::i18n::tr("the D-pad or left stick"),
        };
        let run = match self.device {
            Device::Keyboard => crate::i18n::tr("Hold Shift while walking to run.").to_string(),
            // touch: holding B while moving runs (pushing the pad far out works as well)
            Device::Touch | Device::Pad(_) => crate::i18n::trf("Hold {} while walking to run.", &[&(self.button("B")).to_string()]),
        };
        let menu = match self.device {
            Device::Keyboard => crate::i18n::tr("C (or Tab)").to_string(),
            Device::Touch => crate::i18n::tr("the menu button (top right)").to_string(),
            Device::Pad(_) => crate::i18n::trf("{} (or Start)", &[self.button("M")]),
        };
        let ok = if self.device == Device::Keyboard { crate::i18n::tr("Z (or Enter)") } else { self.button("A") };
        text.replace("{MOVE}", mv).replace("{RUN}", &run).replace("{MENU}", &menu).replace("{OK}", ok).replace("{A}", self.button("A")).replace("{B}", self.button("B")).replace("{M}", self.button("M"))
    }
}
