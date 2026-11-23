//! Physical gamepads on desktop (gilrs: Xbox, PlayStation, Switch Pro, 8BitDo, generic USB pads).
//!
//! Buttons are read by position (SDL mapping), then assigned the way the controller is labelled:
//! on Nintendo-style pads A (right) confirms and B (bottom) cancels, as on the original consoles;
//! on Xbox/PlayStation pads the bottom button confirms and the right one cancels.

/// Which family of controller is in use, for the on-screen button names.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PadKind {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

impl PadKind {
    /// The "Button labels" option: 0 = auto-detect from the controller's name.
    pub fn from_setting(v: u8) -> Option<Self> {
        match v {
            1 => Some(PadKind::Xbox),
            2 => Some(PadKind::PlayStation),
            3 => Some(PadKind::Nintendo),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Self {
        let n = name.to_ascii_lowercase();
        if ["nintendo", "pro controller", "joy-con", "switch", "snes", "sn30", "8bitdo s", "famicom"].iter().any(|k| n.contains(k)) {
            PadKind::Nintendo
        } else if ["playstation", "dualshock", "dualsense", "ps3", "ps4", "ps5", "sony", "wireless controller"].iter().any(|k| n.contains(k)) {
            PadKind::PlayStation
        } else {
            PadKind::Xbox
        }
    }
}

/// One frame of gamepad input. `confirm`/`cancel`/`menu` are edges (pressed this frame).
#[derive(Clone, Copy, Default, Debug)]
pub struct PadState {
    pub dir: [bool; 4],
    pub confirm: bool,
    pub cancel: bool,
    pub menu: bool,
    pub run: bool,
    /// any button pressed or stick pushed this frame (switches the on-screen prompts to the pad)
    pub active: bool,
    pub connected: bool,
    pub kind: PadKind,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use gilrs::{Axis, Button, Gilrs};

    pub struct Pads {
        gilrs: Option<Gilrs>,
        prev: [bool; 7],
        pub state: PadState,
        /// button layout chosen in Options (overrides detection)
        pub force: Option<PadKind>,
        /// print every raw event (the `--pads` diagnostic)
        pub log: bool,
    }

    impl Pads {
        pub fn new() -> Self {
            let gilrs = match Gilrs::new() {
                Ok(g) => Some(g),
                Err(gilrs::Error::NotImplemented(g)) => Some(g),
                Err(gilrs::Error::InvalidAxisToBtn) => None,
                Err(gilrs::Error::Other(e)) => {
                    eprintln!("gamepad backend failed to start: {e}");
                    None
                }
                Err(_) => None,
            };
            Pads { gilrs, prev: [false; 7], state: PadState::default(), log: false, force: None }
        }

        /// Debug summary of the backend and every pad it knows about.
        pub fn describe(&self) -> String {
            let Some(g) = &self.gilrs else { return "gilrs: failed to start".into() };
            let mut out = String::from("gilrs: running");
            for (id, gp) in g.gamepads() {
                out += &format!("\n  pad {id}: '{}' connected={} mapping={:?} uuid={:02x?}", gp.name(), gp.is_connected(), gp.mapping_source(), gp.uuid());
            }
            out
        }

        pub fn update(&mut self) {
            let mut s = PadState::default();
            let Some(g) = &mut self.gilrs else {
                self.state = s;
                return;
            };
            while let Some(ev) = g.next_event() {
                if self.log {
                    println!("  event: pad {} {:?}", ev.id, ev.event);
                }
            }
            // [up, down, left, right, confirm, cancel, menu] held, merged over every connected pad
            let mut held = [false; 7];
            let mut run = false;
            let mut kind = None;
            for (_, gp) in g.gamepads() {
                if !gp.is_connected() {
                    continue;
                }
                s.connected = true;
                let k = self.force.unwrap_or_else(|| PadKind::from_name(gp.name()));
                let p = |b: Button| gp.is_pressed(b);
                let ax = |a: Axis| gp.value(a);
                let (sx, sy) = (ax(Axis::LeftStickX), ax(Axis::LeftStickY));
                let (hx, hy) = (ax(Axis::DPadX), ax(Axis::DPadY));
                let dir = [
                    p(Button::DPadUp) || sy > 0.5 || hy > 0.5,
                    p(Button::DPadDown) || sy < -0.5 || hy < -0.5,
                    p(Button::DPadLeft) || sx < -0.5 || hx < -0.5,
                    p(Button::DPadRight) || sx > 0.5 || hx > 0.5,
                ];
                let (ok, back) = if k == PadKind::Nintendo { (Button::East, Button::South) } else { (Button::South, Button::East) };
                let pressed = [dir[0], dir[1], dir[2], dir[3], p(ok), p(back), p(Button::North) || p(Button::Start)];
                let any = pressed.iter().any(|&b| b) || p(Button::West) || p(Button::Select);
                for i in 0..7 {
                    held[i] |= pressed[i];
                }
                // run: hold B (like the 16-bit originals), or the other face button / any shoulder
                run |= p(back) || p(Button::West) || p(Button::LeftTrigger) || p(Button::RightTrigger) || p(Button::LeftTrigger2) || p(Button::RightTrigger2);
                if any || kind.is_none() {
                    kind = Some(k);
                }
            }
            for i in 0..4 {
                s.dir[i] = held[i];
            }
            s.confirm = held[4] && !self.prev[4];
            s.cancel = held[5] && !self.prev[5];
            s.menu = held[6] && !self.prev[6];
            s.run = run;
            s.active = held.iter().zip(self.prev.iter()).any(|(&h, &p)| h && !p) || run;
            s.kind = kind.unwrap_or_default();
            self.prev = held;
            self.state = s;
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2_game_controller::{GCController, GCControllerButtonInput, GCDevice};

    pub struct Pads {
        prev: [bool; 7],
        pub state: PadState,
        /// button layout chosen in Options (overrides detection)
        pub force: Option<PadKind>,
        /// print every change (the `--pads` diagnostic)
        pub log: bool,
        last_names: Vec<String>,
    }

    fn name_of(c: &GCController) -> String {
        unsafe {
            let cat = c.productCategory().to_string();
            let vendor = c.vendorName().map(|v| v.to_string()).unwrap_or_default();
            format!("{vendor} ({cat})")
        }
    }

    impl Pads {
        pub fn new() -> Self {
            Pads { prev: [false; 7], state: PadState::default(), log: false, last_names: vec![], force: None }
        }

        pub fn describe(&self) -> String {
            let list = unsafe { GCController::controllers() };
            let mut out = format!("GameController framework: {} controller(s)", list.len());
            for c in list.iter() {
                let ext = unsafe { c.extendedGamepad() }.is_some();
                out += &format!("\n  '{}' extended={ext}", name_of(&c));
            }
            out
        }

        pub fn update(&mut self) {
            let mut s = PadState::default();
            let list = unsafe { GCController::controllers() };
            let mut held = [false; 7];
            let mut run = false;
            let mut kind = None;
            let mut names = vec![];
            for c in list.iter() {
                let Some(gp) = (unsafe { c.extendedGamepad() }) else { continue };
                s.connected = true;
                let name = name_of(&c);
                let k = self.force.unwrap_or_else(|| PadKind::from_name(&name));
                names.push(name);
                let p = |b: &GCControllerButtonInput| unsafe { b.isPressed() };
                unsafe {
                    let (d, st) = (gp.dpad(), gp.leftThumbstick());
                    let (sx, sy) = (st.xAxis().value(), st.yAxis().value());
                    let dir = [
                        p(&d.up()) || sy > 0.5,
                        p(&d.down()) || sy < -0.5,
                        p(&d.left()) || sx < -0.5,
                        p(&d.right()) || sx > 0.5,
                    ];
                    // Apple names face buttons by position: A bottom, B right, X left, Y top
                    let (south, east, west, north) = (p(&gp.buttonA()), p(&gp.buttonB()), p(&gp.buttonX()), p(&gp.buttonY()));
                    let (ok, back) = if k == PadKind::Nintendo { (east, south) } else { (south, east) };
                    let start = p(&gp.buttonMenu());
                    let select = gp.buttonOptions().is_some_and(|b| p(&b));
                    let shoulders = p(&gp.leftShoulder()) || p(&gp.rightShoulder()) || p(&gp.leftTrigger()) || p(&gp.rightTrigger());
                    let pressed = [dir[0], dir[1], dir[2], dir[3], ok, back, north || start];
                    for i in 0..7 {
                        held[i] |= pressed[i];
                    }
                    run |= back || west || shoulders;
                    if pressed.iter().any(|&b| b) || west || select || kind.is_none() {
                        kind = Some(k);
                    }
                }
            }
            if self.log && names != self.last_names {
                println!("  controllers now: {names:?}");
            }
            self.last_names = names;
            for i in 0..4 {
                s.dir[i] = held[i];
            }
            s.confirm = held[4] && !self.prev[4];
            s.cancel = held[5] && !self.prev[5];
            s.menu = held[6] && !self.prev[6];
            s.run = run;
            s.active = held.iter().zip(self.prev.iter()).any(|(&h, &p)| h && !p) || run;
            s.kind = kind.unwrap_or_default();
            if self.log && (held != self.prev || run != self.state.run) {
                println!("  held [up,down,left,right,ok,back,menu]={held:?} run={run}");
            }
            self.prev = held;
            self.state = s;
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    use super::*;

    /// No desktop gamepad backend on this platform.
    pub struct Pads {
        pub state: PadState,
        /// button layout chosen in Options (overrides detection)
        pub force: Option<PadKind>,
        pub log: bool,
    }

    impl Pads {
        pub fn new() -> Self {
            Pads { state: PadState::default(), log: false, force: None }
        }
        pub fn update(&mut self) {}
        pub fn describe(&self) -> String {
            "no gamepad backend on this platform".into()
        }
    }
}

pub use imp::Pads;
