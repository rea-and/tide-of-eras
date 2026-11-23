//! Event-script commands used by cutscenes, NPC dialogue, chests, shops etc.
use std::rc::Rc;

pub type Block = Rc<Vec<Cmd>>;

#[derive(Clone, Debug)]
pub enum Cmd {
    /// speaker ("" = narration), text
    Say(&'static str, &'static str),
    /// question with Yes/No branches
    Ask(&'static str, &'static str, Block, Block),
    /// walk actor to absolute tile (x first, then y)
    MoveTo(&'static str, i32, i32),
    /// walk actor by relative tiles
    Step(&'static str, i32, i32),
    /// 0 down 1 up 2 left 3 right
    Face(&'static str, usize),
    Jump(&'static str),
    Emote(&'static str, char),
    Wait(f32),
    FadeOut(f32),
    FadeIn(f32),
    FadeWhite(f32),
    Music(&'static str),
    StopMusic,
    Sfx(&'static str),
    Flag(&'static str),
    Unflag(&'static str),
    If(&'static str, Block, Block),
    /// branch on party member presence
    IfMember(&'static str, Block, Block),
    /// branch on having at least one of an item
    IfItem(&'static str, Block, Block),
    Warp(&'static str, i32, i32, usize),
    Give(&'static str, i32),
    Take(&'static str, i32),
    Gold(i32),
    Join(&'static str),
    Battle(&'static str, bool),
    Shake(f32),
    Flash(f32),
    Show(&'static str),
    Hide(&'static str),
    /// set a prop's pixel offset target: id, dx, dy, seconds
    PropMove(&'static str, f32, f32, f32),
    HealAll,
    Shop(&'static str),
    Inn(i32),
    SavePrompt,
    Banner(&'static str, &'static str),
    /// pan camera to tile (smooth); CamReset returns to player
    Cam(i32, i32),
    CamReset,
    /// red-tide screen tint on/off
    Tint(bool),
    /// big centered text card (black background)
    Card(&'static str, &'static str, f32),
    /// followers merge into the leader / spread out
    Gather,
    Spread,
    /// show/hide party followers (for cutscenes where they stand elsewhere)
    PartyVisible(bool),
    /// place a party member as a visible actor at tile
    PlaceMember(&'static str, i32, i32, usize),
    ChapterEnd,
    /// open the era-travel menu (save lanterns, once more than one age is unlocked)
    Travel,
    /// Rift effect at tile
    Rift(i32, i32, bool),
    /// Change one map tile at runtime (opens passages)
    SetTile(i32, i32, char),
    /// Chapters 2-4 gate: run the first block if the full game is unlocked, otherwise show the
    /// unlock screen and run the first block after a purchase, the second if the player declines
    Unlock(Block, Block),
    /// back to the title screen (scripts and battle cleared)
    ToTitle,
}

pub fn b(v: Vec<Cmd>) -> Block {
    Rc::new(v)
}

pub fn say(who: &'static str, text: &'static str) -> Cmd {
    Cmd::Say(who, text)
}

pub fn if_flag(f: &'static str, yes: Vec<Cmd>, no: Vec<Cmd>) -> Cmd {
    Cmd::If(f, b(yes), b(no))
}

pub fn ask(who: &'static str, q: &'static str, yes: Vec<Cmd>, no: Vec<Cmd>) -> Cmd {
    Cmd::Ask(who, q, b(yes), b(no))
}
