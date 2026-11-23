//! All event scripts and dialogue, one module per chapter.
//! `script(id)` asks each chapter in turn; ids are unique across chapters.
use crate::engine::script::Cmd;

mod ch1;
mod ch2;
mod ch3;
mod ch4;
mod side;

pub fn script(id: &str) -> Vec<Cmd> {
    for f in [side::script, ch1::script, ch2::script, ch3::script, ch4::script] {
        let v = f(id);
        if !v.is_empty() {
            return v;
        }
    }
    vec![]
}
